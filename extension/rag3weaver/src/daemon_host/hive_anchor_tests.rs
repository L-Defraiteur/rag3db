//! Real-browser witnesses of the shared anchor: delayed DOM, navigation and owned cleanup.
use serde_json::json;
use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index, petit_depot};
use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};

// Observe the real DOM without painting it. Only thread response delivery is gated;
// the first missing lookup comes from the shipped hook, never the witness's predicate.
const PROBE: &str = r#"(() => {
  const target = __TARGET__;
  const get = document.getElementById;
  const NativeObserver = window.MutationObserver;
  const later = window.setTimeout.bind(window), cancel = window.clearTimeout.bind(window);
  const timers = new Map(), roots = new Set();
  let release;
  const searched = new Promise(ok => release = ok);
  const p = window.__anchorProbe = { firstMiss: null, released: null, inserted: null, lit: null,
    lookups: [], timerEvents: [], rootObservers: () => roots.size, activeTimers: () => [...timers.keys()] };
  document.getElementById = function(id) {
    const el = get.call(this, id);
    if (String(id).startsWith('msg-')) p.lookups.push({ id, at: performance.now(), found: !!el });
    if (id === target && !el && p.firstMiss === null) { p.firstMiss = performance.now(); release(); }
    return el;
  };
  const fetchReal = window.fetch;
  window.fetch = async (...args) => {
    const response = await fetchReal(...args);
    const url = new URL(String(args[0]?.url ?? args[0]), location.href);
    if (url.pathname === '/ide/teammate/thread') {
      await searched;
      p.released ??= performance.now();
    }
    return response;
  };
  new NativeObserver(() => {
    const el = get.call(document, target);
    if (el) {
      p.inserted ??= performance.now();
      if (el.dataset.lit === 'true') p.lit ??= performance.now();
    }
  }).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ['data-lit'] });
  window.MutationObserver = class extends NativeObserver {
    observe(node, options) { if (node === document.documentElement) roots.add(this); return super.observe(node, options); }
    disconnect() { roots.delete(this); return super.disconnect(); }
  };
  window.setTimeout = (fn, ms, ...args) => {
    if (ms !== 2500 || typeof fn !== 'function') return later(fn, ms, ...args);
    let id;
    id = later(function(...passed) { if (timers.delete(id)) p.timerEvents.push({ id, kind: 'fire', at: performance.now() }); return fn.apply(window, passed); }, ms, ...args);
    timers.set(id, true);
    return id;
  };
  window.clearTimeout = id => { if (timers.delete(id)) p.timerEvents.push({ id, kind: 'clear', at: performance.now() }); cancel(id); };
})();"#;

fn install_probe(n: &mut Navigateur, target: &str) {
    n.commande("Page.addScriptToEvaluateOnNewDocument", json!({"source": PROBE.replace("__TARGET__", &serde_json::to_string(target).unwrap())}));
}

#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : --features navigateur")]
fn a_task_anchor_lights_a_message_mounted_after_its_first_search() {
    with_browser(|n, base| {
        n.evaluer(r#"(async () => {
          const state = await (await fetch('/ide/etat')).json();
          const backend = state.backends.find(b => b.kind === 'code');
          const response = await (await fetch('/ide/teammate/mailbox', { method: 'POST', headers: {'Content-Type':'application/json'},
            body: JSON.stringify({ backend: backend.id, task: 'anchor-arrival', kind: 'request', text: 'Anchor arrival witness' }) })).json();
          if (!response.ok) throw new Error(JSON.stringify(response));
          return window.__anchorTask = { backend: backend.id, line: response.result.line.id };
        })()"#);
        let task = n.evaluer("window.__anchorTask");
        let backend = task["backend"].as_str().unwrap();
        let line = task["line"].as_str().unwrap();
        install_probe(n, &format!("msg-{line}"));
        n.aller(&format!("{base}/ide/code/{backend}/taches/anchor-arrival#msg-{line}"), "Number.isFinite(window.__anchorProbe?.released)");
        n.attendre("Number.isFinite(window.__anchorProbe.inserted)", "the real message mounted after the hook's first missing lookup");
        eprintln!("[anchor-arrival] before highlight wait {}", n.evaluer("({ firstMiss: __anchorProbe.firstMiss, released: __anchorProbe.released, inserted: __anchorProbe.inserted, lit: __anchorProbe.lit })"));
        n.attendre("Number.isFinite(window.__anchorProbe.lit)", "the late anchored message lit");
        let order = n.evaluer("({ firstMiss: __anchorProbe.firstMiss, released: __anchorProbe.released, inserted: __anchorProbe.inserted, lit: __anchorProbe.lit })");
        eprintln!("[anchor-arrival] order {order}");
        let times: Vec<f64> = ["firstMiss", "released", "inserted", "lit"].iter().map(|k| order[k].as_f64().unwrap()).collect();
        assert!(times.windows(2).all(|p| p[0] <= p[1]), "search < release < mount <= light: {order}");
        assert!(n.evaluer("document.querySelector('[data-task-thread]').innerText").as_str().unwrap().contains("Anchor arrival witness"));
    });
}

