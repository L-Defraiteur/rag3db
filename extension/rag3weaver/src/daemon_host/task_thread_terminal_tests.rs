//! A real local monthly-cap refusal must remain visible as a terminal turn, never a successful task.
use super::*;
use crate::llm::{CallbackLlm, Llm, MockLlm};
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
use std::time::{Duration, Instant};

const DOM_SNAPSHOT: &str = r#"(() => {
      const section=document.querySelector('[data-task-thread]');
      const visible=(rect,node)=>{
        if(rect.width<=0||rect.height<=0||rect.top<0||rect.left<0||rect.bottom>innerHeight||rect.right>innerWidth)return false;
        for(let p=node;p;p=p.parentElement){const st=getComputedStyle(p);if(st.display==='none'||st.visibility==='hidden')return false;
          if(/auto|scroll|hidden|clip/.test(st.overflowX+' '+st.overflowY)){const c=p.getBoundingClientRect();if(rect.top<c.top||rect.bottom>c.bottom||rect.left<c.left||rect.right>c.right)return false;}}
        return true;
      };
      const reasonVisible=(e)=>{const w=document.createTreeWalker(e,NodeFilter.SHOW_TEXT);let t;
        while(t=w.nextNode()){const at=t.textContent.indexOf('spending cap reached');if(at<0)continue;const r=document.createRange();r.setStart(t,at);r.setEnd(t,at+'spending cap reached'.length);const rs=[...r.getClientRects()];if(rs.length&&rs.every(x=>visible(x,t.parentElement)))return true;}return false;};
      return {text:section?.innerText,running:section?.dataset.running,terminal:section?.dataset.terminal,
        ended:[...document.querySelectorAll('[data-task-thread] [data-line-kind=ended]')].map(e=>({text:e.innerText,visible:reasonVisible(e)}))};
    })()"#;

