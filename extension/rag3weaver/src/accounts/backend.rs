//! The declared accounts backend is private to the authentication capability.
use super::*;
use std::path::Path;

pub struct BackendAccounts { backend: crate::backend::Backend }
impl BackendAccounts {
    pub fn open(manifest: &Path) -> Result<Self, String> {
        Ok(Self { backend: crate::backend::PreparedBackend::load(manifest)?.open_on_disk()? })
    }
}
impl AccountRepository for BackendAccounts {
    fn login(&mut self, _provider: &str, _identity: &Value, _session: &mut Session, _now_ms: u64) -> Result<Account, &'static str> { Err("accounts_unavailable") }
    fn authenticate(&mut self, _hash: &str, _now: u64, _idle: u64) -> Result<Option<(Account,Session)>, &'static str> { Err("accounts_unavailable") }
    fn sessions(&mut self, _account: &str, _now: u64) -> Result<Vec<Session>, &'static str> { Err("accounts_unavailable") }
    fn revoke(&mut self, _account: &str, _session: Option<&str>, _now: u64) -> Result<(), &'static str> { Err("accounts_unavailable") }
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
        let mut s = Session { id: service::identifier("ses", 1000).unwrap(), token_hash: service::digest("synthetic-browser-credential"), account_id: String::new(),
            created_at: 1000, last_seen_at: 1000, expires_at: 10_000, idle_expires_at: 5000, user_agent: "witness".into(), revoked_at: None };
        let identity = json!({"sub":"subject-1","email":"Person@Example.test","email_verified":true,"name":"Person"});
        let account = repo.login("google", &identity, &mut s, 1000).expect("the declared backend must persist the signed identity and session atomically");
        assert_eq!(account.email,"person@example.test");
        assert!(account.id.starts_with("acc_"));
        let mut second = s.clone(); second.id = service::identifier("ses",1001).unwrap();
        assert_eq!(repo.login("google",&identity,&mut second,1001).unwrap().id, account.id);
        let mut other_identity = identity; other_identity["sub"] = json!("subject-2");
        let mut third = s.clone(); third.id = service::identifier("ses",1002).unwrap(); third.token_hash = service::digest("other-browser");
        assert_ne!(repo.login("google",&other_identity,&mut third,1002).unwrap().id, account.id);
        drop(repo);
        let mut repo = BackendAccounts::open(&manifest).unwrap();
        assert_eq!(repo.authenticate(&s.token_hash,1100,1000).unwrap().unwrap().0.id,account.id);
        repo.revoke(&account.id,None,1200).unwrap();
        assert!(repo.authenticate(&s.token_hash,1201,1000).unwrap().is_none());
        assert!(repo.authenticate(&third.token_hash,1201,1000).unwrap().is_some());
    }
}
