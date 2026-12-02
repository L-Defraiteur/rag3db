//! Reading what systemd runs on a machine, from the text of its own commands (`systemctl --user show`,
//! `ss -ltnpH`, `ps -o pid=,uunit=,unit=`, `sha256sum`). Pure functions: the commands are run elsewhere, read-only,
//! and their output is handed here. **Every environment value is a secret by default**: only its name is kept,
//! unless the name is in the declared list of plain names (`RUST_LOG`, `PORT`…). The node that runs the commands
//! never sends back the content of an environment file, only its names.

use std::collections::HashMap;

use serde::Serialize;

/// A unit as `systemctl show` describes it. A property not asked for stays empty, never guessed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct UnitObservation {
    pub id: String,
    pub load_state: String,
    pub active_state: String,
    pub sub_state: String,
    pub fragment_path: Option<String>,
    pub drop_ins: Vec<String>,
    pub exec: Option<Exec>,
    pub environment_files: Vec<EnvironmentFile>,
    pub environment: Vec<EnvVar>,
    pub main_pid: Option<u32>,
}

/// The program a unit starts, and its arguments as systemd keeps them (`${VAR}` not expanded).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Exec {
    pub path: String,
    pub argv: Vec<String>,
}

/// An `EnvironmentFile=`; `optional` is systemd's leading `-` (`ignore_errors=yes`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EnvironmentFile {
    pub path: String,
    pub optional: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EnvVar {
    pub name: String,
    pub value: EnvValue,
}

/// A variable's value when its name is declared plain; otherwise only the fact that it has one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum EnvValue {
    Plain(String),
    Secret,
}

/// A listening TCP socket and the process that holds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Listener {
    pub address: String,
    pub pid: u32,
    pub program: String,
}

/// Who answers for a listening port: a service unit, or nothing that would start it again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Holder {
    Unit(String),
    /// Held by a process outside any service (a login session's scope, a terminal); the name is where it lives.
    Unmanaged(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HeldPort {
    pub listener: Listener,
    pub holder: Holder,
}

/// Where a process lives: its user unit (`uunit`, if any) and its system unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PidUnits {
    pub user_unit: Option<String>,
    pub unit: String,
}

pub fn parse_unit_show(text: &str, plain_names: &[&str]) -> UnitObservation {
    let _ = (text, plain_names);
    UnitObservation::default()
}

fn split_quoted(value: &str) -> Vec<String> {
    let _ = value;
    Vec::new()
}

pub fn parse_env_file(text: &str, plain_names: &[&str]) -> Vec<EnvVar> {
    let _ = (text, plain_names);
    Vec::new()
}

pub fn parse_listeners(ss: &str) -> Vec<Listener> {
    let _ = ss;
    Vec::new()
}

pub fn parse_pid_units(ps: &str) -> HashMap<u32, PidUnits> {
    let _ = ps;
    HashMap::new()
}

pub fn held_ports(listeners: &[Listener], pid_units: &HashMap<u32, PidUnits>) -> Vec<HeldPort> {
    let _ = (listeners, pid_units);
    Vec::new()
}

pub fn parse_sha256sum(text: &str) -> Option<String> {
    let _ = text;
    None
}

#[cfg(test)]
#[path = "systemd_read_tests.rs"]
mod tests;