struct Cleanup {
    host: Arc<DaemonHost>,
    base: String,
    server: Option<std::thread::JoinHandle<()>>,
}
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = super::tests::demander("POST", &format!("{}/arret", self.base), Some("j"));
        if let Some(t) = self.server.take() {
            let _ = t.join();
        }
        self.host.shutdown();
    }
}
#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "témoin navigateur : étape séparée"
)]
fn a_real_monthly_cap_end_is_projected_and_visible_without_leaking_to_another_task() {
    use super::navigateur::{navigateur_ou_saut, Navigateur};
    let binary = navigateur_ou_saut(
        "a_real_monthly_cap_end_is_projected_and_visible_without_leaking_to_another_task",
    )
    .expect("browser required");
    let d = tempfile::tempdir().unwrap();
    let (_, manifest) = super::chat_qui_code::depot_inscrit(d.path(), false);
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    m["models"]["llm"] = json!({"access":"compatible","provider":"openai","name":"quota-private","model":"quota-private","address":"http://127.0.0.1:1","context_tokens":32768,"max_output_tokens":8192});
    for role in ["large", "small", "vision", "analysis"] {
        m["roles"][role] = json!(["quota-private"]);
    }
    m["teammate"]["workspace"] = json!("copy");
    std::fs::write(&manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let prices = d.path().join("prices.json");
    // Disposable fixture policy, never the demo campaign's ledger or thresholds.
    std::fs::write(&prices,json!({"currency":"USD","monthly_cap":0.000000000001,"free_private_hosts":false,"prices":{"quota-private":[{"from":"2020-01-01","input":0,"output":1}]}}).to_string()).unwrap();
    let ledger = Arc::new(crate::usage_ledger::Ledger::new(
        d.path().join("quota-ledger"),
        prices,
    ));
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let raw: Arc<dyn Llm> = Arc::new(CallbackLlm::new("quota-private", 32768, move |t, o, s| {
        count.fetch_add(1, Ordering::SeqCst);
        MockLlm::new("unexpected model callback").generate(t, o, s)
    }));
    let model: Arc<dyn Llm> = Arc::new(crate::usage_ledger::MeteredLlm::new(
        raw,
        ledger.clone(),
        "quota-private",
        "fixture",
        false,
    ));
    let chat = {
        let model = model.clone();
        Arc::new(move |_: &crate::backend::PreparedBackend| Ok(model.clone()))
            as super::chat::ChatModel
    };
    let named = {
        let model = model.clone();
        Arc::new(move |source: &crate::model_source::ModelSource| {
            if source.model != "quota-private" {
                return Err("no other source admitted by this local witness".into());
            }
            Ok(model.clone())
        }) as super::chat::ModeleNomme
    };
    let mut owned = super::chat_qui_code::hote(d.path(), chat)
        .with_modele_nomme(named)
        .with_runs_root(d.path().join("runs"));
    owned.ledger = Some(ledger.clone());
    let host = Arc::new(owned);
    host.se_connaitre();
    let h = host.hosted(&manifest).unwrap();
    host.with_backend(&h, |_| ()).unwrap();
    host.ouvrir_une_tache(&h.id, "quota").unwrap();
    host.ouvrir_une_tache(&h.id, "other").unwrap();
    let files = host.teammate_files(&h.id, "quota").unwrap();
    let other = host.teammate_files(&h.id, "other").unwrap();
    other
        .append("host", "notice", None, "OTHER TASK ISOLATION")
        .unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let http = tiny_http::Server::from_listener(listener, None).unwrap();
    let hs = host.clone();
    let server =
        std::thread::spawn(move || super::DaemonServer::new(http, 2).serve(hs, Some("j".into())));
    let cleanup = Cleanup {
        host: host.clone(),
        base: base.clone(),
        server: Some(server),
    };
    let mut n = Navigateur::lancer(&binary);
    n.aller(
        &format!("{base}/ide/entrer?jeton=j"),
        "location.pathname.startsWith('/ide/')",
    );
    n.aller(
        &format!("{base}/ide/code/{}/taches/quota", h.id),
        "!!document.querySelector('[data-task-thread]')",
    );
    files
        .append(
            "supervisor",
            "request",
            None,
            "Local quota witness: do not contact any provider.",
        )
        .unwrap();
    assert!(host.start_teammate(&h.id, "quota"));
    let until = Instant::now() + Duration::from_secs(20);
    let ended = loop {
        if let Some(e) = files
            .mailbox()
            .into_iter()
            .rev()
            .find(|l| l["kind"] == "ended")
        {
            if !host.teammate_running(&h.id, "quota") {
                break e;
            }
        }
        assert!(
            Instant::now() < until,
            "the real local quota rejection must end"
        );
        std::thread::sleep(Duration::from_millis(50));
    };
    assert!(
        ended["text"]
            .as_str()
            .unwrap_or_default()
            .contains("spending cap reached"),
        "real budget refusal required: {ended}"
    );
    assert_eq!(
        calls.load(Ordering::SeqCst),
        0,
        "no model callback or provider invocation"
    );
    let api = n.evaluer(&format!(
        "(async()=>await (await fetch('/ide/teammate?backend={}&task=quota')).json())()",
        h.id
    ));
    let conversation=n.evaluer(&format!("(async()=>await (await fetch('/ide/teammate/thread?backend={}&task=quota&verbosity=conversation')).json())()",h.id));
    let verbose=n.evaluer(&format!("(async()=>await (await fetch('/ide/teammate/thread?backend={}&task=quota&verbosity=verbose')).json())()",h.id));
    // Observe the natural live update without reload, polling only from the judge, not the product.
    let until = Instant::now() + Duration::from_secs(4);
    let dom = loop {
        let v = n.evaluer(DOM_SNAPSHOT);
        if v["ended"]
            .as_array()
            .is_some_and(|xs| xs.iter().any(|e| e["visible"] == true))
            || Instant::now() > until
        {
            break v;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    n.cliquer("[data-verbosity-choice=verbose]");
    n.attendre("document.querySelector('[data-task-thread]')?.dataset.verbosity === 'verbose' && document.querySelector('[data-task-thread] [data-line-kind=host_instruction]') !== null && document.querySelectorAll('[data-task-thread] [data-line-kind=ended]').length === 1", "one terminal receipt in verbose");
    let until = Instant::now() + Duration::from_secs(4);
    let verbose_dom = loop {
        let v = n.evaluer(DOM_SNAPSHOT);
        if v["ended"]
            .as_array()
            .is_some_and(|xs| xs.iter().any(|e| e["visible"] == true))
            || Instant::now() > until
        {
            break v;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    n.aller(
        &format!("{base}/ide/code/{}/taches/other", h.id),
        "document.querySelector('[data-task-thread]')?.innerText.includes('OTHER TASK ISOLATION')",
    );
    let other_dom=n.evaluer("({text:document.querySelector('[data-task-thread]')?.innerText,terminal:document.querySelector('[data-task-thread]')?.dataset.terminal})");
    let other_api=n.evaluer(&format!("(async()=>await (await fetch('/ide/teammate/thread?backend={}&task=other&verbosity=conversation')).json())()",h.id));
    let lines = ledger.lines(&crate::host_log::now_iso()[..7]).0;
    let proof = json!({"ended":ended,"metadata":api,"conversation":conversation,"verbose":verbose,"dom":dom,"verbose_dom":verbose_dom,"other_dom":other_dom,"other_api":other_api,"model_callbacks":calls.load(Ordering::SeqCst),"ledger_lines":lines});
    eprintln!("[quota-terminal] {proof}");
    if let Some(path) = std::env::var_os("RAG3WEAVER_TERMINAL_PROOF") {
        let path = std::path::PathBuf::from(path);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(
            path.join("quota-terminal.json"),
            serde_json::to_vec_pretty(&proof).unwrap(),
        )
        .unwrap();
    }
    drop(n);
    drop(cleanup);
    assert_eq!(proof["metadata"]["result"]["running"], false);
    assert!(lines.is_empty(), "refusal occurs before reservation");
    assert!(
        !proof["metadata"]["result"]["mailbox"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["kind"] == "step_done"),
        "no invented successful step"
    );
    for view in [&proof["conversation"], &proof["verbose"]] {
        assert_eq!(
            view["result"]["terminal"]["id"], ended["id"],
            "terminal receipt must be projected independently of verbosity: {proof}"
        );
        assert_eq!(view["result"]["terminal"]["text"], ended["text"]);
    }
    assert!(
        proof["dom"]["ended"]
            .as_array()
            .is_some_and(|xs| xs.iter().any(|x| x["visible"] == true
                && x["text"]
                    .as_str()
                    .unwrap_or_default()
                    .contains("spending cap reached"))),
        "terminal cause must be visible naturally: {proof}"
    );
    assert_eq!(
        proof["dom"]["terminal"], "true",
        "turn ended, without inventing task success"
    );
    assert_eq!(proof["verbose_dom"]["terminal"], "true");
    assert!(
        proof["verbose_dom"]["ended"]
            .as_array()
            .is_some_and(|xs| xs.len() == 1 && xs[0]["visible"] == true),
        "one visible reason after verbosity change: {proof}"
    );
    assert!(!proof["dom"]["text"]
        .as_str()
        .unwrap_or_default()
        .contains("l'équipier attend"));
    assert!(proof["other_api"]["result"]["terminal"].is_null());
    assert!(!proof["other_dom"]["text"]
        .as_str()
        .unwrap_or_default()
        .contains("spending cap reached"));
    assert_ne!(proof["other_dom"]["terminal"], "true");
}
