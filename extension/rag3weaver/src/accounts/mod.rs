//! Product accounts, from the `rag3weaver-accounts` crate, and their repository on a rag3db base declared by the
//! `accounts` template.
pub use rag3weaver_accounts::*;

#[cfg(feature = "rag3db-native")]
mod backend;
#[cfg(feature = "rag3db-native")]
pub use backend::BackendAccounts;

/// Read an authentication policy (auth.json) and open its accounts on the rag3db base its manifest declares.
#[cfg(feature = "rag3db-native")]
pub fn load(path: &std::path::Path, secrets: Box<dyn SecretSource>) -> Result<AuthEntry, String> {
    AuthEntry::load_with(path, secrets, |manifest| Ok(Box::new(BackendAccounts::open(manifest)?) as Box<dyn AccountRepository>))
}
