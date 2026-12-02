use std::collections::HashMap;

use super::{
    held_ports, parse_env_file, parse_listeners, parse_pid_units, parse_sha256sum, parse_unit_show, EnvValue, EnvVar,
    EnvironmentFile, Exec, Holder,
};

// The fixtures have the shape of what `systemctl --user show`, `ss -ltnpH` and `ps` printed at luciepc on
// 2 December 2026, with every path, pid, unit instance and value made up. A value is either under a plain name of
// `PLAIN` or starts with `fake-` (`the_fixtures_carry_no_value_outside_the_plain_list`).

/// The names whose values a reading may keep, in these witnesses.
const PLAIN: &[&str] = &["IDLE_MIN", "PORT", "RUST_LOG", "JUDGE_CMD"];

const HOST_SHOW: &str = "Id=example-host.service
LoadState=loaded
ActiveState=active
SubState=running
FragmentPath=/home/user/.config/systemd/user/example-host.service
DropInPaths=/home/user/.config/systemd/user/example-host.service.d/lib.conf /home/user/.config/systemd/user/example-host.service.d/idle.conf /home/user/.config/systemd/user/example-host.service.d/nofile.conf
MainPID=1001
ExecStart={ path=/home/user/.local/bin/example-host ; argv[]=/home/user/.local/bin/example-host daemon ; ignore_errors=no ; start_time=[n/a] ; stop_time=[n/a] ; pid=0 ; code=(null) ; status=0/0 }
Environment=IDLE_MIN=0
EnvironmentFiles=/home/user/.config/example/host.env (ignore_errors=yes)
";

/// An instance of a templated unit: an empty `Environment=`, a required environment file.
const EMBED_SHOW: &str = "Id=example-embed@model.service
DropInPaths=/home/user/.config/systemd/user/example-embed@.service.d/journal.conf
MainPID=1003
ExecStart={ path=/home/user/.local/bin/example-embed ; argv[]=/home/user/.local/bin/example-embed --address ${EMBED_ADDR} ; ignore_errors=no ; start_time=[n/a] ; stop_time=[n/a] ; pid=0 ; code=(null) ; status=0/0 }
Environment=
EnvironmentFiles=/home/user/.config/example/model.env (ignore_errors=no)
";

const QUOTED_SHOW: &str = "Environment=\"JUDGE_CMD=/opt/judge --strict\" PORT=7000 API_TOKEN=fake-token-0123456789\n";

const ENV_FILE: &str = "# a comment\nRUST_LOG=info\nexport API_KEY='fake-sk-0123456789abcdef'\nEMBED_MODEL=fake-model\n\nBROKEN LINE\n";

