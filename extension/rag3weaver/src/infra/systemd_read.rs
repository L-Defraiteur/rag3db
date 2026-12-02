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
    let mut unit = UnitObservation::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        match key {
            "Id" => unit.id = value.to_string(),
            "LoadState" => unit.load_state = value.to_string(),
            "ActiveState" => unit.active_state = value.to_string(),
            "SubState" => unit.sub_state = value.to_string(),
            "FragmentPath" if !value.is_empty() => unit.fragment_path = Some(value.to_string()),
            "DropInPaths" => unit.drop_ins = value.split_whitespace().map(str::to_string).collect(),
            "MainPID" => unit.main_pid = value.parse().ok().filter(|pid| *pid != 0),
            "ExecStart" => unit.exec = parse_exec(value),
            "EnvironmentFiles" if !value.is_empty() => unit.environment_files.push(parse_environment_file(value)),
            "Environment" => unit.environment = split_quoted(value)
                .into_iter()
                .filter_map(|assignment| env_var(&assignment, plain_names))
                .collect(),
            _ => {}
        }
    }
    unit
}

/// `{ path=/bin/x ; argv[]=/bin/x a b ; ignore_errors=no ; … }`
fn parse_exec(value: &str) -> Option<Exec> {
    let inner = value.trim().strip_prefix('{')?.strip_suffix('}')?;
    let mut path = None;
    let mut argv = None;
    for field in inner.split(" ; ") {
        let field = field.trim();
        if let Some(p) = field.strip_prefix("path=") {
            path = Some(p.to_string());
        } else if let Some(a) = field.strip_prefix("argv[]=") {
            argv = Some(a.split_whitespace().map(str::to_string).collect());
        }
    }
    Some(Exec { path: path?, argv: argv.unwrap_or_default() })
}

/// `/path (ignore_errors=yes)`
fn parse_environment_file(value: &str) -> EnvironmentFile {
    match value.rsplit_once(" (ignore_errors=") {
        Some((path, rest)) => EnvironmentFile { path: path.to_string(), optional: rest.starts_with("yes") },
        None => EnvironmentFile { path: value.to_string(), optional: false },
    }
}

/// Splits on blanks, a double-quoted run keeping its blanks (systemd's quoting of `Environment=`).
fn split_quoted(value: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut started = false;
    for c in value.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                started = true;
            }
            c if c.is_whitespace() && !quoted => {
                if started {
                    words.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            c => {
                current.push(c);
                started = true;
            }
        }
    }
    if started {
        words.push(current);
    }
    words
}

fn env_var(assignment: &str, plain_names: &[&str]) -> Option<EnvVar> {
    let (name, value) = assignment.split_once('=')?;
    let name = name.trim();
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let value = if plain_names.contains(&name) {
        EnvValue::Plain(unquote(value.trim()).to_string())
    } else {
        EnvValue::Secret
    };
    Some(EnvVar { name: name.to_string(), value })
}

fn unquote(value: &str) -> &str {
    for q in ['\'', '"'] {
        if let Some(inner) = value.strip_prefix(q).and_then(|v| v.strip_suffix(q)) {
            return inner;
        }
    }
    value
}

/// A `.env` file as systemd reads it: `NAME=value` lines, `#` comments, an optional `export`.
pub fn parse_env_file(text: &str, plain_names: &[&str]) -> Vec<EnvVar> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#') && !line.starts_with(';'))
        .map(|line| line.strip_prefix("export ").unwrap_or(line))
        .filter_map(|line| env_var(line, plain_names))
        .collect()
}

/// `ss -ltnpH`: `LISTEN 0 128 127.0.0.1:7991 0.0.0.0:* users:(("prog",pid=1,fd=4))`, one listener per process.
pub fn parse_listeners(ss: &str) -> Vec<Listener> {
    let mut listeners = Vec::new();
    for line in ss.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.first() != Some(&"LISTEN") || fields.len() < 4 {
            continue;
        }
        let address = fields[3].to_string();
        let Some(users) = line.split_once("users:(").map(|(_, u)| u) else { continue };
        for process in users.split("),(") {
            let program = process.split('"').nth(1).unwrap_or_default().to_string();
            let pid = process
                .split(',')
                .find_map(|part| part.trim_start_matches('(').strip_prefix("pid="))
                .and_then(|pid| pid.trim_end_matches(')').parse().ok());
            if let Some(pid) = pid {
                listeners.push(Listener { address: address.clone(), pid, program });
            }
        }
    }
    listeners
}

/// `ps -o pid=,uunit=,unit= -p …`; a `-` user unit is none.
pub fn parse_pid_units(ps: &str) -> HashMap<u32, PidUnits> {
    ps.lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let pid = fields.next()?.parse().ok()?;
            let user_unit = fields.next()?;
            let unit = fields.next()?.to_string();
            let user_unit = (user_unit != "-").then(|| user_unit.to_string());
            Some((pid, PidUnits { user_unit, unit }))
        })
        .collect()
}

/// Each listener with what answers for it. A user service wins; then a system service other than the user
/// manager itself; anything else (a scope, a slice, an unknown pid) is unmanaged.
pub fn held_ports(listeners: &[Listener], pid_units: &HashMap<u32, PidUnits>) -> Vec<HeldPort> {
    listeners
        .iter()
        .map(|listener| {
            let holder = match pid_units.get(&listener.pid) {
                Some(PidUnits { user_unit: Some(u), .. }) if u.ends_with(".service") => Holder::Unit(u.clone()),
                Some(PidUnits { unit, .. }) if unit.ends_with(".service") && !unit.starts_with("user@") => {
                    Holder::Unit(unit.clone())
                }
                Some(PidUnits { user_unit: Some(u), .. }) => Holder::Unmanaged(u.clone()),
                Some(PidUnits { unit, .. }) => Holder::Unmanaged(unit.clone()),
                None => Holder::Unmanaged(format!("pid {}", listener.pid)),
            };
            HeldPort { listener: listener.clone(), holder }
        })
        .collect()
}

/// `sha256sum <file>`: the 64 hex digits, or nothing if the file was not read.
pub fn parse_sha256sum(text: &str) -> Option<String> {
    let digest = text.split_whitespace().next()?;
    (digest.len() == 64 && digest.chars().all(|c| c.is_ascii_hexdigit())).then(|| digest.to_ascii_lowercase())
}

#[cfg(test)]
#[path = "systemd_read_tests.rs"]
mod tests;
