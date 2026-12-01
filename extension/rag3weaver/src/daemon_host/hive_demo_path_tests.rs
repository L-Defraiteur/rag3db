//! **The demo's path, end to end** (1 December 2026): the one witness that says « the demo works ». A real host, a
//! fake model, every step by the page as a person does it: the home, a project and its repository; « Dis ce que tu
//! veux » then « Lancer »; the task's card in « En cours »; its thread's shortcut opens the thread, which reads as a
//! sentence of the agent, its tool calls folded into one group, then its conclusion rendered as markdown; the card in
//! « À relire »; « Depuis ta dernière visite » shows the task and its spending; « Générer un rapport » gives its four
//! sections. The teammate's turn is a real one, on a scripted model; the report is the host's graph on the role
//! `large`, served by a fake OpenAI-compatible server. The ledger is the witnesses' own (`Ledger::of_user` under test).
#![cfg(all(feature = "rag3db-native", feature = "openai-llm", target_os = "linux"))]

use std::sync::Arc;

use serde_json::json;

use super::chat::ChatModel;
use crate::daemon_host::atelier_fichiers::tests::{atelier_avec, attendre_l_index as wait_for_the_index, petit_depot as small_repository};
use crate::llm::{CallbackLlm, Llm, MockLlm};

#[path = "../../tests/common/fake_sse.rs"]
mod fake_sse;

/// What the agent writes as its conclusion: a heading, a list, a bold word — rendered, never shown as markdown.
const REPORT: &str = "### Le petit dépôt\n\n- **deux** fonctions, `un` et `deux`\n- aucun test\n\nRien n'a été modifié.";

/// The teammate of the demo: a sentence and a call, three more calls in a row (folded together in the thread), then
/// its report and `step_done`. Each call waits a little, so that the card is seen in « En cours ».
fn teammate_of_the_demo() -> ChatModel {
    Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        Ok(Arc::new(CallbackLlm::new("faux-modele", 16384, move |turns, opts, sink| {
            if !opts.tools.iter().any(|t| t.name == "step_done") {
                return MockLlm::new("").generate(turns, opts, sink);
            }
            let since = turns.iter().rposition(|t| t.role == "user").unwrap_or(0);
            let results = turns[since..].iter().filter(|t| t.role == "tool").count();
            std::thread::sleep(std::time::Duration::from_secs(2));
            let read = json!({ "path": "src/lib.rs" }).to_string();
            let done = json!({ "item": "", "succeeded": true, "done": "Relu le petit dépôt : deux fonctions, aucun test.", "remaining": "" }).to_string();
            let reply = match results {
                0 => MockLlm::new("Je regarde le petit dépôt.").with_tool_calls(vec![("list_files", "{}")]),
                1 => MockLlm::new("").with_tool_calls(vec![("read_file", read.as_str())]),
                2 => MockLlm::new("").with_tool_calls(vec![("list_files", "{}")]),
                3 => MockLlm::new("").with_tool_calls(vec![("read_file", read.as_str())]),
                4 => MockLlm::new(REPORT).with_tool_calls(vec![("step_done", done.as_str())]),
                _ => MockLlm::new("Fini."),
            };
            reply.with_context_len(16384).generate(turns, opts, sink)
        })))
    })
}

/// The report the role `large` writes, in the form the host asks (`templates/ide/report.mmd`).
fn writes_the_report() -> fake_sse::Reply {
    let report = json!({
        "title": "Depuis ta dernière visite : une tâche relue",
        "sections": [
            { "title": "Ce qui avance", "items": ["Le petit dépôt est relu."] },
            { "title": "Ce qui bloque", "items": ["Rien."] },
            { "title": "Les décisions à prendre", "items": ["Ajouter des tests ?"] },
            { "title": "Les chiffres", "items": ["Une tâche."] }
        ],
        "sources": [ { "text": "la demande", "line": 0 } ]
    });
    fake_sse::Reply::Sse {
        frames: vec![
            json!({ "choices": [{ "index": 0, "delta": { "role": "assistant", "content": report.to_string() }, "finish_reason": null }] }).to_string(),
            json!({ "choices": [{ "index": 0, "delta": {}, "finish_reason": "stop" }] }).to_string(),
            json!({ "choices": [], "usage": { "prompt_tokens": 100, "completion_tokens": 50, "total_tokens": 150 } }).to_string(),
        ],
    }
}

