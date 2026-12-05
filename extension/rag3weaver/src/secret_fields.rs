//! Shared authenticated envelopes. The field path and the vault share these primitives;
//! resolving a handle in a host is a separate capability (M2).
use serde::{Deserialize, Serialize};
use std::path::Path;

/// No error carries a value, a key, or an external provider's diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretError(pub &'static str);
impl std::fmt::Display for SecretError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for SecretError {}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    pub v: u8,
    pub key_id: String,
    pub nonce: [u8; 24],
    pub dek_wrapped: Vec<u8>,
    pub ciphertext: Vec<u8>,
}

pub trait KeyWrapper: Send + Sync {
    fn key_id(&self) -> &str;
    fn wrap(&self, dek: &[u8; 32], aad: &[u8]) -> Result<Vec<u8>, SecretError>;
    fn unwrap(&self, wrapped: &[u8], aad: &[u8]) -> Result<[u8; 32], SecretError>;
}

impl Envelope {
    /// Seal with a caller-owned DEK. This low-level form has no wrapped key yet.
    pub fn seal(plaintext: &[u8], aad: &[u8], dek: &[u8; 32]) -> Result<Self, SecretError> {
        use chacha20poly1305::{
            aead::{Aead, Payload},
            KeyInit, XChaCha20Poly1305, XNonce,
        };
        let nonce = random_bytes()?;
        let ciphertext = XChaCha20Poly1305::new(dek.into())
            .encrypt(
                XNonce::from_slice(&nonce),
                Payload {
                    msg: plaintext,
                    aad,
                },
            )
            .map_err(|_| SecretError("Secret encryption failed"))?;
        Ok(Self {
            v: 1,
            key_id: String::new(),
            nonce,
            dek_wrapped: Vec::new(),
            ciphertext,
        })
    }
    /// The caller owns the returned plaintext and its lifetime.
    pub fn open(&self, aad: &[u8], dek: &[u8; 32]) -> Result<Vec<u8>, SecretError> {
        use chacha20poly1305::{
            aead::{Aead, Payload},
            KeyInit, XChaCha20Poly1305, XNonce,
        };
        if self.v != 1 {
            return Err(SecretError("unsupported Secret envelope version"));
        }
        XChaCha20Poly1305::new(dek.into())
            .decrypt(
                XNonce::from_slice(&self.nonce),
                Payload {
                    msg: &self.ciphertext,
                    aad,
                },
            )
            .map_err(|_| SecretError("Secret authentication failed"))
    }
    /// A fresh, random DEK per value, independently wrapped by the provider.
    pub fn seal_wrapped(
        plaintext: &[u8],
        aad: &[u8],
        wrapper: &dyn KeyWrapper,
    ) -> Result<Self, SecretError> {
        let dek = zeroize::Zeroizing::new(random_bytes::<32>()?);
        let mut envelope = Self::seal(plaintext, aad, &dek)?;
        envelope.key_id = wrapper.key_id().to_string();
        envelope.dek_wrapped = wrapper.wrap(&dek, aad)?;
        Ok(envelope)
    }
    pub fn open_wrapped(
        &self,
        aad: &[u8],
        wrapper: &dyn KeyWrapper,
    ) -> Result<Vec<u8>, SecretError> {
        if self.key_id != wrapper.key_id() {
            return Err(SecretError("Secret key_id mismatch"));
        }
        let dek = zeroize::Zeroizing::new(wrapper.unwrap(&self.dek_wrapped, aad)?);
        self.open(aad, &dek)
    }
}

fn random_bytes<const N: usize>() -> Result<[u8; N], SecretError> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| SecretError("Secret randomness unavailable"))?;
    Ok(bytes)
}