/// Three listeners: a host and an embedding service under their units, a demo host started by hand in a session.
const SS: &str = "LISTEN 0      4096                                127.0.0.1:7000  0.0.0.0:* users:((\"example-host\",pid=1001,fd=5))
LISTEN 0      128                                 127.0.0.1:7001  0.0.0.0:* users:((\"example-host\",pid=1002,fd=4))
LISTEN 0      128                                 127.0.0.1:7002  0.0.0.0:* users:((\"example-embed\",pid=1003,fd=13))
";

const PS: &str = "   1001 example-host.service            user@1000.service
   1002 -                               session-c1.scope
   1003 example-embed@model.service     user@1000.service
";

#[test]
fn a_user_unit_is_observed_with_its_drop_ins_and_exec() {
    let unit = parse_unit_show(HOST_SHOW, PLAIN);
    assert_eq!(unit.id, "example-host.service");
    assert_eq!((unit.load_state.as_str(), unit.active_state.as_str(), unit.sub_state.as_str()), ("loaded", "active", "running"));
    assert_eq!(unit.main_pid, Some(1001));
    assert_eq!(unit.fragment_path.as_deref(), Some("/home/user/.config/systemd/user/example-host.service"));
    assert_eq!(
        unit.drop_ins.iter().map(|p| p.rsplit('/').next().unwrap()).collect::<Vec<_>>(),
        ["lib.conf", "idle.conf", "nofile.conf"]
    );
    assert_eq!(
        unit.exec,
        Some(Exec {
            path: "/home/user/.local/bin/example-host".into(),
            argv: vec!["/home/user/.local/bin/example-host".into(), "daemon".into()],
        })
    );
    assert_eq!(unit.environment_files, [EnvironmentFile { path: "/home/user/.config/example/host.env".into(), optional: true }]);
    assert_eq!(unit.environment, [EnvVar { name: "IDLE_MIN".into(), value: EnvValue::Plain("0".into()) }]);
}

#[test]
fn an_empty_environment_gives_no_variable_and_a_required_file_is_not_optional() {
    let unit = parse_unit_show(EMBED_SHOW, PLAIN);
    assert_eq!(unit.id, "example-embed@model.service");
    assert!(unit.environment.is_empty(), "{:?}", unit.environment);
    assert_eq!(unit.environment_files, [EnvironmentFile { path: "/home/user/.config/example/model.env".into(), optional: false }]);
    // A property not asked for stays unknown, it is not guessed.
    assert_eq!(unit.active_state, "");
    assert_eq!(unit.exec.as_ref().map(|e| e.argv.last().unwrap().as_str()), Some("${EMBED_ADDR}"));
}

#[test]
fn a_quoted_environment_value_keeps_its_spaces() {
    let unit = parse_unit_show(QUOTED_SHOW, PLAIN);
    assert_eq!(
        unit.environment,
        [
            EnvVar { name: "JUDGE_CMD".into(), value: EnvValue::Plain("/opt/judge --strict".into()) },
            EnvVar { name: "PORT".into(), value: EnvValue::Plain("7000".into()) },
            EnvVar { name: "API_TOKEN".into(), value: EnvValue::Secret },
        ]
    );
}

#[test]
fn an_environment_value_outside_the_plain_list_is_kept_as_its_name_only() {
    let vars = parse_env_file(ENV_FILE, PLAIN);
    assert_eq!(
        vars,
        [
            EnvVar { name: "RUST_LOG".into(), value: EnvValue::Plain("info".into()) },
            EnvVar { name: "API_KEY".into(), value: EnvValue::Secret },
            EnvVar { name: "EMBED_MODEL".into(), value: EnvValue::Secret },
        ]
    );
    // With no plain list at all, nothing is kept but names.
    let unit = parse_unit_show(QUOTED_SHOW, &[]);
    assert!(unit.environment.iter().all(|v| v.value == EnvValue::Secret), "{:?}", unit.environment);
    let said = format!("{vars:?} {unit:?} {}", serde_json::to_string(&unit).unwrap());
    assert!(!said.contains("fake-"), "a value came out: {said}");
    assert!(!said.contains("/opt/judge"), "a value came out: {said}");
}

#[test]
fn a_port_held_outside_any_unit_is_said_unmanaged() {
    let ports = held_ports(&parse_listeners(SS), &parse_pid_units(PS));
    let by_port: HashMap<&str, &Holder> = ports.iter().map(|h| (h.listener.address.as_str(), &h.holder)).collect();
    assert_eq!(by_port.len(), 3, "{ports:?}");
    assert_eq!(by_port["127.0.0.1:7000"], &Holder::Unit("example-host.service".into()));
    assert_eq!(by_port["127.0.0.1:7002"], &Holder::Unit("example-embed@model.service".into()));
    assert_eq!(by_port["127.0.0.1:7001"], &Holder::Unmanaged("session-c1.scope".into()));
    let demo = ports.iter().find(|h| h.listener.address == "127.0.0.1:7001").unwrap();
    assert_eq!((demo.listener.pid, demo.listener.program.as_str()), (1002, "example-host"));
}

#[test]
fn the_binary_digest_is_read_from_sha256sum() {
    let digest = "9f2c".repeat(16);
    assert_eq!(parse_sha256sum(&format!("{digest}  /home/user/.local/bin/example-host\n")).as_deref(), Some(digest.as_str()));
    assert_eq!(parse_sha256sum("sha256sum: /nope: No such file or directory\n"), None);
}

/// Every `NAME=value` the fixtures carry, in `Environment=` lines and environment files.
fn fixture_assignments() -> Vec<(String, String)> {
    let mut found = Vec::new();
    for fixture in [HOST_SHOW, EMBED_SHOW, QUOTED_SHOW] {
        for line in fixture.lines() {
            if let Some(rest) = line.strip_prefix("Environment=") {
                for word in super::split_quoted(rest) {
                    if let Some((name, value)) = word.split_once('=') {
                        found.push((name.to_string(), value.to_string()));
                    }
                }
            }
        }
    }
    for line in ENV_FILE.lines().map(str::trim).filter(|l| !l.starts_with('#')) {
        if let Some((name, value)) = line.strip_prefix("export ").unwrap_or(line).split_once('=') {
            found.push((name.to_string(), value.trim_matches('\'').to_string()));
        }
    }
    found
}

#[test]
fn the_fixtures_carry_no_value_outside_the_plain_list() {
    let found = fixture_assignments();
    assert!(found.len() >= 7, "the scan reads the fixtures: {found:?}");
    let real: Vec<_> = found.iter().filter(|(name, value)| !PLAIN.contains(&name.as_str()) && !value.starts_with("fake-")).collect();
    assert!(real.is_empty(), "a fixture carries a value that is neither under a plain name nor made up: {real:?}");
}
