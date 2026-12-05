//! The declared accounts backend is private to the authentication capability.
use super::*;
use std::path::Path;

pub struct BackendAccounts {
    backend: crate::backend::Backend,
}
impl BackendAccounts {
    pub fn open(manifest: &Path) -> Result<Self, String> {
        Ok(Self {
            backend: crate::backend::PreparedBackend::load(manifest)?.open_on_disk()?,
        })
    }
}
use crate::{
    catalog::Catalog,
    connection::{CypherValue, QueryParam},
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;
use serde_json::json;
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize)]
struct Identity {
    id: String,
    account_id: String,
    provider: String,
    subject: String,
    email: String,
    email_verified: bool,
    hd: Option<String>,
}

fn storage_error(error: crate::connection::DbError) -> &'static str {
    #[cfg(test)]
    eprintln!("[accounts witness] {error}");
    let _ = error;
    "accounts_unavailable"
}
fn find<T: DeserializeOwned>(catalog: &Catalog, entity: &str, field: &str, value: &str) -> Result<Option<T>, &'static str> {
    let rows = catalog
        .conn()
        .execute_with_params(
            &format!("MATCH (n:{entity}) WHERE n.{field} = $value RETURN n LIMIT 2"),
            &[QueryParam::new("value", value)],
        )
        .map_err(storage_error)?;
    if rows.rows.len() > 1 {
        return Err("ambiguous_account_record");
    }
    rows.rows
        .first()
        .map(|r| {
            serde_json::from_value(serde_json::to_value(&r[0]).map_err(|_| "invalid_account_record")?).map_err(|_| "invalid_account_record")
        })
        .transpose()
}
fn save(catalog: &Catalog, entity: &str, record: &impl Serialize) -> Result<(), &'static str> {
    let data: BTreeMap<String, CypherValue> = serde_json::from_value(serde_json::to_value(record).map_err(|_| "invalid_account_record")?)
        .map_err(|_| "invalid_account_record")?;
    let uuid = catalog.entity_uuid(entity, &data).map_err(|_| "invalid_account_record")?;
    let mut params = vec![QueryParam::new("uuid", uuid)];
    let mut fields = Vec::new();
    for (name, value) in data {
        // Struct fields only, never an HTTP parameter or a provider claim as an identifier.
        if !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err("invalid_account_record");
        }
        let field_type = catalog
            .entity_config(entity)
            .and_then(|c| c.fields.get(&name))
            .ok_or("invalid_account_record")?
            .field_type
            .clone();
        fields.push(format!("n.{name} = ${name}"));
        params.push(QueryParam::new(
            name,
            CypherValue::Typed {
                value: Box::new(value),
                field_type,
            },
        ));
    }
    catalog
        .conn()
        .execute_with_params(&format!("MERGE (n:{entity} {{_uuid: $uuid}}) SET {}", fields.join(", ")), &params)
        .map_err(storage_error)?;
    Ok(())
}
impl BackendAccounts {
    fn transaction<T>(&mut self, work: impl FnOnce(&Catalog) -> Result<T, &'static str>) -> Result<T, &'static str> {
        let catalog = self.backend.catalog.lock().map_err(|_| "accounts_unavailable")?;
        let conn = catalog.conn();
        conn.execute("BEGIN TRANSACTION").map_err(storage_error)?;
        let result = work(&catalog);
        match result {
            Ok(value) => match conn.execute("COMMIT") {
                Ok(_) => Ok(value),
                Err(_) => {
                    let _ = conn.execute("ROLLBACK");
                    Err("account_commit_failed")
                }
            },
            Err(error) => {
                if conn.execute("ROLLBACK").is_err() {
                    return Err("account_rollback_failed");
                }
                Err(error)
            }
        }
    }
}
impl AccountRepository for BackendAccounts {
    fn login(&mut self, provider: &str, identity: &Value, session: &mut Session, now: u64) -> Result<Account, &'static str> {
        self.transaction(|catalog| {
            let subject = identity["sub"].as_str().filter(|s| !s.is_empty()).ok_or("invalid_identity")?;
            let email = identity["email"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or("invalid_identity")?
                .to_lowercase();
            if identity["email_verified"] != true {
                return Err("unverified_identity");
            }
            let key = digest(&json!([provider, subject]).to_string());
            let previous: Option<Identity> = find(catalog, "Identity", "id", &key)?;
            let mut account = match previous {
                Some(previous) => find(catalog, "Account", "id", &previous.account_id)?.ok_or("missing_identity_account")?,
                None => Account {
                    id: identifier("acc", now)?,
                    email: email.clone(),
                    display_name: String::new(),
                    locale: "en".into(),
                    timezone: "UTC".into(),
                    state: "active".into(),
                    created_at: now,
                    last_seen_at: now,
                },
            };
            if account.state != "active" {
                return Err("account_disabled");
            }
            account.email = email.clone();
            account.last_seen_at = now;
            if let Some(name) = identity["name"].as_str() {
                account.display_name = name.chars().take(256).collect();
            }
            if let Some(locale) = identity["locale"].as_str() {
                account.locale = locale.chars().take(32).collect();
            }
            let identity = Identity {
                id: key,
                account_id: account.id.clone(),
                provider: provider.into(),
                subject: subject.into(),
                email,
                email_verified: true,
                hd: identity["hd"].as_str().map(str::to_string),
            };
            session.account_id = account.id.clone();
            if find::<Session>(catalog, "Session", "token_hash", &session.token_hash)?.is_some() {
                return Err("duplicate_session_credential");
            }
            save(catalog, "Account", &account)?;
            save(catalog, "Identity", &identity)?;
            save(catalog, "Session", session)?;
            Ok(account)
        })
    }
    fn authenticate(&mut self, hash: &str, now: u64, idle: u64) -> Result<Option<(Account, Session)>, &'static str> {
        self.transaction(|catalog| {
            let Some(mut session) = find::<Session>(catalog, "Session", "token_hash", hash)? else {
                return Ok(None);
            };
            if session.revoked_at.is_some() || now >= session.expires_at || now >= session.idle_expires_at {
                return Ok(None);
            }
            let Some(mut account) = find::<Account>(catalog, "Account", "id", &session.account_id)? else {
                return Err("missing_session_account");
            };
            if account.state != "active" {
                return Ok(None);
            }
            session.last_seen_at = now;
            session.idle_expires_at = session.expires_at.min(now.saturating_add(idle));
            account.last_seen_at = now;
            save(catalog, "Session", &session)?;
            save(catalog, "Account", &account)?;
            Ok(Some((account, session)))
        })
    }
    fn sessions(&mut self, account: &str, now: u64) -> Result<Vec<Session>, &'static str> {
        self.transaction(|catalog| {
            let rows = catalog
                .conn()
                .execute_with_params(
                    "MATCH (n:Session) WHERE n.account_id = $account RETURN n",
                    &[QueryParam::new("account", account)],
                )
                .map_err(storage_error)?;
            let mut sessions = Vec::new();
            for row in rows.rows {
                let session: Session = serde_json::from_value(serde_json::to_value(&row[0]).map_err(|_| "invalid_account_record")?)
                    .map_err(|_| "invalid_account_record")?;
                if session.revoked_at.is_none() && session.expires_at > now && session.idle_expires_at > now {
                    sessions.push(session);
                }
            }
            Ok(sessions)
        })
    }
    fn revoke(&mut self, account: &str, session: Option<&str>, now: u64) -> Result<(), &'static str> {
        self.transaction(|catalog| {
            let (query, mut params) = (
                format!(
                    "MATCH (n:Session) WHERE n.account_id = $account{} SET n.revoked_at = $now",
                    if session.is_some() { " AND n.id = $session" } else { "" }
                ),
                vec![QueryParam::new("account", account), QueryParam::new("now", now as i64)],
            );
            if let Some(id) = session {
                params.push(QueryParam::new("session", id));
            }
            catalog.conn().execute_with_params(&query, &params).map_err(storage_error)?;
            Ok(())
        })
    }
    fn open_session(&mut self, session: &Session, now: u64) -> Result<Account, &'static str> {
        self.transaction(|catalog| {
            let mut account: Account = find(catalog, "Account", "id", &session.account_id)?.ok_or("unknown_account")?;
            if account.state != "active" {
                return Err("account_disabled");
            }
            if find::<Session>(catalog, "Session", "token_hash", &session.token_hash)?.is_some() {
                return Err("duplicate_session_credential");
            }
            account.last_seen_at = now;
            save(catalog, "Account", &account)?;
            save(catalog, "Session", session)?;
            Ok(account)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn accounts_survive_reopening_keep_only_hashes_and_do_not_merge_people_by_email() {
        let dir = tempfile::tempdir().unwrap();
        let template = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/accounts");
        let manifest = crate::gabarits::jouable::manifeste_jouable(&template, dir.path()).unwrap();
        let mut repo = BackendAccounts::open(&manifest).unwrap();
        let mut s = Session {
            id: identifier("ses", 1000).unwrap(),
            token_hash: digest("synthetic-browser-credential"),
            account_id: String::new(),
            created_at: 1000,
            last_seen_at: 1000,
            expires_at: 10_000,
            idle_expires_at: 5000,
            user_agent: "witness".into(),
            revoked_at: None,
        };
        let identity = json!({"sub":"subject-1","email":"Person@Example.test","email_verified":true,"name":"Person"});
        let account = repo
            .login("google", &identity, &mut s, 1000)
            .expect("the declared backend must persist the signed identity and session atomically");
        assert_eq!(account.email, "person@example.test");
        assert!(account.id.starts_with("acc_"));
        let mut second = s.clone();
        second.id = identifier("ses", 1001).unwrap();
        second.token_hash = digest("second-browser");
        assert_eq!(repo.login("google", &identity, &mut second, 1001).unwrap().id, account.id);
        let mut other_identity = identity;
        other_identity["sub"] = json!("subject-2");
        let mut third = s.clone();
        third.id = identifier("ses", 1002).unwrap();
        third.token_hash = digest("other-browser");
        assert_ne!(repo.login("google", &other_identity, &mut third, 1002).unwrap().id, account.id);
        // An invalid session fails after the account/identity writes; the transaction must undo both.
        let mut invalid = s.clone();
        invalid.id = identifier("ses", 1003).unwrap();
        invalid.token_hash = digest("invalid-browser");
        invalid.expires_at = u64::MAX;
        other_identity["sub"] = json!("must-be-rolled-back");
        assert!(repo.login("google", &other_identity, &mut invalid, 1003).is_err());
        let count = repo
            .backend
            .catalog
            .lock()
            .unwrap()
            .conn()
            .execute("MATCH (n:Account) RETURN count(n)")
            .unwrap();
        assert_eq!(count.rows[0][0].as_i64(), Some(2), "partial account survived failed session write");
        let rows = repo
            .backend
            .catalog
            .lock()
            .unwrap()
            .conn()
            .execute("MATCH (n:Session) RETURN n")
            .unwrap();
        assert!(!serde_json::to_string(&rows.rows).unwrap().contains("synthetic-browser-credential"));
        drop(repo);
        let mut repo = BackendAccounts::open(&manifest).unwrap();
        assert_eq!(repo.authenticate(&s.token_hash, 1100, 1000).unwrap().unwrap().0.id, account.id);
        repo.revoke(&account.id, None, 1200).unwrap();
        assert!(repo.authenticate(&s.token_hash, 1201, 1000).unwrap().is_none());
        assert!(repo.authenticate(&third.token_hash, 1201, 1000).unwrap().is_some());
    }

    #[test]
    fn a_session_the_host_opens_is_kept_for_a_known_active_account_only() {
        let dir = tempfile::tempdir().unwrap();
        let template = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/accounts");
        let manifest = crate::gabarits::jouable::manifeste_jouable(&template, dir.path()).unwrap();
        let mut repo = BackendAccounts::open(&manifest).unwrap();
        let session = |id: u64, account: &str, token: &str| Session {
            id: identifier("ses", id).unwrap(),
            token_hash: digest(token),
            account_id: account.into(),
            created_at: id,
            last_seen_at: id,
            expires_at: 10_000,
            idle_expires_at: 5000,
            user_agent: "admin key".into(),
            revoked_at: None,
        };
        let mut first = session(1000, "", "signed-in-browser");
        let identity = json!({"sub":"subject-1","email":"person@example.test","email_verified":true});
        let account = repo.login("google", &identity, &mut first, 1000).unwrap();
        let opened = session(1001, &account.id, "admin-key-browser");
        assert_eq!(repo.open_session(&opened, 1001).unwrap().id, account.id);
        assert_eq!(repo.authenticate(&opened.token_hash, 1002, 1000).unwrap().unwrap().0.id, account.id);
        assert_eq!(repo.open_session(&session(1003, "acc_nobody", "nobody"), 1003).err(), Some("unknown_account"));
        assert_eq!(repo.open_session(&session(1004, &account.id, "admin-key-browser"), 1004).err(), Some("duplicate_session_credential"));
    }
}