/// The master is never serialized or printed; memory is cleared on drop.
/// The provider is loaded lazily for writes, so handle-only reads need no key.
pub struct FileKeyWrapper {
    master: zeroize::Zeroizing<[u8; 32]>,
    id: String,
}
impl FileKeyWrapper {
    pub fn from_env() -> Result<Self, SecretError> {
        let path = std::env::var_os("RAG3WEAVER_MASTER_KEY_FILE")
            .filter(|s| !s.is_empty())
            .ok_or(SecretError(
                "Secret write requires RAG3WEAVER_MASTER_KEY_FILE",
            ))?;
        Self::load(Path::new(&path))
    }
    #[cfg(unix)]
    pub fn load(path: &Path) -> Result<Self, SecretError> {
        use std::{
            io::Read,
            os::unix::fs::{MetadataExt, OpenOptionsExt},
        };
        let invalid = || {
            SecretError("RAG3WEAVER_MASTER_KEY_FILE must be a canonical private 0600 file of 32 bytes outside Git")
        };
        if !path.is_absolute() {
            return Err(invalid());
        }
        let canonical = path.canonicalize().map_err(|_| invalid())?;
        if canonical != path || canonical.ancestors().skip(1).any(is_git_root) {
            return Err(invalid());
        }
        // NOFOLLOW closes the last-component symlink race; NONBLOCK avoids a replaced FIFO blocking the host.
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path)
            .map_err(|_| invalid())?;
        let before = file.metadata().map_err(|_| invalid())?;
        if !before.is_file()
            || before.mode() & 0o7777 != 0o600
            || before.uid() != unsafe { libc::geteuid() }
            || before.nlink() != 1
            || before.len() != 32
        {
            return Err(invalid());
        }
        let mut bytes = zeroize::Zeroizing::new([0u8; 33]);
        let count = file.read(&mut bytes[..]).map_err(|_| invalid())?;
        let after = file.metadata().map_err(|_| invalid())?;
        let named = path.symlink_metadata().map_err(|_| invalid())?;
        if count != 32
            || before.dev() != after.dev()
            || before.ino() != after.ino()
            || before.mode() != after.mode()
            || before.uid() != after.uid()
            || before.len() != after.len()
            || before.mtime() != after.mtime()
            || before.mtime_nsec() != after.mtime_nsec()
            || before.ctime() != after.ctime()
            || before.ctime_nsec() != after.ctime_nsec()
            || named.dev() != after.dev()
            || named.ino() != after.ino()
            || named.mode() != after.mode()
        {
            return Err(invalid());
        }
        let mut master = zeroize::Zeroizing::new([0u8; 32]);
        master.copy_from_slice(&bytes[..32]);
        let id = blake3::hash(master.as_ref()).to_hex().to_string();
        Ok(Self { master, id })
    }
    #[cfg(not(unix))]
    pub fn load(_path: &Path) -> Result<Self, SecretError> {
        Err(SecretError(
            "Secret file key wrapper requires Unix 0600 ownership checks",
        ))
    }
    /// Recognition uses HMAC-SHA256 with a domain-separated key, never an unkeyed value hash.
    pub fn fingerprint(&self, value: &[u8]) -> [u8; 32] {
        use hmac::{Hmac, Mac};
        let derived = zeroize::Zeroizing::new(blake3::derive_key(
            "rag3weaver.Secret.fingerprint.v1",
            self.master.as_ref(),
        ));
        let mut mac = Hmac::<sha2::Sha256>::new_from_slice(derived.as_ref())
            .expect("HMAC accepts any key length");
        mac.update(value);
        mac.finalize().into_bytes().into()
    }
}
impl KeyWrapper for FileKeyWrapper {
    fn key_id(&self) -> &str {
        &self.id
    }
    fn wrap(&self, dek: &[u8; 32], aad: &[u8]) -> Result<Vec<u8>, SecretError> {
        let associated = [
            b"rag3weaver.Secret.DEK.v1\0".as_slice(),
            self.id.as_bytes(),
            aad,
        ]
        .concat();
        let envelope = Envelope::seal(dek, &associated, &self.master)?;
        Ok([envelope.nonce.as_slice(), envelope.ciphertext.as_slice()].concat())
    }
    fn unwrap(&self, wrapped: &[u8], aad: &[u8]) -> Result<[u8; 32], SecretError> {
        if wrapped.len() != 72 {
            return Err(SecretError("invalid wrapped Secret DEK"));
        }
        let associated = [
            b"rag3weaver.Secret.DEK.v1\0".as_slice(),
            self.id.as_bytes(),
            aad,
        ]
        .concat();
        let envelope = Envelope {
            v: 1,
            key_id: String::new(),
            nonce: wrapped[..24].try_into().unwrap(),
            dek_wrapped: Vec::new(),
            ciphertext: wrapped[24..].to_vec(),
        };
        let bytes = zeroize::Zeroizing::new(envelope.open(&associated, &self.master)?);
        bytes
            .as_slice()
            .try_into()
            .map_err(|_| SecretError("invalid unwrapped Secret DEK"))
    }
}