#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn the_demo_path_works_end_to_end_on_a_fake_model() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("the_demo_path_works_end_to_end_on_a_fake_model") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let workshop = atelier_avec(dir.path(), teammate_of_the_demo());
    // The role `large` of the report: a model of the catalog, served by a fake server, in the witness's configuration.
    let reporter = fake_sse::FakeServer::start_sequence(vec![writes_the_report()]);
    let models = workshop.host.racines_de_code().unwrap().config.join("templates/models");
    std::fs::create_dir_all(&models).unwrap();
    std::fs::write(models.join("roles.json"), json!({ "roles": { "large": ["rapporteur"] } }).to_string()).unwrap();
    std::fs::write(models.join("catalog.json"), json!({ "models": [{ "name": "rapporteur", "access": "compatible", "provider": "openai", "model": "faux-rapporteur", "address": reporter.url }] }).to_string()).unwrap();
    let repository = small_repository(&dir.path().join("B"));
    workshop.appeler("attach_worktree", json!({ "path": repository })).unwrap();
    wait_for_the_index(&workshop, &repository);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = workshop.host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".to_string())));
    let set_value = |n: &mut Navigateur, selector: &str, value: &str| {
        n.evaluer(&format!(
            "(() => {{ const i = document.querySelector({}); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(i, {}); i.dispatchEvent(new Event('input', {{ bubbles: true }})); return true; }})()",
            serde_json::to_string(selector).unwrap(),
            serde_json::to_string(value).unwrap()
        ));
    };
    let mut n = Navigateur::lancer(&binary);

    // 1. The home, a project and its repository.
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "!!document.querySelector('[data-new-project]') && !!document.querySelector('#board [data-column]')");
    n.cliquer("[data-new-project]");
    n.attendre("!!document.querySelector('[data-new-project-dialog] input')", "the new project's dialog");
    set_value(&mut n, "[data-new-project-dialog] input", "Démo");
    n.cliquer("[data-new-project-dialog] [data-create-project]");
    n.attendre("!!document.querySelector('[data-zone=\"left\"] [data-project=\"Démo\"]') && !document.querySelector('[data-new-project-dialog]')", "the project on the left");
    n.cliquer("[data-zone=\"left\"] [data-project=\"Démo\"] [data-add-repo]");
    n.attendre("!!document.querySelector('[data-add-repo-dialog] [data-plug]')", "the repositories the host knows");
    n.cliquer("[data-add-repo-dialog] [data-plug]");
    n.attendre("!!document.querySelector('[data-zone=\"left\"] [data-project=\"Démo\"] [data-repo]')", "the repository under the project");
    let plugged = n.evaluer("document.querySelector('[data-zone=\"left\"] [data-project=\"Démo\"] [data-repo]').dataset.repo");
    assert!(plugged.as_str().is_some_and(|r| repository.ends_with(r)), "the small repository under the project: {plugged}");
    n.cliquer("[data-zone=\"left\"] [data-project=\"Démo\"] > button");
    n.attendre("(document.querySelector('[data-board-scope]')?.innerText ?? '').includes('Démo')", "the board scoped on the project");

    // 2. « Dis ce que tu veux », then « Lancer ».
    set_value(&mut n, "[data-ask]", "Relis le petit dépôt");
    n.cliquer("[data-launch]");

    std::thread::sleep(std::time::Duration::from_secs(6));
    let probe = n.evaluer(r#"(async () => {
        const etat = await (await fetch('/ide/etat')).json();
        const tasks = (etat.backends ?? []).filter((b) => b.tache).map((b) => ({ id: b.id, tache: b.tache }));
        const scoped = [...document.querySelectorAll('#board [data-card-kind="task"]')].map((c) => [c.closest('[data-column]')?.dataset.column, c.querySelector('[data-card-title]')?.textContent]);
        const scope = document.querySelector('[data-board-scope]')?.innerText;
        const projects = (await (await fetch('/ide/projects')).json()).result.projects;
        return JSON.stringify({ tasks, scoped, scope, projects });
    })()"#);
    eprintln!("SONDE avant : {probe}");
    n.cliquer("[data-scope-all]");
    std::thread::sleep(std::time::Duration::from_secs(3));
    let global = n.evaluer("JSON.stringify([...document.querySelectorAll('#board [data-card-kind=\"task\"]')].map((c) => [c.closest('[data-column]')?.dataset.column, c.querySelector('[data-card-title]')?.textContent, c.outerHTML.slice(0, 300)]))");
    eprintln!("SONDE globale : {global}");
    // 3. The card in « En cours ».
    let card = "[...document.querySelectorAll('#board [data-card-kind=\"task\"]')].find((c) => (c.querySelector('[data-card-title]')?.textContent ?? '').includes('Relis le petit dépôt'))";
    n.attendre(&format!("!!({card})?.closest('[data-column=\"doing\"]')"), "the task's card in « En cours »");

    // 4. Its thread's shortcut opens the thread: a sentence of the agent, its calls folded, its conclusion rendered.
    n.attendre(&format!("!!({card})?.querySelector('[data-thread-link]')"), "the card's thread shortcut");
    n.evaluer(&format!("({card}).querySelector('[data-thread-link]').setAttribute('data-demo-link', ''); true"));
    n.cliquer("[data-demo-link]");
    n.attendre("location.pathname.includes('/taches/') && !!document.querySelector('[data-task-thread] [data-conclusion]')", "the task's thread and its conclusion");
    let thread_seen = n.evaluer(
        r#"(() => {
        const t = document.querySelector('[data-task-thread]');
        const c = t.querySelector('[data-conclusion]');
        const tools = t.querySelector('details[data-item="tools"]');
        const prose = c.querySelector('.hive-prose');
        return {
            sentence: [...t.querySelectorAll('[data-item="text"]')].some((e) => e.innerText.includes('Je regarde le petit dépôt')),
            folded: !!tools && !tools.open && Number(tools.dataset.count) >= 3,
            head: (c.querySelector('[data-conclusion-head]')?.innerText ?? '').trim(),
            rendered: !!prose && !!prose.querySelector('h3') && prose.querySelectorAll('li').length === 2 && !!prose.querySelector('strong') && !prose.innerText.includes('**') && !prose.innerText.includes('###'),
        };
    })()"#,
    );
    assert_eq!(
        thread_seen,
        json!({ "sentence": true, "folded": true, "head": "Relu le petit dépôt : deux fonctions, aucun test.", "rendered": true }),
        "the thread: a sentence of the agent, its calls folded into one group, its conclusion rendered as markdown"
    );

    // 5. The card in « À relire ».
    n.aller(&format!("{base}/ide/"), "!!document.querySelector('#board [data-column]')");
    n.attendre(&format!("!!({card})?.closest('[data-column=\"review\"]')"), "the task's card in « À relire »");

    // 6. « Depuis ta dernière visite »: the task, and what was spent.
    n.aller(&format!("{base}/ide/depuis?instant=0"), "!!document.querySelector('[data-journal] [data-line]')");
    let since_seen = n.evaluer(
        r#"(() => {
        const p = document.querySelector('[data-page="depuis"]');
        return {
            specimen: !!p.closest('[data-component="Specimen"]'),
            task: [...p.querySelectorAll('[data-journal] [data-line]')].some((l) => l.innerText.includes('Relis le petit dépôt')),
            linked: [...p.querySelectorAll('[data-journal] a[href]')].some((a) => a.getAttribute('href').includes('/taches/')),
            cost: (p.querySelector('[data-cost]')?.innerText ?? '').trim() !== '',
        };
    })()"#,
    );
    assert_eq!(since_seen, json!({ "specimen": false, "task": true, "linked": true, "cost": true }), "« Depuis ta dernière visite »: the task, linked to its thread, and its spending");

    // 7. « Générer un rapport »: its four sections.
    n.cliquer("[data-generate-report]");
    n.attendre("!!document.querySelector('[data-report][data-real], [data-report-error]')", "the host's report");
    let report_seen = n.evaluer(
        r#"(() => {
        const error = document.querySelector('[data-report-error]');
        if (error) return { error: error.innerText };
        const r = document.querySelector('[data-report][data-real]');
        return { sections: [...r.querySelectorAll('section')].map((s) => s.innerText.split('\n')[0].trim()), text: r.innerText.includes('Le petit dépôt est relu.') };
    })()"#,
    );
    assert_eq!(
        report_seen,
        json!({ "sections": ["Ce qui avance", "Ce qui bloque", "Les décisions à prendre", "Les chiffres"], "text": true }),
        "the report's four sections, in their order, with what the model wrote"
    );
    assert!(n.erreurs.is_empty(), "no error of the page along the path: {:?}", n.erreurs);
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
