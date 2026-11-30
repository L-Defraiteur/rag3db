//! The witness of D3b (30 November 2026, Lucie on a real task's thread: « trop de bruit […] pour moi, illisible »; then
//! « les événements dont la personne se moque sont cachés par défaut »): a finished task shows, in the `conversation`
//! verbosity of `templates/teammate/thread.json`, the request by the person's name and one conclusion bubble — the
//! step's summary at its head, its report rendered as markdown below —, nothing else; `?verbosite=tout` shows every
//! line at its place. The thread is the host's (`GET /ide/teammate/thread`), shown as it is.

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index as wait_for_the_index, petit_depot as small_repository};

#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn a_finished_task_reads_as_its_request_and_one_conclusion() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("a_finished_task_reads_as_its_request_and_one_conclusion") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let workshop = atelier(dir.path());
    let repository = small_repository(&dir.path().join("B"));
    workshop.appeler("attach_worktree", json!({ "path": repository })).unwrap();
    wait_for_the_index(&workshop, &repository);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = workshop.host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".to_string())));

    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    // The task opened without a teammate (the review's route), its mailbox written as a finished task's.
    n.evaluer(r#"(async () => {
        const etat = await (await fetch('/ide/etat')).json();
        const b = (etat.backends ?? []).find((x) => x.kind === 'code' && !x.tache);
        const r = await (await fetch('/ide/taches', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ backend: b.id, nom: 'lisible' }) })).json();
        window.__task = r.ok ? b.id : { error: r.error };
        return true;
    })()"#);
    n.attendre("!!window.__task", "the task opened");
    let id = n.evaluer("window.__task").as_str().expect("the task opened").to_string();
    let files = workshop.host.teammate_files(&id, "lisible").expect("the task's files");
    files.append("supervisor", "request", None, "Résume les trois tickets.").unwrap();
    files.append("host", "report", None, "tâche ouverte : l'agent travaille dans ton dossier").unwrap();
    files.append("teammate", "report", None, "### Les trois tickets\n\n- **le premier**, sur l'index\n- le deuxième, sur le bac\n\n---\n\nRien n'a été modifié.").unwrap();
    files.append("teammate", "step_done", None, "fait : Résumé les trois tickets en une phrase chacun. — reste : rien").unwrap();
    files.append("teammate", "report", None, "La synthèse est déjà écrite ci-dessus.").unwrap();
    files.append("host", "turn_changes", None, "aucun fichier modifié dans ce tour").unwrap();
    files.append("host", "ended", None, "fait sans plan").unwrap();

    n.aller(&format!("{base}/ide/code/{id}/taches/lisible"), "!!document.querySelector('[data-task-thread] [data-conclusion]')");
    let seen = n.evaluer(r#"(() => {
        const t = document.querySelector('[data-task-thread]');
        const c = t.querySelector('[data-conclusion]');
        return {
            verbosity: t.dataset.verbosity,
            kinds: [...t.querySelectorAll('[data-item]')].map((e) => e.dataset.item).join(','),
            who: t.querySelector('[data-item="message"] [data-who]')?.textContent,
            head: c.querySelector('[data-conclusion-head]').innerText.trim(),
            rendered: !!c.querySelector('h3') && c.querySelectorAll('li').length === 2 && !!c.querySelector('strong') && !c.innerText.includes('**'),
            details: t.querySelectorAll('[data-item="detail"]').length,
        };
    })()"#);
    assert_eq!(seen["verbosity"], json!("conversation"), "the table's default: {seen}");
    assert_eq!(seen["kinds"], json!("message,conclusion"), "the request and one conclusion, nothing the person does not care about: {seen}");
    assert_eq!(seen["who"], json!("toi"), "the person by the table's name: {seen}");
    assert_eq!(seen["head"], json!("Résumé les trois tickets en une phrase chacun."), "the step's summary at the head: {seen}");
    assert_eq!(seen["rendered"], json!(true), "the report rendered as markdown: {seen}");
    assert_eq!(seen["details"], json!(0), "no detail: {seen}");
    // `?verbosite=tout` shows every line at its place.
    n.aller(&format!("{base}/ide/code/{id}/taches/lisible?verbosite=tout"), "document.querySelector('[data-task-thread]')?.dataset.verbosity === 'verbose' && !!document.querySelector('[data-task-thread] [data-item=\"detail\"]')");
    let all = n.evaluer("[...document.querySelectorAll('[data-task-thread] [data-item]')].map((e) => e.dataset.item === 'detail' ? e.dataset.lineKind : e.dataset.item).join(',')");
    assert_eq!(all, json!("message,report,conclusion,step_done,report,turn_changes,ended"), "every line at its place");
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
