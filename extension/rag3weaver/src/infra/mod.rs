//! Infrastructure held by declared nodes: read what a machine runs, plan the way to what is declared, apply it under
//! an accord, and keep the way back. Generic on purpose: the hive and any product built on rag3weaver use the same
//! pieces. This first piece reads systemd `--user` units (`systemd_read`).

pub mod declaration;
pub mod declaration_v2;
pub mod systemd_read;

/// **The machines a backend's infra nodes may reach**, declared by its manifest (`infra.hosts`), never by a tool caller:
/// a node refuses any other host, and refuses everything when nothing is declared, before the guard and before any SSH.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct InfraDeclared {
    /// Exactly as a node names them (`luciepc`, `lucied@luciepc`): no pattern, no implied user.
    #[serde(default)]
    pub hosts: Vec<String>,
}

impl InfraDeclared {
    pub fn allows(&self, host: &str) -> bool {
        self.hosts.iter().any(|declared| declared == host)
    }
}

/// The service under which a backend hands its [`InfraDeclared`] to its graphs.
pub const INFRA_HOSTS_SERVICE: &str = "infra_hosts";

#[cfg(feature = "code")]
pub mod systemd_node;
