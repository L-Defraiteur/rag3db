//! Shared authenticated envelopes. The field path and the vault share these primitives;
//! resolving a handle in a host is a separate capability (M2).
use serde::{Deserialize, Serialize};
use std::path::Path;

/// No error carries a value, a key, or an external provider's diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretError(pub &'static str);
impl std::fmt::Display for SecretError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(self.0) }
}
impl std::error::Error for SecretError {}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    pub v: u8,
    pub key_id: String,
    pub nonce: [u8;24],
    pub dek_wrapped: Vec<u8>,
    pub ciphertext: Vec<u8>,
}

pub trait KeyWrapper: Send + Sync {
    fn key_id(&self) -> &str;
    fn wrap(&self, dek: &[u8;32], aad: &[u8]) -> Result<Vec<u8>, SecretError>;
    fn unwrap(&self, wrapped: &[u8], aad: &[u8]) -> Result<[u8;32], SecretError>;
}

impl Envelope {
    pub fn seal(_plaintext: &[u8], _aad: &[u8], _dek: &[u8;32]) -> Result<Self, SecretError> {
        Err(SecretError("Secret envelope not implemented"))
    }
    pub fn open(&self, _aad: &[u8], _dek: &[u8;32]) -> Result<Vec<u8>, SecretError> {
        Err(SecretError("Secret envelope not implemented"))
    }
}

pub struct FileKeyWrapper;
impl FileKeyWrapper {
    pub fn load(_path: &Path) -> Result<Self, SecretError> {
        Err(SecretError("Secret key wrapper not implemented"))
    }
}
impl KeyWrapper for FileKeyWrapper {
    fn key_id(&self) -> &str { "not-implemented" }
    fn wrap(&self, _dek: &[u8;32], _aad: &[u8]) -> Result<Vec<u8>, SecretError> {
        Err(SecretError("Secret key wrapper not implemented"))
    }
    fn unwrap(&self, _wrapped: &[u8], _aad: &[u8]) -> Result<[u8;32], SecretError> {
        Err(SecretError("Secret key wrapper not implemented"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_envelope_authenticates_the_address_version_key_and_every_ciphertext_byte() {
        let value=b"synthetic-unit-secret-12ab";
        let key=[0x31;32];
        let aad=b"service/dev/folder/name@1";
        let first=Envelope::seal(value,aad,&key).expect("seal");
        let second=Envelope::seal(value,aad,&key).unwrap();
        assert_ne!(first.nonce,second.nonce,"fresh 24-byte nonces");
        assert_eq!(first.open(aad,&key).unwrap(),value);
        assert!(first.open(b"service/prod/folder/name@1",&key).is_err());
        assert!(first.open(b"service/dev/folder/name@2",&key).is_err());
        assert!(first.open(aad,&[0x32;32]).is_err());
        for i in 0..first.ciphertext.len() {
            let mut changed=first.clone(); changed.ciphertext[i]^=1;
            assert!(changed.open(aad,&key).is_err());
        }
        let mut changed=first.clone(); changed.nonce[0]^=1;
        assert!(changed.open(aad,&key).is_err());
        let mut changed=first; changed.v=2;
        assert!(changed.open(aad,&key).is_err());
    }

    #[cfg(unix)]
    fn key_file(dir: &Path) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let p=dir.join("synthetic.key");
        std::fs::write(&p,[0x57;32]).unwrap();
        std::fs::set_permissions(&p,std::fs::Permissions::from_mode(0o600)).unwrap();
        p
    }

    #[test]
    #[cfg(unix)]
    fn the_file_wrapper_wraps_a_dek_with_its_address_and_never_accepts_another_master() {
        let a=tempfile::tempdir().unwrap();
        let b=tempfile::tempdir().unwrap();
        let pa=key_file(a.path()); let pb=key_file(b.path());
        std::fs::write(&pb,[0x58;32]).unwrap();
        let first=FileKeyWrapper::load(&pa).expect("private synthetic key");
        let other=FileKeyWrapper::load(&pb).unwrap();
        assert_ne!(first.key_id(),other.key_id());
        let dek=[0x13;32]; let aad=b"cell/entity/id/field@version";
        let wrapped=first.wrap(&dek,aad).unwrap();
        assert_ne!(wrapped,dek);
        assert_eq!(first.unwrap(&wrapped,aad).unwrap(),dek);
        assert!(first.unwrap(&wrapped,b"other-address").is_err());
        assert!(other.unwrap(&wrapped,aad).is_err());
        let mut corrupt=wrapped; corrupt[0]^=1;
        assert!(first.unwrap(&corrupt,aad).is_err());
    }

    #[test]
    #[cfg(unix)]
    fn a_master_key_file_rejects_public_modes_symlinks_wrong_lengths_and_git_trees() {
        use std::os::unix::fs::{symlink,PermissionsExt};
        let dir=tempfile::tempdir().unwrap(); let p=key_file(dir.path());
        // Establish the positive control: a blanket refusal is not this contract.
        assert!(FileKeyWrapper::load(&p).is_ok());
        std::fs::set_permissions(&p,std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(FileKeyWrapper::load(&p).is_err());
        std::fs::set_permissions(&p,std::fs::Permissions::from_mode(0o600)).unwrap();
        let link=dir.path().join("link"); symlink(&p,&link).unwrap();
        assert!(FileKeyWrapper::load(&link).is_err());
        for size in [0,31,33] {
            std::fs::write(&p,vec![0x57;size]).unwrap();
            assert!(FileKeyWrapper::load(&p).is_err());
        }
        std::fs::write(&p,[0x57;32]).unwrap();
        std::fs::write(dir.path().join(".git"),"gitdir: synthetic-only").unwrap();
        assert!(FileKeyWrapper::load(&p).is_err(),"a worktree .git file also counts");
    }
}