#[cfg(unix)]
fn is_git_root(path: &Path) -> bool {
    path.join(".git").symlink_metadata().is_ok()
        || (path.join("HEAD").is_file()
            && path.join("objects").is_dir()
            && path.join("refs").is_dir())
}

/// Persistent field envelope. Address, generation and last4 are authenticated together.
/// `generation` is the immutable version of this sealed value, not a row revision.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredSecret {
    v: u8,
    key_id: String,
    nonce: [u8; 24],
    dek_wrapped: Vec<u8>,
    ciphertext: Vec<u8>,
    address: Vec<String>,
    generation: [u8; 16],
    last4: String,
}
impl StoredSecret {
    fn aad(&self) -> Result<Vec<u8>, SecretError> {
        serde_json::to_vec(&(
            "rag3weaver.Secret.field",
            self.v,
            &self.address,
            self.generation,
            &self.last4,
        ))
        .map_err(|_| SecretError("Secret metadata serialization failed"))
    }
    fn envelope(&self) -> Envelope {
        Envelope {
            v: self.v,
            key_id: self.key_id.clone(),
            nonce: self.nonce,
            dek_wrapped: self.dek_wrapped.clone(),
            ciphertext: self.ciphertext.clone(),
        }
    }
    fn handle(&self) -> crate::connection::CypherValue {
        use crate::connection::CypherValue as V;
        V::Map(std::collections::BTreeMap::from([
            ("handle".into(), V::String(field_handle(&self.address, &self.generation))),
            ("last4".into(), V::String(self.last4.clone())),
            ("v".into(), V::Int(self.v as i64)),
        ]))
    }
}

/// The source of the handles of the Secret fields, the first segment of `secret://<source>/<path…>[@<version>]`.
pub const FIELDS_SOURCE: &str = "fields";

/// **A field's handle** (agreed with the vault, 5 December 2026): `secret://fields/<org>/<project>/<entity>/<uuid>/<field>@<generation>`.
/// Readable and resolvable without an index; it holds no secret (names and the row's uuid), and it is pinned to the
/// generation it was read at, so a plan that copies it applies exactly that value.
fn field_handle(address: &[String], generation: &[u8; 16]) -> String {
    let path: Vec<String> = address.iter().map(|s| encode_segment(s)).collect();
    let generation: String = generation.iter().map(|b| format!("{b:02x}")).collect();
    format!("secret://{FIELDS_SOURCE}/{}@{generation}", path.join("/"))
}

/// Whether `handle` has the form of a field's handle: five non-empty encoded segments, then `@` and 32 hex digits.
/// A bare `/` or `@` inside a name would cut it: such a handle is not one.
fn is_field_handle(handle: &str) -> bool {
    let Some(rest) = handle.strip_prefix("secret://").and_then(|r| r.strip_prefix(FIELDS_SOURCE)).and_then(|r| r.strip_prefix('/')) else {
        return false;
    };
    let Some((path, generation)) = rest.split_once('@') else { return false };
    if generation.len() != 32 || !generation.bytes().all(|b| b.is_ascii_hexdigit()) {
        return false;
    }
    let segments: Vec<&str> = path.split('/').collect();
    segments.len() == 5 && segments.iter().all(|s| !s.is_empty() && decode_segment(s).is_some())
}

