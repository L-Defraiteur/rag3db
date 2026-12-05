//! Read-only systemd observation through guarded SSH commands. No environment file is opened, and neither
//! Environment nor ExecStart (which may contain inline credentials) is requested. Running binaries and the
//! native library paths are observed through proc metadata. Environment names come from the declaration.
use std::{
    collections::BTreeSet,
    sync::Arc,
    time::{Duration, Instant},
};

use serde::Deserialize;
use serde_json::{json, Value};

use super::systemd_read::{
    held_ports, parse_listeners, parse_pid_units, parse_sha256sum, parse_unit_show, Exec,
};
use crate::commande::{executer, Annulation, Atelier, BacASable, Commande, Contexte, Garde};
use crate::dataflow::{
    node::{Node, NodeContext},
    node_registry::{ConfigParam, ConfigParamType, DryRun, NodeFactory, NodeSchema},
    port::{PortDef, PortType, PortValue},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    host: String,
    units: Vec<String>,
    #[serde(default)]
    environment_names: Vec<String>,
    health_url: Option<String>,
}

impl Config {
    fn parse(value: &Value) -> Result<Self, String> {
        let c: Self = serde_json::from_value(value.clone())
            .map_err(|e| format!("SystemdReadNode configuration: {e}"))?;
        let host_part = |s: &str| {
            !s.is_empty()
                && s.len() <= 128
                && s.as_bytes()[0].is_ascii_alphanumeric()
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        };
        let host: Vec<_> = c.host.split('@').collect();
        if host.len() > 2 || !host.iter().all(|p| host_part(p)) {
            return Err("SystemdReadNode: host must be a hostname or user@hostname".into());
        }
        if c.units.is_empty()
            || c.units.len() > 32
            || c.units.iter().any(|u| {
                u.len() > 256
                    || !u.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
                    || !u
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"._-@:".contains(&b))
                    || ![".service", ".socket", ".timer", ".scope"]
                        .iter()
                        .any(|s| u.ends_with(s))
            })
        {
            return Err("SystemdReadNode: declare 1 to 32 systemd unit names".into());
        }
        if c.environment_names.len() > 128
            || c.environment_names.iter().any(|n| {
                n.len() > 128
                    || !n
                        .as_bytes()
                        .first()
                        .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
                    || !n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            })
        {
            return Err(
                "SystemdReadNode: environment_names must contain variable names, never assignments"
                    .into(),
            );
        }
        if let Some(url) = &c.health_url {
            let port = url
                .strip_prefix("http://127.0.0.1:")
                .and_then(|u| u.strip_suffix("/sante"));
            if !port.is_some_and(|p| {
                !p.is_empty()
                    && p.bytes().all(|b| b.is_ascii_digit())
                    && p.parse::<u16>().is_ok_and(|p| p > 0)
            }) {
                return Err(
                    "SystemdReadNode: health_url must be http://127.0.0.1:<port>/sante".into(),
                );
            }
        }
        Ok(c)
    }
}

fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn ssh_command(host: &str, remote: &str) -> Commande {
    // The guard already accepts argv. Re-parsing shell quotes here changes literal remote arguments.
    Commande::new(
        "ssh",
        [
            "-T",
            "-oBatchMode=yes",
            "-oConnectTimeout=10",
            "-oStrictHostKeyChecking=yes",
            "-oUpdateHostKeys=no",
            "-oClearAllForwardings=yes",
            "--",
            host,
            remote,
        ],
    )
}

fn checked_digest(
    run: &mut impl FnMut(&str) -> Result<String, String>,
    path: &str,
) -> Result<String, String> {
    if !path.starts_with('/')
        || path.contains(['\n', '\r', '\0'])
        || crate::commande::secret_file(path)
    {
        return Err("SystemdReadNode: executable or library path is invalid or protected".into());
    }
    let text = run(&format!("sha256sum -- {}", quote(path)))?;
    parse_sha256sum(&text).ok_or_else(|| "SystemdReadNode: invalid or missing binary digest".into())
}

