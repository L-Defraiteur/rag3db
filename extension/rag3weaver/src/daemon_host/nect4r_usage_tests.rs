//! Real browser, real IDE host and relay, synthetic loopback nect4r only.
use crate::daemon_host::atelier_fichiers::tests::atelier;
use crate::ide::{
    nect4r_links::{Links, TEST_LINKS},
    nect4r_relay::{CustomerKeySource, Relay, TEST_RELAY},
};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

static SERIAL: Mutex<()> = Mutex::new(());
const KEY: &str = "nk-cus-hive-usage-synthetic-only";
struct SyntheticKey;
impl CustomerKeySource for SyntheticKey {
    fn key(&self) -> Result<String, String> {
        Ok(KEY.into())
    }
}
struct Harness {
    base: String,
    mode: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<(String, String)>>>,
    stop: Arc<AtomicBool>,
    host_thread: Option<std::thread::JoinHandle<()>>,
    upstream_thread: Option<std::thread::JoinHandle<()>>,
    previous_relay: Option<Relay>,
    previous_links: Option<Links>,
    _dir: tempfile::TempDir,
    _serial: std::sync::MutexGuard<'static, ()>,
}
fn summary(mode: usize) -> Value {
    let mut value = json!({
        "account":{"id":"acc_synthetic","name":"Synthetic customer"},"month":"2026-12","month_spend_micro":11600000,"currency":"EUR",
        "credits":{"balance_micro":18400000,"granted_micro":30000000,"currency":"EUR","low_threshold_ratio":0.1},
        "state":"active","top_up":{"enabled":true,"below_ratio":0.2,"pack":"Synthetic pack","monthly_limit":null,"last_attempt":null},"trial":null
    });
    if mode == 4 {
        value["credits"].as_object_mut().unwrap().remove("currency");
    }
    if mode == 5 {
        value["trial"] = json!({"cap_micro":30000000,"spent_micro":11600000,"currency":"EUR","ends_at":"2026-12-16T00:00:00.000Z"});
    }
    value
}
fn usage(path: &str, mode: usize) -> Value {
    let parsed = url::Url::parse(&format!("http://synthetic.test{path}")).unwrap();
    let params: std::collections::HashMap<String, String> =
        parsed.query_pairs().into_owned().collect();
    let month = params.get("month").map(String::as_str).unwrap_or("2026-12");
    let by = params.get("group_by").map(String::as_str).unwrap_or("day");
    json!({"month":month,"rows":[{"group":{"by":by,"value":if by=="task"{"synthetic task".into()}else{format!("{month}-01")},"label":null},"calls":41,"input_tokens":900000,"output_tokens":140000,"cached_input_tokens":300000,"cost_micro":2600000,"currency":"EUR","cap_micro":null}],
        "totals":{"calls":214,"input_tokens":3900000,"output_tokens":610000,"cached_input_tokens":1200000,"cost_micro":11600000,"currency":"EUR","reserved_micro":120000,"saved_by_cache_micro":900000,"refused_by_cap":2},
        "next_cursor":if mode==3 {Some("synthetic-next")}else{None}})
}
impl Harness {
    fn new(links: Links) -> Self {
        let serial = SERIAL.lock().unwrap_or_else(|p| p.into_inner());
        let mode = Arc::new(AtomicUsize::new(0));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let upstream = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let upstream_base = format!("http://{}", upstream.server_addr().to_ip().unwrap());
        let (mode2, seen2, stop2) = (mode.clone(), seen.clone(), stop.clone());
        let upstream_thread = std::thread::spawn(move || {
            while !stop2.load(Ordering::SeqCst) {
                let Some(request) = upstream
                    .recv_timeout(std::time::Duration::from_millis(100))
                    .unwrap()
                else {
                    continue;
                };
                let auth = request
                    .headers()
                    .iter()
                    .find(|h| h.field.equiv("Authorization"))
                    .map(|h| h.value.to_string())
                    .unwrap_or_default();
                seen2
                    .lock()
                    .unwrap()
                    .push((request.url().into(), auth.clone()));
                let state = mode2.load(Ordering::SeqCst);
                let (status, body) = if auth != format!("Bearer {KEY}") {
                    (
                        401,
                        json!({"error":{"code":"invalid_api_key","message":"synthetic key required"}}),
                    )
                } else if state == 1 {
                    (
                        503,
                        json!({"error":{"code":"upstream_unavailable","message":"synthetic refusal"}}),
                    )
                } else if state == 2 {
                    (
                        403,
                        json!({"error":{"code":"insufficient_scope","message":format!("refused {KEY}")}}),
                    )
                } else if request.url().starts_with("/v1/me/usage") {
                    (200, usage(request.url(), state))
                } else if request.url() == "/v1/me" {
                    (200, summary(state))
                } else {
                    (
                        404,
                        json!({"error":{"code":"not_found","message":"not part of this fixture"}}),
                    )
                };
                let response = tiny_http::Response::from_string(body.to_string())
                    .with_status_code(status)
                    .with_header(
                        tiny_http::Header::from_bytes("Content-Type", "application/json").unwrap(),
                    );
                let _ = request.respond(response);
            }
        });
        let previous_relay = TEST_RELAY.lock().unwrap().replace(Relay {
            base: upstream_base,
            key: Arc::new(SyntheticKey),
        });
        let previous_links = TEST_LINKS.lock().unwrap().replace(links);
        let dir = tempfile::tempdir().unwrap();
        let workshop = atelier(dir.path());
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let server = tiny_http::Server::from_listener(listener, None).unwrap();
        let host = workshop.host.clone();
        let host_thread = std::thread::spawn(move || {
            crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".into()))
        });
        Self {
            base,
            mode,
            seen,
            stop,
            host_thread: Some(host_thread),
            upstream_thread: Some(upstream_thread),
            previous_relay,
            previous_links,
            _dir: dir,
            _serial: serial,
        }
    }
    fn open(&self, n: &mut super::navigateur::Navigateur) {
        n.aller(
            &format!("{}/ide/entrer?jeton=j", self.base),
            "location.pathname.startsWith('/ide/')",
        );
        n.aller(
            &format!("{}/ide/usage", self.base),
            "!!document.querySelector('[data-usage]')",
        );
    }
}
impl Drop for Harness {
    fn drop(&mut self) {
        let _ = std::panic::catch_unwind(|| {
            crate::daemon_host::tests::demander("POST", &format!("{}/arret", self.base), Some("j"))
        });
        if let Some(thread) = self.host_thread.take() {
            let _ = thread.join();
        }
        *TEST_RELAY.lock().unwrap_or_else(|p| p.into_inner()) = self.previous_relay.take();
        *TEST_LINKS.lock().unwrap_or_else(|p| p.into_inner()) = self.previous_links.take();
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.upstream_thread.take() {
            let _ = thread.join();
        }
    }
}
#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "browser witness: run with navigateur and RAG3WEAVER_EXIGER_NAVIGATEUR=1"
)]
fn the_hives_usage_is_read_through_the_host_without_exposing_its_key() {
    use super::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) =
        navigateur_ou_saut("the_hives_usage_is_read_through_the_host_without_exposing_its_key")
    else {
        return;
    };
    let h = Harness::new(Links::default());
    let mut n = Navigateur::lancer(&binary);
    h.open(&mut n);
    n.attendre(
        "document.querySelector('[data-balance]')?.innerText.includes('18.40')",
        "credits read from nect4r",
    );
    assert!(n
        .evaluer("document.querySelector('[data-current-spend]').innerText")
        .as_str()
        .unwrap()
        .contains("11.60"));
    assert_eq!(
        n.evaluer("document.querySelector('[data-topup]').disabled"),
        json!(true)
    );
    assert_eq!(
        n.evaluer("!!document.querySelector('a[data-upgrade]')"),
        json!(false)
    );
    n.cliquer("[data-group-by=task]");
    n.attendre(
        "document.querySelector('[data-usage-rows]')?.innerText.includes('synthetic task')",
        "usage grouped by task",
    );
    n.evaluer("(()=>{const e=document.querySelector('[data-usage-month]');Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(e,'2026-11');e.dispatchEvent(new Event('input',{bubbles:true}));return true})()");
    n.attendre(
        "document.querySelector('[data-usage-period]')?.textContent==='2026-11'",
        "the requested month, not the current summary's month",
    );
    assert!(n
        .evaluer("document.querySelector('[data-current-spend]').innerText")
        .as_str()
        .unwrap()
        .contains("2026-12"));
    assert!(
        !n.evaluer("document.documentElement.outerHTML")
            .as_str()
            .unwrap()
            .contains(KEY),
        "the Customer key stays at the host"
    );
    let seen = h.seen.lock().unwrap().clone();
    assert!(seen.iter().any(|(p, _)| p == "/v1/me"));
    assert!(seen
        .iter()
        .any(|(p, _)| p.contains("group_by=task") && p.contains("month=2026-11")));
    assert!(
        seen.iter()
            .all(|(p, k)| p.starts_with("/v1/me") && k == &format!("Bearer {KEY}")),
        "only the customer's endpoints, authenticated at the host"
    );
    h.mode.store(3, Ordering::SeqCst);
    n.aller(
        &format!("{}/ide/usage", h.base),
        "!!document.querySelector('[data-usage-partial]')",
    );
    assert!(
        n.evaluer("document.querySelector('[data-usage-totals]').innerText")
            .as_str()
            .unwrap()
            .contains("214"),
        "monthly totals come from the API, not the first row"
    );
    n.cliquer("[data-lang=fr]");
    n.attendre(
        "document.querySelector('[data-usage] h1')?.textContent==='Mon usage'",
        "French without replacing the page",
    );
}
#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "browser witness: run with navigateur and RAG3WEAVER_EXIGER_NAVIGATEUR=1"
)]
fn configured_usage_actions_are_links_but_never_invented_commercial_addresses() {
    use super::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut(
        "configured_usage_actions_are_links_but_never_invented_commercial_addresses",
    ) else {
        return;
    };
    let h = Harness::new(Links {
        topup: Some("https://billing.example.test/pay".into()),
        upgrade: Some("http://localhost:4812/info".into()),
    });
    let mut n = Navigateur::lancer(&binary);
    h.mode.store(5, Ordering::SeqCst);
    h.open(&mut n);
    n.attendre(
        "!!document.querySelector('a[data-topup]')&&!!document.querySelector('a[data-upgrade]')",
        "configured actions",
    );
    assert_eq!(
        n.evaluer("document.querySelector('a[data-topup]').href"),
        json!("https://billing.example.test/pay")
    );
    assert_eq!(
        n.evaluer("document.querySelector('a[data-upgrade]').href"),
        json!("http://localhost:4812/info")
    );
    n.attendre(
        "!!document.querySelector('[data-usage-trial]')",
        "the trial explicitly returned by nect4r",
    );
    assert!(!n
        .evaluer("document.documentElement.outerHTML")
        .as_str()
        .unwrap()
        .contains(KEY));
}
#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "browser witness: run with navigateur and RAG3WEAVER_EXIGER_NAVIGATEUR=1"
)]
fn unavailable_or_invalid_usage_never_becomes_zero_or_a_success() {
    use super::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) =
        navigateur_ou_saut("unavailable_or_invalid_usage_never_becomes_zero_or_a_success")
    else {
        return;
    };
    let h = Harness::new(Links::default());
    let mut n = Navigateur::lancer(&binary);
    for (mode, code) in [
        (1, "nect4r_unavailable"),
        (2, "insufficient_scope"),
        (4, "usage_invalid_response"),
    ] {
        h.mode.store(mode, Ordering::SeqCst);
        h.open(&mut n);
        n.attendre(&format!("[...document.querySelectorAll('[data-usage-error]')].some(e=>e.innerText.includes({}))",json!(code)),"the named failure");
        assert_eq!(
            n.evaluer("!!document.querySelector('[data-balance]')"),
            json!(false)
        );
        assert!(!n
            .evaluer("document.documentElement.outerHTML")
            .as_str()
            .unwrap()
            .contains(KEY));
    }
}
