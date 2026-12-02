//! Read-only systemd observation through guarded SSH commands.
#[cfg(test)]
use serde_json::Value;

#[cfg(test)]
fn observe(_config: &Value, _run: &mut impl FnMut(&str) -> Result<String, String>) -> Result<Value, String> {
    Err("SystemdReadNode is not implemented".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fixture(command: &str) -> Result<String, String> {
        if command.starts_with("systemctl ") {
            assert!(!command.contains("--property=Environment,"));
            assert!(!command.contains(" cat "));
            return Ok("Id=demo.service\nLoadState=loaded\nActiveState=active\nSubState=running\nFragmentPath=/etc/systemd/user/demo.service\nDropInPaths=/etc/systemd/user/demo.service.d/lib.conf\nExecStart={ path=/opt/demo ; argv[]=/opt/demo daemon ; ignore_errors=no ; }\nEnvironmentFiles=/private/demo.env (ignore_errors=no)\nMainPID=42\n".into());
        }
        if command.starts_with("sha256sum ") { return Ok(format!("{}  /opt/demo\n", "a".repeat(64))); }
        if command == "ss -ltnpH" { return Ok("LISTEN 0 128 127.0.0.1:7991 0.0.0.0:* users:((\"demo\",pid=42,fd=4))".into()); }
        if command.starts_with("ps ") { return Ok("42 - session-1.scope".into()); }
        if command == "id -u" { return Ok("1000\n".into()); }
        if command == "printenv XDG_RUNTIME_DIR" { return Ok("/run/user/1000\n".into()); }
        if command.starts_with("loginctl ") { return Ok("Linger=yes\n".into()); }
        if command.starts_with("curl ") { return Ok("200".into()); }
        panic!("undeclared read: {command}");
    }

    #[test]
    fn a_user_unit_is_observed_with_its_drop_ins_and_binary_digest() {
        let result = observe(&json!({"host":"fixture", "units":["demo.service"], "health_url":"http://127.0.0.1:7991/sante"}), &mut fixture).unwrap();
        assert_eq!(result["units"][0]["binary_digest"], "a".repeat(64));
        assert_eq!(result["units"][0]["unit"]["drop_ins"][0], "/etc/systemd/user/demo.service.d/lib.conf");
        assert_eq!(result["xdg_runtime_dir"], "/run/user/1000");
        assert_eq!(result["linger"], true);
        assert_eq!(result["health"]["healthy"], true);
    }

    #[test]
    fn a_declared_secret_env_value_is_never_read() {
        let mut commands = Vec::new();
        let result = observe(&json!({"host":"fixture", "units":["demo.service"], "environment_names":["TOKEN"]}), &mut |c| {
            commands.push(c.to_string());
            fixture(c)
        }).unwrap();
        assert_eq!(result["environment_names"], json!(["TOKEN"]));
        assert!(!commands.iter().any(|c| c.contains("/private/demo.env") || c.contains("--property=Environment,") || c.contains(" cat ")));
        assert!(!result.to_string().contains("Environment=TOKEN="));
    }

    #[test]
    fn a_unit_without_a_service_file_is_said_unmanaged() {
        let result = observe(&json!({"host":"fixture", "units":["demo.service"]}), &mut |c| {
            if c.starts_with("systemctl ") { Ok("Id=demo.service\nLoadState=not-found\nFragmentPath=\n".into()) } else { fixture(c) }
        }).unwrap();
        assert_eq!(result["units"][0]["managed"], false);
        assert!(result["ports"][0]["holder"]["Unmanaged"].is_string());
    }
    #[test]
    fn systemd_read_is_reachable_in_the_registry_and_played_dry_without_a_guard_it_fails_closed() {
        let mut registry = crate::dataflow::node_registry::NodeRegistry::new();
        crate::dataflow::node_factories::register_builtins(&mut registry);
        assert_eq!(registry.dry_run("SystemdReadNode", &json!({})), Some(crate::dataflow::node_registry::DryRun::Play));
        let mut node = registry.create("SystemdReadNode", "observe", &json!({"host":"fixture", "units":["demo.service"]})).unwrap();
        assert!(node.execute(&mut crate::dataflow::node::NodeContext::new()).unwrap_err().contains("garde"));
    }

    #[test]
    fn a_failed_read_is_not_an_empty_success() {
        assert!(observe(&json!({"host":"fixture", "units":["demo.service"]}), &mut |_| Err("connection failed".into())).is_err());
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

}