/// Percent-encodes everything but the unreserved characters of RFC 3986 (letters, digits, `-`, `.`, `_`, `~`).
fn encode_segment(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The inverse of [`encode_segment`]; `None` for a segment that is not one (a bare reserved character, a bad escape).
fn decode_segment(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                let hex = s.get(i + 1..i + 3)?;
                out.push(u8::from_str_radix(hex, 16).ok()?);
                i += 3;
            }
            b if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') => {
                out.push(b);
                i += 1;
            }
            _ => return None,
        }
    }
    String::from_utf8(out).ok()
}

#[derive(Clone, Copy)]
pub(crate) enum WriteInput {
    Plaintext,
    Internal,
}

/// The public catalog seals before putting data in a queue/checkpoint; the sink
/// also protects declared graphs which reach Insert/UpdateRecord directly.
/// An internal envelope is authenticated at its actual destination, never trusted by shape alone.
pub(crate) fn protect_row(
    config: &crate::config::EntityConfig,
    entity: &str,
    uuid: &str,
    scope: &crate::scope::Scope,
    row: &mut std::collections::BTreeMap<String, crate::connection::CypherValue>,
    input: WriteInput,
) -> Result<(), SecretError> {
    use crate::{config::FieldType, connection::CypherValue as V};
    let secret_fields: Vec<_> = config
        .fields
        .iter()
        .filter(|(_, f)| f.field_type == FieldType::Secret)
        .filter_map(|(name, _)| {
            row.get(name)
                .filter(|v| !matches!(v, V::Null))
                .map(|_| name.clone())
        })
        .collect();
    if secret_fields.is_empty() {
        return Ok(());
    }
    let wrapper = FileKeyWrapper::from_env()?;
    // Build the whole replacement set before mutating the caller's row.
    let mut replacements = Vec::new();
    for field in secret_fields {
        let value = row[&field]
            .as_str()
            .ok_or(SecretError("Secret input must be a string, never a handle"))?;
        let address = vec![
            scope.org.clone(),
            scope.project.clone(),
            entity.to_string(),
            uuid.to_string(),
            field.clone(),
        ];
        let stored = match input {
            WriteInput::Internal => serde_json::from_str::<StoredSecret>(value).ok(),
            WriteInput::Plaintext => None,
        };
        let serialized = if let Some(stored) = stored {
            if stored.address != address {
                return Err(SecretError("Secret destination address mismatch"));
            }
            let _plain =
                zeroize::Zeroizing::new(stored.envelope().open_wrapped(&stored.aad()?, &wrapper)?);
            value.to_string()
        } else {
            let count = value.chars().count();
            let last4 = if count > 4 {
                value.chars().skip(count - 4).collect()
            } else {
                String::new()
            };
            let mut stored = StoredSecret {
                v: 1,
                key_id: String::new(),
                nonce: [0; 24],
                dek_wrapped: Vec::new(),
                ciphertext: Vec::new(),
                address,
                generation: random_bytes()?,
                last4,
            };
            let e = Envelope::seal_wrapped(value.as_bytes(), &stored.aad()?, &wrapper)?;
            stored.key_id = e.key_id;
            stored.nonce = e.nonce;
            stored.dek_wrapped = e.dek_wrapped;
            stored.ciphertext = e.ciphertext;
            serde_json::to_string(&stored)
                .map_err(|_| SecretError("Secret serialization failed"))?
        };
        replacements.push((field, V::String(serialized)));
    }
    row.extend(replacements);
    Ok(())
}