fn observe(
    config: &Value,
    run: &mut impl FnMut(&str) -> Result<String, String>,
) -> Result<Value, String> {
    let c = Config::parse(config)?;
    let uid = run("id -u")?.trim().to_string();
    if uid.is_empty() || !uid.bytes().all(|b| b.is_ascii_digit()) {
        return Err("SystemdReadNode: invalid user id".into());
    }
    let runtime = run("printenv XDG_RUNTIME_DIR")?.trim().to_string();
    let linger = run(&format!(
        "loginctl show-user {uid} --property=Linger --no-pager"
    ))?;
    let linger = match linger.trim() {
        "Linger=yes" => true,
        "Linger=no" => false,
        _ => return Err("SystemdReadNode: linger state unavailable".into()),
    };
    let mut units = Vec::new();
    for name in &c.units {
        let text = run(&format!("systemctl --user show --no-pager --property=Id,LoadState,ActiveState,SubState,FragmentPath,DropInPaths,EnvironmentFiles,MainPID -- {}", quote(name)))?;
        let mut unit = parse_unit_show(&text, &[]);
        if unit.id != *name || unit.load_state.is_empty() {
            return Err(format!("SystemdReadNode: incomplete observation of {name}"));
        }
        // Ignore even unsolicited Environment/ExecStart fields from an unexpected server response.
        unit.environment.clear();
        unit.exec = None;
        let mut digest = None;
        let mut libraries = Vec::new();
        if let Some(pid) = unit.main_pid {
            let exe = run(&format!("readlink -- /proc/{pid}/exe"))?
                .trim()
                .to_string();
            if !exe.starts_with('/') || crate::commande::secret_file(&exe) {
                return Err("SystemdReadNode: executable path unavailable or protected".into());
            }
            // Hash the running inode, rather than a replacement at its former pathname.
            digest = Some(checked_digest(run, &format!("/proc/{pid}/exe"))?);
            unit.exec = Some(Exec {
                path: exe,
                argv: Vec::new(),
            });
            let paths = run(&format!(
                "awk '$6 ~ /\\/librag3db[^/]*\\.so/ {{ print $6 }}' /proc/{pid}/maps"
            ))?;
            for path in paths.lines().collect::<BTreeSet<_>>() {
                libraries.push(json!({"path":path, "file_digest":checked_digest(run, path)?, "source":"process_maps"}));
            }
        }
        units.push(json!({"managed":unit.fragment_path.is_some(), "unit":unit, "binary_digest":digest, "libraries":libraries}));
    }
    let ss = run("ss -ltnpH")?;
    let listeners = parse_listeners(&ss);
    let pids: BTreeSet<_> = listeners.iter().map(|l| l.pid).collect();
    if pids.len() > 256 {
        return Err(
            "SystemdReadNode: more than 256 listening processes; narrow the observation".into(),
        );
    }
    let processes = if pids.is_empty() {
        Default::default()
    } else {
        let ids = pids
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        parse_pid_units(&run(&format!("ps -ww -o pid=,uunit=,unit= -p {ids}"))?)
    };
    if pids.iter().any(|pid| !processes.contains_key(pid)) {
        return Err("SystemdReadNode: process units unavailable; a listener disappeared or ps returned an incomplete observation".into());
    }
    // ss cannot expose other users' process owners: keep their addresses explicitly unknown, never silently absent.
    let unattributed_ports: Vec<_> = ss
        .lines()
        .filter_map(|line| {
            let f: Vec<_> = line.split_whitespace().collect();
            let address = *f.get(3)?;
            (f.first() == Some(&"LISTEN") && !listeners.iter().any(|l| l.address == address))
                .then(|| json!({"address":address, "reason":"process owner unavailable"}))
        })
        .collect();
    let health = if let Some(url) = &c.health_url {
        // -q disables .curlrc; no proxy, redirect, response body or arbitrary endpoint is read.
        let code = run(&format!("curl -q --noproxy '*' --proto '=http' --connect-timeout 3 --max-time 5 --silent --output /dev/null --write-out '%{{http_code}}' -- {}", quote(url)))?;
        let status: u16 = code
            .trim()
            .parse()
            .map_err(|_| "SystemdReadNode: invalid health status")?;
        if !(100..600).contains(&status) {
            return Err("SystemdReadNode: health probe unavailable".into());
        }
        json!({"url":url,"http_status":status,"healthy":(200..300).contains(&status)})
    } else {
        Value::Null
    };
    Ok(
        json!({"host":c.host, "units":units, "ports":held_ports(&listeners, &processes), "unattributed_ports":unattributed_ports,
        "environment_names":c.environment_names, "environment_names_source":"declaration",
        "xdg_runtime_dir":if runtime.is_empty() { Value::Null } else { json!(runtime) }, "linger":linger, "health":health}),
    )
}

