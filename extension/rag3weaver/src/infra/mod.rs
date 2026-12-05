//! Infrastructure held by declared nodes: read what a machine runs, plan the way to what is declared, apply it under
//! an accord, and keep the way back. Generic on purpose: the hive and any product built on rag3weaver use the same
//! pieces. This first piece reads systemd `--user` units (`systemd_read`).

pub mod declaration;
pub mod declaration_v2;
pub mod systemd_read;

#[cfg(feature = "code")]
pub mod systemd_node;