/// A typed normal read never decrypts, and never returns a plaintext legacy value.
pub(crate) fn project_row(
    config: &crate::config::EntityConfig,
    entity: &str,
    row: &mut std::collections::BTreeMap<String, crate::connection::CypherValue>,
) -> Result<(), SecretError> {
    use crate::{config::FieldType, connection::CypherValue as V};
    for (field, _) in config
        .fields
        .iter()
        .filter(|(_, f)| f.field_type == FieldType::Secret)
    {
        let columns: Vec<String> = row
            .keys()
            .filter(|column| {
                column.rsplit('.').next().map(|s| s.trim_matches('`')) == Some(field.as_str())
            })
            .cloned()
            .collect();
        for column in columns {
            let value = &row[&column];
            if matches!(value, V::Null) {
                continue;
            }
            // A composed read may already have projected a physical value.
            if let V::Map(handle) = value {
                let valid = handle.len() == 3
                    && handle.get("v") == Some(&V::Int(1))
                    && handle
                        .get("last4")
                        .and_then(V::as_str)
                        .is_some_and(|s| s.chars().count() <= 4)
                    && handle.get("handle").and_then(V::as_str).is_some_and(is_field_handle);
                if valid {
                    continue;
                }
                return Err(SecretError("invalid Secret handle projection"));
            }
            let stored: StoredSecret =
                serde_json::from_str(value.as_str().ok_or(SecretError("invalid stored Secret"))?)
                    .map_err(|_| {
                    SecretError("Secret field contains no authenticated envelope; refused")
                })?;
            if stored.v != 1
                || stored.address.len() != 5
                || stored.address[2] != entity
                || stored.address[4] != *field
                || stored.last4.chars().count() > 4
                || stored.dek_wrapped.len() != 72
                || stored.ciphertext.len() < 16
            {
                return Err(SecretError("invalid stored Secret metadata"));
            }
            row.insert(column, stored.handle());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_envelope_authenticates_the_address_version_key_and_every_ciphertext_byte() {
        let value = b"synthetic-unit-secret-12ab";
        let key = [0x31; 32];
        let aad = b"service/dev/folder/name@1";
        let first = Envelope::seal(value, aad, &key).expect("seal");
        let second = Envelope::seal(value, aad, &key).unwrap();
        assert_ne!(first.nonce, second.nonce, "fresh 24-byte nonces");
        assert_eq!(first.open(aad, &key).unwrap(), value);
        assert!(first.open(b"service/prod/folder/name@1", &key).is_err());
        assert!(first.open(b"service/dev/folder/name@2", &key).is_err());
        assert!(first.open(aad, &[0x32; 32]).is_err());
        for i in 0..first.ciphertext.len() {
            let mut changed = first.clone();
            changed.ciphertext[i] ^= 1;
            assert!(changed.open(aad, &key).is_err());
        }
        let mut changed = first.clone();
        changed.nonce[0] ^= 1;
        assert!(changed.open(aad, &key).is_err());
        let mut changed = first;
        changed.v = 2;
        assert!(changed.open(aad, &key).is_err());
    }

    #[cfg(unix)]
    fn key_file(dir: &Path) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let p = dir.join("synthetic.key");
        std::fs::write(&p, [0x57; 32]).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600)).unwrap();
        p
    }

    #[test]
    #[cfg(unix)]
    fn the_file_wrapper_wraps_a_dek_with_its_address_and_never_accepts_another_master() {
        let a = tempfile::tempdir().unwrap();
        let b = tempfile::tempdir().unwrap();
        let pa = key_file(a.path());
        let pb = key_file(b.path());
        std::fs::write(&pb, [0x58; 32]).unwrap();
        let first = FileKeyWrapper::load(&pa).expect("private synthetic key");
        let other = FileKeyWrapper::load(&pb).unwrap();
        assert_ne!(first.key_id(), other.key_id());
        let same = FileKeyWrapper::load(&pa).unwrap();
        assert_eq!(
            first.fingerprint(b"synthetic"),
            same.fingerprint(b"synthetic")
        );
        assert_ne!(
            first.fingerprint(b"synthetic"),
            other.fingerprint(b"synthetic")
        );
        assert_ne!(
            first.fingerprint(b"synthetic"),
            first.fingerprint(b"different")
        );
        let dek = [0x13; 32];
        let aad = b"cell/entity/id/field@version";
        let wrapped = first.wrap(&dek, aad).unwrap();
        assert_ne!(wrapped, dek);
        assert_eq!(first.unwrap(&wrapped, aad).unwrap(), dek);
        assert!(first.unwrap(&wrapped, b"other-address").is_err());
        assert!(other.unwrap(&wrapped, aad).is_err());
        let mut corrupt = wrapped;
        corrupt[0] ^= 1;
        assert!(first.unwrap(&corrupt, aad).is_err());
    }

    #[test]
    #[cfg(unix)]
    fn a_master_key_file_rejects_public_modes_symlinks_wrong_lengths_and_git_trees() {
        use std::os::unix::fs::{symlink, PermissionsExt};
        let dir = tempfile::tempdir().unwrap();
        let p = key_file(dir.path());
        // Establish the positive control: a blanket refusal is not this contract.
        assert!(FileKeyWrapper::load(&p).is_ok());
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(FileKeyWrapper::load(&p).is_err());
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600)).unwrap();
        let link = dir.path().join("link");
        symlink(&p, &link).unwrap();
        assert!(FileKeyWrapper::load(&link).is_err());
        for size in [0, 31, 33] {
            std::fs::write(&p, vec![0x57; size]).unwrap();
            assert!(FileKeyWrapper::load(&p).is_err());
        }
        std::fs::write(&p, [0x57; 32]).unwrap();
        std::fs::write(dir.path().join(".git"), "gitdir: synthetic-only").unwrap();
        assert!(
            FileKeyWrapper::load(&p).is_err(),
            "a worktree .git file also counts"
        );
    }
    #[test]
    fn legacy_catalog_definitions_cannot_bypass_secret_identity_and_default_rules() {
        let entity: crate::config::EntityDef = serde_json::from_value(serde_json::json!({
            "fields":{"name":{"type":"string"},"value":{"type":"secret"}},"hashsafe":["name"]
        }))
        .unwrap();
        let mut config = crate::config::CatalogConfig::default();
        config.entities.insert("Credential".into(), entity.clone());
        assert!(
            crate::validator::validate_schema(&config).valid,
            "positive control"
        );
        let mut variants = Vec::new();
        let mut bad = entity.clone();
        bad.hashsafe = Some(vec!["value".into()]);
        variants.push(bad);
        let mut bad = entity.clone();
        bad.hashsafe = None;
        variants.push(bad);
        let mut bad = entity.clone();
        bad.fields.get_mut("value").unwrap().default_value =
            Some(serde_json::json!("synthetic-only"));
        variants.push(bad);
        let mut bad = entity;
        bad.derived_from = Some("Root".into());
        variants.push(bad);
        for bad in variants {
            config.entities.insert("Credential".into(), bad);
            let result = crate::validator::validate_schema(&config);
            assert!(
                !result.valid,
                "legacy Secret declaration bypassed validation"
            );
            assert!(result.errors.join(";").contains("Secret"));
        }
    }

    #[test]
    fn nested_secret_relation_properties_are_explicitly_unsupported() {
        let mut config = crate::config::CatalogConfig::default();
        config.entities.insert(
            "Credential".into(),
            serde_json::from_value(serde_json::json!({"fields":{}})).unwrap(),
        );
        let relation: crate::config::RelationDef = serde_json::from_value(serde_json::json!({
            "from":"Credential","to":"Credential","properties":{"value":{"type":{"list":"secret"}}}
        }))
        .unwrap();
        assert!(crate::schema::generate_rel_table_ddl("Related", &relation, &config).is_err());
    }

    #[test]
    #[cfg(unix)]
    fn a_master_key_inside_a_bare_git_repository_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let key = key_file(dir.path());
        assert!(FileKeyWrapper::load(&key).is_ok(), "positive control");
        std::fs::write(dir.path().join("HEAD"), "ref: refs/heads/synthetic").unwrap();
        std::fs::create_dir(dir.path().join("objects")).unwrap();
        std::fs::create_dir(dir.path().join("refs")).unwrap();
        assert!(
            FileKeyWrapper::load(&key).is_err(),
            "a bare Git repository is still Git"
        );
    }

    #[test]
    fn qualified_secret_columns_project_to_handles_and_projection_is_idempotent() {
        use crate::connection::CypherValue as V;
        let config: crate::config::EntityConfig = serde_json::from_value(serde_json::json!({
            "fields":{"name":{"type":"string"},"value":{"type":"secret"}},"hashsafe":["name"]
        }))
        .unwrap();
        let stored = StoredSecret {
            v: 1,
            key_id: "synthetic".into(),
            nonce: [0; 24],
            dek_wrapped: vec![0; 72],
            ciphertext: vec![0; 32],
            address: vec![
                "org".into(),
                "project".into(),
                "Credential".into(),
                "uuid".into(),
                "value".into(),
            ],
            generation: [0; 16],
            last4: "abcd".into(),
        };
        let serialized = serde_json::to_string(&stored).unwrap();
        let mut row = std::collections::BTreeMap::from([
            ("n.value".into(), V::String(serialized.clone())),
            ("ordinary".into(), V::String(serialized.clone())),
        ]);
        project_row(&config, "Credential", &mut row).unwrap();
        assert!(
            matches!(row["n.value"], V::Map(_)),
            "qualified Secret must be a handle"
        );
        assert_eq!(row["ordinary"], V::String(serialized));
        let once = row.clone();
        project_row(&config, "Credential", &mut row).unwrap();
        assert_eq!(row, once);
        row.insert("n.value".into(), V::String("legacy-plaintext".into()));
        assert!(
            project_row(&config, "Credential", &mut row).is_err(),
            "no plaintext legacy read"
        );
    }

    /// **The handle names its source and its address, readable, pinned to its generation** (agreed with the vault, 5
    /// December 2026): `secret://fields/<org>/<project>/<entity>/<uuid>/<field>@<generation>`. Every segment is
    /// percent-encoded, so a name with `/` or `@` stays one segment and reads back the same.
    #[test]
    fn the_handle_names_its_source_and_address_and_encodes_each_segment() {
        use crate::connection::CypherValue as V;
        let stored = StoredSecret {
            v: 1,
            key_id: "synthetic".into(),
            nonce: [0; 24],
            dek_wrapped: vec![0; 72],
            ciphertext: vec![0; 32],
            address: vec!["org".into(), "a/b@c".into(), "Credential".into(), "u-1".into(), "value".into()],
            generation: [0xab; 16],
            last4: "abcd".into(),
        };
        let V::Map(h) = stored.handle() else { panic!("a handle is a map") };
        let handle = h["handle"].as_str().expect("a handle string").to_string();
        assert_eq!(
            handle,
            format!("secret://fields/org/a%2Fb%40c/Credential/u-1/value@{}", "ab".repeat(16)),
            "readable, one segment per name, pinned to its generation"
        );
        // The projection accepts the handle it writes (idempotent reads), and a handle cut in two by a bare `/` is refused.
        let config: crate::config::EntityConfig = serde_json::from_value(serde_json::json!({
            "fields":{"name":{"type":"string"},"value":{"type":"secret"}},"hashsafe":["name"]
        }))
        .unwrap();
        let mut row = std::collections::BTreeMap::from([("n.value".to_string(), V::Map(h.clone()))]);
        assert!(project_row(&config, "Credential", &mut row).is_ok(), "{handle}");
        let mut cut = h.clone();
        cut.insert("handle".into(), V::String(handle.replace("a%2Fb%40c", "a/b@c")));
        let mut row = std::collections::BTreeMap::from([("n.value".to_string(), V::Map(cut))]);
        assert!(project_row(&config, "Credential", &mut row).is_err(), "a bare `/` or `@` is not a segment");
    }
}