pub struct SystemdReadNode {
    name: String,
    config: Value,
}

impl Node for SystemdReadNode {
    fn node_type(&self) -> &str {
        "SystemdReadNode"
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn outputs(&self) -> Vec<PortDef> {
        SystemdReadNodeFactory.schema().outputs
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        // The declared hosts come first: an undeclared machine is refused before the guard and before any SSH.
        let c = Config::parse(&self.config)?;
        let hosts = ctx
            .service::<Arc<crate::infra::InfraDeclared>>(crate::infra::INFRA_HOSTS_SERVICE)
            .cloned()
            .ok_or("SystemdReadNode: no infra hosts declared; the backend's manifest declares infra.hosts")?;
        if !hosts.allows(&c.host) {
            return Err(format!(
                "SystemdReadNode: host {} is not among the declared infra.hosts",
                c.host
            ));
        }
        let guard = ctx
            .service::<Arc<Garde>>(crate::dataflow::run_nodes::GARDE_SERVICE)
            .cloned()
            .ok_or("SystemdReadNode: service garde absent")?;
        let source = ctx
            .service::<Arc<dyn crate::code_tools::FileSource>>(
                crate::code_tools::FILE_SOURCE_SERVICE,
            )
            .ok_or("SystemdReadNode: workspace file source absent")?;
        let root = crate::workspace_path::worktree_root(&source.cursor())
            .map(std::path::PathBuf::from)
            .ok_or("SystemdReadNode: workspace root unavailable")?;
        let token = ctx.cancellation();
        let mut atelier = Atelier::dans(&root).avec_max_sortie(1_048_576);
        atelier.annulation = Some(Annulation(Arc::new(move || token.is_cancelled())));
        if let Some(sandbox) =
            ctx.service::<Arc<BacASable>>(crate::dataflow::run_nodes::BAC_A_SABLE_SERVICE)
        {
            atelier = atelier.avec_bac_a_sable(sandbox.as_ref().clone());
        }
        let context = Contexte {
            accorde_par_l_utilisateur: false,
            domaine: Some(root),
        };
        let started = Instant::now();
        let observation = observe(&self.config, &mut |remote| {
            let remaining = Duration::from_secs(120)
                .checked_sub(started.elapsed())
                .filter(|d| !d.is_zero())
                .ok_or("SystemdReadNode: observation deadline exceeded")?;
            atelier.delai = remaining.min(Duration::from_secs(15));
            let command = ssh_command(&c.host, remote);
            let permit = guard
                .autoriser(&command, &context)
                .map_err(|v| format!("SystemdReadNode garde: {:?}: {}", v.decision, v.motif))?;
            let output =
                executer(permit, &atelier).map_err(|e| format!("SystemdReadNode SSH: {e}"))?;
            if output.expiree || output.annulee || output.tronquee {
                return Err("SystemdReadNode: read timed out, cancelled or truncated".into());
            }
            let absent_unit = remote.starts_with("systemctl --user show ")
                && output.code == Some(4)
                && output.stdout.lines().any(|l| l == "LoadState=not-found");
            let absent_runtime = remote == "printenv XDG_RUNTIME_DIR"
                && output.code == Some(1)
                && output.stdout.is_empty();
            if !output.a_reussi() && !absent_unit && !absent_runtime {
                return Err(format!(
                    "SystemdReadNode: read failed (exit {:?}): {remote}",
                    output.code
                ));
            }
            Ok(output.stdout)
        })?;
        ctx.set_output("observation", PortValue::new(observation));
        Ok(())
    }
}

pub struct SystemdReadNodeFactory;
impl NodeFactory for SystemdReadNodeFactory {
    fn node_type(&self) -> &'static str {
        "SystemdReadNode"
    }
    fn dry_run(&self, _: &Value) -> DryRun {
        DryRun::Play
    }
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        Config::parse(config)?;
        Ok(Box::new(SystemdReadNode {
            name: name.into(),
            config: config.clone(),
        }))
    }
    fn schema(&self) -> NodeSchema {
        let param =
            |name: &'static str, param_type, required, description: &'static str| ConfigParam {
                name: name.into(),
                param_type,
                required,
                description: description.into(),
                default: None,
                choices: None,
                json_schema: None,
            };
        NodeSchema {
            node_type:"SystemdReadNode".into(), description:"Observe declared user units through guarded, bounded SSH reads; no environment values are read.".into(),
            inputs:vec![], outputs:vec![PortDef::value("observation", PortType::Map, false)],
            config_params:vec![
                param("host", ConfigParamType::String, true, "SSH hostname or user@hostname; no credentials or options."),
                param("units", ConfigParamType::List, true, "One to 32 declared service, socket, timer or scope names."),
                param("environment_names", ConfigParamType::List, false, "Declared variable names only; files and values are never read."),
                param("health_url", ConfigParamType::String, false, "Optional http://127.0.0.1:<port>/sante on the observed host."),
            ],
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fixture(command: &str) -> Result<String, String> {
        if command.starts_with("systemctl ") {
            assert!(!command.contains("--property=Environment,"));
            assert!(!command.contains(",Environment,"));
            assert!(!command.contains("ExecStart"));
            assert!(!command.contains(" cat "));
            return Ok("Id=demo.service\nLoadState=loaded\nActiveState=active\nSubState=running\nFragmentPath=/etc/systemd/user/demo.service\nDropInPaths=/etc/systemd/user/demo.service.d/lib.conf\nExecStart={ path=/opt/demo ; argv[]=/opt/demo daemon ; ignore_errors=no ; }\nEnvironmentFiles=/private/demo.env (ignore_errors=no)\nMainPID=42\n".into());
        }
        if command.starts_with("readlink ") {
            return Ok("/opt/demo\n".into());
        }
        if command.starts_with("awk ") {
            return Ok("/opt/lib/librag3db.so\n".into());
        }
        if command.starts_with("sha256sum ") {
            return Ok(format!("{}  /opt/demo\n", "a".repeat(64)));
        }
        if command == "ss -ltnpH" {
            return Ok(
                "LISTEN 0 128 127.0.0.1:7991 0.0.0.0:* users:((\"demo\",pid=42,fd=4))".into(),
            );
        }
        if command.starts_with("ps ") {
            return Ok("42 - session-1.scope".into());
        }
        if command == "id -u" {
            return Ok("1000\n".into());
        }
        if command == "printenv XDG_RUNTIME_DIR" {
            return Ok("/run/user/1000\n".into());
        }
        if command.starts_with("loginctl ") {
            return Ok("Linger=yes\n".into());
        }
        if command.starts_with("curl ") {
            return Ok("200".into());
        }
        panic!("undeclared read: {command}");
    }

    #[test]
    fn a_user_unit_is_observed_with_its_drop_ins_and_binary_digest() {
        let result = observe(&json!({"host":"fixture", "units":["demo.service"], "health_url":"http://127.0.0.1:7991/sante"}), &mut fixture).unwrap();
        assert_eq!(result["units"][0]["binary_digest"], "a".repeat(64));
        assert_eq!(
            result["units"][0]["unit"]["drop_ins"][0],
            "/etc/systemd/user/demo.service.d/lib.conf"
        );
        assert_eq!(result["xdg_runtime_dir"], "/run/user/1000");
        assert_eq!(result["linger"], true);
        assert_eq!(result["health"]["healthy"], true);
    }

    #[test]
    fn a_declared_secret_env_value_is_never_read() {
        let mut commands = Vec::new();
        let result = observe(
            &json!({"host":"fixture", "units":["demo.service"], "environment_names":["TOKEN"]}),
            &mut |c| {
                commands.push(c.to_string());
                fixture(c)
            },
        )
        .unwrap();
        assert_eq!(result["environment_names"], json!(["TOKEN"]));
        assert!(!commands.iter().any(|c| c.contains("/private/demo.env")
            || c.contains("--property=Environment,")
            || c.contains(" cat ")));
        assert!(!result.to_string().contains("Environment=TOKEN="));
    }

    #[test]
    fn a_unit_without_a_service_file_is_said_unmanaged() {
        let result = observe(
            &json!({"host":"fixture", "units":["demo.service"]}),
            &mut |c| {
                if c.starts_with("systemctl ") {
                    Ok("Id=demo.service\nLoadState=not-found\nFragmentPath=\n".into())
                } else {
                    fixture(c)
                }
            },
        )
        .unwrap();
        assert_eq!(result["units"][0]["managed"], false);
        assert!(result["ports"][0]["holder"]["Unmanaged"].is_string());
    }
    #[test]
    fn systemd_read_is_reachable_in_the_registry_and_played_dry_without_a_guard_it_fails_closed() {
        let mut registry = crate::dataflow::node_registry::NodeRegistry::new();
        crate::dataflow::node_factories::register_builtins(&mut registry);
        assert_eq!(
            registry.dry_run("SystemdReadNode", &json!({})),
            Some(crate::dataflow::node_registry::DryRun::Play)
        );
        let mut node = registry
            .create(
                "SystemdReadNode",
                "observe",
                &json!({"host":"fixture", "units":["demo.service"]}),
            )
            .unwrap();
        let mut services = crate::dataflow::services::ServiceRegistry::new();
        services.register(crate::infra::INFRA_HOSTS_SERVICE, declared(&["fixture"]));
        assert!(node
            .execute(&mut NodeContext::with_services(Arc::new(services)))
            .unwrap_err()
            .contains("garde"));
    }

    #[test]
    fn a_failed_read_is_not_an_empty_success() {
        assert!(observe(
            &json!({"host":"fixture", "units":["demo.service"]}),
            &mut |_| Err("connection failed".into())
        )
        .is_err());
    }

    #[test]
    fn injected_hosts_units_and_health_urls_are_rejected_before_any_read() {
        for config in [
            json!({"host":"-oProxyCommand=evil", "units":["demo.service"]}),
            json!({"host":"fixture", "units":["demo.service; touch /tmp/x"]}),
            json!({"host":"fixture", "units":["demo.service"], "health_url":"http://example.org/sante"}),
            json!({"host":"fixture", "units":["demo.service"], "environment_names":["TOKEN=secret"]}),
        ] {
            assert!(observe(&config, &mut |_| panic!("invalid configuration executed")).is_err());
        }
    }
    /// The manifest's `infra.hosts`, as a backend registers it for its graphs.
    fn declared(hosts: &[&str]) -> Arc<crate::infra::InfraDeclared> {
        Arc::new(crate::infra::InfraDeclared { hosts: hosts.iter().map(|h| h.to_string()).collect() })
    }

    /// A context with a guard that would let `ssh` run (auto mode), a working tree, and the given declared hosts:
    /// a refusal that names the hosts proves the node stopped before the guard and before any SSH.
    fn context_with(hosts: Option<&[&str]>, root: &std::path::Path) -> NodeContext {
        let mut services = crate::dataflow::services::ServiceRegistry::new();
        services.register(
            crate::dataflow::run_nodes::GARDE_SERVICE,
            Arc::new(Garde::new(crate::commande::Mode::Auto)),
        );
        let source: Arc<dyn crate::code_tools::FileSource> = Arc::new(crate::code_tools::WorkingTree::new(root));
        services.register(crate::code_tools::FILE_SOURCE_SERVICE, source);
        if let Some(hosts) = hosts {
            services.register(crate::infra::INFRA_HOSTS_SERVICE, declared(hosts));
        }
        NodeContext::with_services(Arc::new(services))
    }

    #[test]
    fn an_undeclared_host_is_refused_before_the_guard_and_any_ssh() {
        let root = tempfile::tempdir().unwrap();
        let mut node = SystemdReadNodeFactory
            .create("observe", &json!({"host":"fixture.invalid", "units":["demo.service"]}))
            .unwrap();
        let error = node.execute(&mut context_with(Some(&["luciepc"]), root.path())).unwrap_err();
        assert!(error.contains("not among the declared infra.hosts"), "{error}");
        assert!(error.contains("fixture.invalid"), "the refusal names the host: {error}");
        // The same user and machine under another spelling is another host: nothing is implied.
        let mut node = SystemdReadNodeFactory
            .create("observe", &json!({"host":"lucied@luciepc", "units":["demo.service"]}))
            .unwrap();
        let error = node.execute(&mut context_with(Some(&["luciepc"]), root.path())).unwrap_err();
        assert!(error.contains("not among the declared infra.hosts"), "{error}");
    }

    #[test]
    fn without_declared_hosts_every_read_is_refused_before_any_ssh() {
        let root = tempfile::tempdir().unwrap();
        let mut node = SystemdReadNodeFactory
            .create("observe", &json!({"host":"fixture.invalid", "units":["demo.service"]}))
            .unwrap();
        let error = node.execute(&mut context_with(None, root.path())).unwrap_err();
        assert!(error.contains("no infra hosts declared"), "{error}");
    }

    #[test]
    fn a_manifest_declares_its_infra_hosts_and_refuses_anything_else_there() {
        let chemin = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code/backend.json");
        let base: Value = serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
        let mut avec = base.clone();
        avec["infra"] = json!({"hosts": ["luciepc", "lucied@luciepc"]});
        let manifeste: crate::backend::BackendManifest =
            serde_json::from_value(avec).expect("a manifest may declare infra.hosts");
        let relu = serde_json::to_value(&manifeste).unwrap();
        let infra: crate::infra::InfraDeclared =
            serde_json::from_value(relu["infra"].clone()).expect("infra.hosts is kept by the manifest");
        assert!(infra.allows("luciepc") && infra.allows("lucied@luciepc") && !infra.allows("luciepc.lan"));
        let mut autre = base;
        autre["infra"] = json!({"hosts": ["luciepc"], "commands": ["rm -rf /"]});
        assert!(serde_json::from_value::<crate::backend::BackendManifest>(autre).is_err());
    }

    #[test]
    fn a_guard_refusal_stops_systemd_observation_before_ssh() {
        let root = tempfile::tempdir().unwrap();
        let mut services = crate::dataflow::services::ServiceRegistry::new();
        services.register(crate::infra::INFRA_HOSTS_SERVICE, declared(&["fixture.invalid"]));
        services.register(
            crate::dataflow::run_nodes::GARDE_SERVICE,
            Arc::new(Garde::new(crate::commande::Mode::Standard)),
        );
        let source: Arc<dyn crate::code_tools::FileSource> =
            Arc::new(crate::code_tools::WorkingTree::new(root.path()));
        services.register(crate::code_tools::FILE_SOURCE_SERVICE, source);
        let mut ctx = NodeContext::with_services(Arc::new(services));
        let mut node = SystemdReadNodeFactory
            .create(
                "observe",
                &json!({"host":"fixture.invalid", "units":["demo.service"]}),
            )
            .unwrap();
        let error = node.execute(&mut ctx).unwrap_err();
        assert!(error.contains("garde"), "{error}");
    }

    #[test]
    fn the_native_library_is_reported_from_process_maps_and_hidden_socket_owners_stay_unknown() {
        let result = observe(
            &json!({"host":"fixture", "units":["demo.service"]}),
            &mut |c| {
                if c == "ss -ltnpH" {
                    return Ok("LISTEN 0 128 127.0.0.1:8000 0.0.0.0:*".into());
                }
                fixture(c)
            },
        )
        .unwrap();
        assert_eq!(
            result["units"][0]["libraries"][0]["path"],
            "/opt/lib/librag3db.so"
        );
        assert_eq!(
            result["units"][0]["libraries"][0]["file_digest"],
            "a".repeat(64)
        );
        assert_eq!(result["environment_names_source"], "declaration");
        assert_eq!(result["unattributed_ports"][0]["address"], "127.0.0.1:8000");
    }
    #[test]
    fn a_disappeared_process_is_not_reported_as_unmanaged() {
        let result = observe(
            &json!({"host":"fixture", "units":["demo.service"]}),
            &mut |c| {
                if c.starts_with("ps ") {
                    assert!(c.starts_with("ps -ww "), "unit names must not be truncated");
                    return Ok(String::new());
                }
                fixture(c)
            },
        );
        assert!(result.unwrap_err().contains("process units unavailable"));
    }
    #[test]
    fn remote_quotes_reach_ssh_as_one_argument_without_local_expansion() {
        observe(&json!({"host":"fixture", "units":["demo.service"], "health_url":"http://127.0.0.1:7991/sante"}), &mut |remote| {
            let command = ssh_command("fixture", remote);
            assert_eq!(command.programme, "ssh");
            assert_eq!(command.args[command.args.len() - 2], "fixture");
            assert_eq!(command.args.last().unwrap(), remote);
            fixture(remote)
        }).unwrap();
    }
    #[test]
    fn systemd_node_is_counted_with_glob_and_exposes_its_exact_ports_and_tool_schema() {
        let mut registry = crate::dataflow::node_registry::NodeRegistry::new();
        crate::dataflow::node_factories::register_builtins(&mut registry);
        for name in ["GlobNode", "ChunkTextNode", "SparseRankNode"] {
            assert!(
                registry.schema(name).is_some(),
                "preserve upstream node {name}"
            );
        }
        assert_eq!(
            registry.types().len(),
            crate::dataflow::node_factories::BUILTIN_NODE_COUNT
        );
        let config = json!({"host":"fixture.invalid", "units":["demo.service"]});
        let node = registry
            .create("SystemdReadNode", "observe", &config)
            .unwrap();
        let schema = registry.schema_for("SystemdReadNode", &config).unwrap();
        assert!(schema.inputs.is_empty());
        assert!(node.inputs().is_empty());
        for ports in [schema.outputs, node.outputs()] {
            assert_eq!(ports.len(), 1);
            assert_eq!(ports[0].name, "observation");
            assert_eq!(ports[0].port_type, PortType::Map);
            assert!(!ports[0].required);
        }
        let defs = crate::tools::tool_defs(&registry);
        assert_eq!(
            defs.len(),
            crate::dataflow::node_factories::BUILTIN_NODE_COUNT
        );
        let def = defs.iter().find(|d| d.name == "SystemdReadNode").unwrap();
        assert_eq!(def.parameters["required"], json!(["host", "units"]));
        assert_eq!(def.parameters["properties"]["host"]["type"], "string");
        assert_eq!(def.parameters["properties"]["units"]["type"], "array");
        let encoded = crate::tools::tool_defs_openai(&registry);
        assert!(encoded
            .iter()
            .any(|d| d["function"]["name"] == "SystemdReadNode"));
        assert_eq!(encoded.len(), defs.len());
    }

    #[test]
    fn a_declared_tool_reaches_systemd_read_and_stops_at_the_missing_guard() {
        use crate::agent::ToolBox;
        let mut nodes = crate::dataflow::node_registry::NodeRegistry::new();
        crate::dataflow::node_factories::register_builtins(&mut nodes);
        let tool = crate::dataflow::GraphTool::from_mermaid(
            "%% tool: observe_fixture\n%% description: Observe a fake host\n%% param: host string! -- Host\n%% param: units list! -- Units\n%% result: observe.observation\ngraph LR\n observe[\"SystemdReadNode(host=$host, units=$units)\"]\n"
        ).and_then(|t| t.bind(&nodes)).unwrap();
        let mut tools = crate::dataflow::GraphToolRegistry::new();
        tools.register(tool).unwrap();
        let mut services = crate::dataflow::ServiceRegistry::new();
        services.register(crate::infra::INFRA_HOSTS_SERVICE, declared(&["fixture.invalid"]));
        let toolbox = crate::agent::GraphToolBox::new(&tools, &nodes, Arc::new(services));
        assert_eq!(toolbox.tool_defs()[0].name, "observe_fixture");
        let call = crate::llm::ToolCall::new(
            "fixture-call",
            "observe_fixture",
            json!({"host":"fixture.invalid", "units":["demo.service"]}).to_string(),
        );
        let reply = toolbox.call(&call);
        assert_eq!(reply.tool_call_id.as_deref(), Some("fixture-call"));
        assert!(
            reply
                .content
                .contains("SystemdReadNode: service garde absent"),
            "{}",
            reply.content
        );
    }
}