#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : --features navigateur")]
fn an_existing_anchor_follows_hash_navigation_and_releases_the_old_target() {
    with_browser(|n, base| {
        install_probe(n, "msg-1");
        n.aller(&format!("{base}/ide/fil/#msg-1"), "document.querySelector('[data-msg=\"1\"]')?.dataset.lit === 'true'");
        n.evaluer("location.hash = 'msg-2'");
        n.attendre("document.querySelector('[data-msg=\"2\"]')?.dataset.lit === 'true'", "the next anchor lit");
        assert_eq!(n.evaluer("document.querySelector('[data-msg=\"1\"]').dataset.lit ?? null"), serde_json::Value::Null, "only the current anchor stays lit");
        assert_eq!(n.evaluer("__anchorProbe.activeTimers().length"), json!(1), "one current expiry, no timer for the old target");
        n.evaluer("location.hash = 'msg-not-yet-here'");
        n.attendre("__anchorProbe.lookups.some(x => x.id === 'msg-not-yet-here' && !x.found)", "a pending target searched");
        n.evaluer("location.hash = 'msg-1'");
        n.attendre("document.querySelector('[data-msg=\"1\"]')?.dataset.lit === 'true'", "navigation supersedes the pending target");
        let result = n.evaluer(r#"(async () => {
          const before = __anchorProbe.lookups.length;
          const stale = document.createElement('div'); stale.id = 'msg-not-yet-here'; document.body.append(stale);
          await new Promise(ok => requestAnimationFrame(() => requestAnimationFrame(ok)));
          return { lit: stale.dataset.lit ?? null, before, after: __anchorProbe.lookups.length, observers: __anchorProbe.rootObservers() };
        })()"#);
        assert_eq!(result["lit"], serde_json::Value::Null, "the former hash no longer owns an observer");
        assert_eq!(result["before"], result["after"], "settled anchors do not react to unrelated DOM mutations");
        assert_eq!(result["observers"], json!(0));
        n.evaluer("history.pushState(null, '', '/ide/fil/#msg-2'); dispatchEvent(new PopStateEvent('popstate'))");
        n.attendre("document.querySelector('[data-msg=\"2\"]')?.dataset.lit === 'true'", "internal fragment navigation without a hashchange event");
        assert_eq!(n.evaluer("document.querySelector('[data-msg=\"1\"]').dataset.lit ?? null"), serde_json::Value::Null);
    });
}

#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : --features navigateur")]
fn an_unmounted_thread_releases_anchor_timers_observers_and_navigation() {
    with_browser(|n, base| {
        install_probe(n, "msg-1");
        n.aller(&format!("{base}/ide/fil/#msg-1"), "document.querySelector('[data-msg=\"1\"]')?.dataset.lit === 'true'");
        n.evaluer("history.pushState(null, '', '/ide/composants'); dispatchEvent(new PopStateEvent('popstate'))");
        n.attendre("!!document.querySelector('[data-reference=\"Board\"]')", "the thread unmounted by internal navigation");
        assert_eq!(n.evaluer("__anchorProbe.activeTimers().length"), json!(0), "no expiry left after unmount");
        assert_eq!(n.evaluer("__anchorProbe.rootObservers()"), json!(0));
        n.aller(&format!("{base}/ide/fil/#msg-pending"), "__anchorProbe.lookups.some(x => x.id === 'msg-pending' && !x.found)");
        n.evaluer("history.pushState(null, '', '/ide/composants'); dispatchEvent(new PopStateEvent('popstate'))");
        n.attendre("!!document.querySelector('[data-reference=\"Board\"]')", "the pending thread unmounted");
        let result = n.evaluer(r#"(async () => {
          const before = __anchorProbe.lookups.length;
          const stale = document.createElement('div'); stale.id = 'msg-pending'; document.body.append(stale);
          history.replaceState(null, '', '/ide/composants#msg-pending'); dispatchEvent(new HashChangeEvent('hashchange'));
          await new Promise(ok => requestAnimationFrame(() => requestAnimationFrame(ok)));
          return { before, after: __anchorProbe.lookups.length, lit: stale.dataset.lit ?? null, observers: __anchorProbe.rootObservers(), timers: __anchorProbe.activeTimers().length };
        })()"#);
        assert_eq!(result["before"], result["after"], "no lookup from the unmounted hook");
        assert_eq!(result["lit"], serde_json::Value::Null);
        assert_eq!(result["observers"], json!(0));
        assert_eq!(result["timers"], json!(0));
    });
}

fn with_browser(check: impl FnOnce(&mut Navigateur, &str)) {
    let Some(binary) = navigateur_ou_saut("the shared anchor's lifecycle") else { return; };
    let dir = tempfile::tempdir().unwrap();
    let workshop = atelier(dir.path());
    let repository = petit_depot(&dir.path().join("repository"));
    workshop.appeler("attach_worktree", json!({ "path": repository })).unwrap();
    attendre_l_index(&workshop, &repository);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = workshop.host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".into())));
    let mut n = Navigateur::lancer(&binary);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        n.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
        check(&mut n, &base);
    }));
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    let joined = thread.join();
    if let Err(panic) = result { std::panic::resume_unwind(panic); }
    assert_eq!(status, 200);
    assert!(joined.is_ok());
}
