//! **The journal of what happened since an instant** (D5 of the demos' IDE, 30 November 2026, `GET /ide/journal`):
//! dated and typed lines, composed from the tasks' mailboxes, their ends, the host's notices and the spending ledger;
//! and the last visit kept per person (`POST /ide/journal/visite`). A kind the host has no source for yet (tickets,
//! pushed lots, the long memory) is said in `not_covered`, with why, never made up.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::{json, Value};

use super::DaemonHost;

const DAY_MS: u64 = 24 * 3_600_000;

/// The kinds the journal says, and those it has no source for yet.
const COVERED: [&str; 5] = ["tâche", "pas", "accord", "notice", "dépense"];

/// The host's own lines that are notices.
const NOTICE_KINDS: [&str; 7] = ["report", "notice", "merged", "turn_changes", "command_granted", "edit_granted", "role"];

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// A text's first line, cut.
fn short(text: &str) -> String {
    text.lines().next().unwrap_or_default().chars().take(200).collect()
}

/// The months (`YYYY-MM`) from `since` to `until`, both in ms.
fn months(since: u64, until: u64) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = since;
    loop {
        let m = crate::usage_ledger::utc_day((at / 1000) as i64)[..7].to_string();
        if !out.contains(&m) {
            out.push(m);
        }
        if at >= until {
            break;
        }
        at = (at + 20 * DAY_MS).min(until);
    }
    out
}

/// **What a session spent since `since` (ms)**: its calls, counted on the ledger's lines (a call with no price is a
/// call all the same), and their cost when prices are in force.
pub(crate) fn session_spending(ledger: &crate::usage_ledger::Ledger, session: &str, since: u64) -> Value {
    let until = now_ms();
    let mut calls = 0usize;
    for month in months(since, until) {
        calls += ledger
            .lines(&month)
            .0
            .iter()
            .filter(|l| l.kind == "settle" && l.caller.session == session)
            .filter(|l| crate::usage_ledger::iso_secs(&l.t).is_some_and(|s| s as u64 * 1000 + 999 >= since))
            .count();
    }
    let prices = crate::usage_ledger::Prices::in_force(&ledger.prices_path).ok();
    let amount = prices.as_ref().map(|p| spent_since(ledger, p, Some(session), since, false));
    json!({ "calls": calls, "amount": amount, "currency": prices.map(|p| p.currency).unwrap_or_else(|| "USD".into()) })
}

/// **What was spent since `since` (ms)**, at `prices`: by one session, or by the whole instance. `priced_when_free`:
/// a call to a private address, free for the user (`free_private_hosts`), counted all the same at its tariff when the
/// table gives it one — what the instance spends, not what the user pays.
pub(crate) fn spent_since(ledger: &crate::usage_ledger::Ledger, prices: &crate::usage_ledger::Prices, session: Option<&str>, since: u64, priced_when_free: bool) -> f64 {
    spent_where(ledger, prices, since, priced_when_free, |l| session.is_none_or(|s| l.caller.session == s))
}

/// **What the calls `keep` admits spent since `since` (ms)**, at `prices` (5 Dec 2026): the one sum of the trial's cap,
/// a task's spending and a delegated turn's `max_usd` — by its session, its run, or the whole instance.
pub(crate) fn spent_where(ledger: &crate::usage_ledger::Ledger, prices: &crate::usage_ledger::Prices, since: u64, priced_when_free: bool, keep: impl Fn(&crate::usage_ledger::Line) -> bool) -> f64 {
    months(since, now_ms())
        .iter()
        .flat_map(|m| ledger.calls(prices, m).0)
        .filter(|c| !c.stale && !c.open && keep(&c.line))
        .filter(|c| crate::usage_ledger::iso_secs(&c.line.t).is_some_and(|s| s as u64 * 1000 + 999 >= since))
        .map(|c| match (&c.tokens, prices.tariff(&c.line.slug, &c.line.day)) {
            (Some(k), Some(t)) if c.line.free && priced_when_free => k.cost(t, c.line.batch),
            _ => c.cost.unwrap_or(0.0),
        })
        .sum()
}

impl DaemonHost {
    /// **The host's own usage ledger** (1 Dec 2026, a witness's host).
    pub fn with_ledger(mut self, ledger: crate::usage_ledger::Ledger) -> Self {
        self.ledger = Some(std::sync::Arc::new(ledger));
        self
    }

    /// **The host's ledger**: its own when it has one, else the user's.
    pub fn ledger(&self) -> std::sync::Arc<crate::usage_ledger::Ledger> {
        self.ledger.clone().unwrap_or_else(crate::usage_ledger::user_ledger)
    }

    /// The guard that makes the host's own ledger the one of this thread's calls, while it works.
    pub(crate) fn ledger_in_use(&self) -> Option<crate::usage_ledger::LedgerInUse> {
        self.ledger.clone().map(crate::usage_ledger::use_ledger)
    }

    /// What a task spent since its mailbox began, for its end.
    pub(crate) fn task_spent(&self, parent: &str, task: &str, files: &super::teammate::TeammateFiles) -> Value {
        let since = files.mailbox().first().and_then(|l| l["at"].as_u64()).unwrap_or(0);
        session_spending(&self.ledger(), &format!("teammate:{parent}/{task}"), since)
    }

    fn visits_file(&self) -> Option<PathBuf> {
        self.racines_de_code().ok().map(|r| r.data.join("ide").join("visits.json"))
    }

    fn visits(&self) -> BTreeMap<String, u64> {
        self.visits_file().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    /// **The report since an instant** (D6): the declared graph `ide/report.mmd` played on the journal.
    pub fn report(&self, since: Option<u64>, person: &str, ledger: &crate::usage_ledger::Ledger) -> Result<Value, String> {
        use crate::dataflow::graph_tool::{execute_definition, GraphTool, NodeTypePolicy};
        const SHIPPED: &str = include_str!("../../templates/ide/report.mmd");
        const SECTIONS: [&str; 4] = ["Ce qui avance", "Ce qui bloque", "Les décisions à prendre", "Les chiffres"];
        let journal = self.journal(since, person, ledger);
        // The graph: the user's copy, or the shipped one.
        let text = self
            .racines_de_code()
            .ok()
            .and_then(|r| std::fs::read_to_string(r.config.join("templates/ide/report.mmd")).ok())
            .unwrap_or_else(|| SHIPPED.to_string());
        let graph = GraphTool::from_mermaid(&text).and_then(|g| g.bind(super::step_graphs::node_registry())).map_err(|e| format!("ide/report.mmd : {e}"))?;
        let author = graph.params().iter().find(|p| p.name == "author").and_then(|p| p.default.as_ref()).and_then(Value::as_str).unwrap_or("@rapporteur").to_string();
        // The model: the role `large`, as the user's configuration resolves it.
        let resolved = self.resolve_model(&crate::model_source::Modeles::default(), &BTreeMap::new(), &["large".to_string()]);
        // **A fresh install has a report** (ED, 1 Dec 2026: the shipped role `large` is empty): without it, the model of
        // an open repository — its role `large`, else its chat's own model — said.
        let (llm, model, model_said) = match resolved.source {
            Some(source) => ((self.modele_nomme)(&source)?, crate::model_source::Modeles::nom(&source).to_string(), resolved.said),
            None => {
                let mut ids: Vec<String> = self.backends.lock().unwrap_or_else(|p| p.into_inner()).values().map(|h| h.id.clone()).collect();
                ids.sort();
                let found = ids.iter().find_map(|id| {
                    self.with_backend_id(id, |b| {
                        let p = b.prepared();
                        let llm = match self.large_model(&p) {
                            Some(s) => (self.modele_nomme)(&s),
                            None => (self.chat_model)(&p),
                        };
                        llm.ok().map(|l| (l, id.clone()))
                    })
                    .ok()
                    .flatten()
                });
                let (llm, id) = found.ok_or_else(|| {
                    format!("le rapport n'a pas de modèle : le rôle large ne se résout pas{}, et aucun dépôt ouvert n'en donne un", resolved.said.map(|s| format!(" ({s})")).unwrap_or_default())
                })?;
                let name = llm.name().to_string();
                (llm, name, Some(format!("le rôle large n'est pas déclaré (templates/models/roles.json) : le rapport prend le modèle du dépôt ouvert {id}")))
            }
        };
        // The journal as the model reads it: its lines numbered, without their links.
        let lines: Vec<Value> = journal["lines"].as_array().cloned().unwrap_or_default();
        let numbered: Vec<Value> = lines.iter().enumerate().map(|(i, l)| json!({ "i": i, "at": l["at"], "kind": l["kind"], "project": l["project"], "text": l["text"] })).collect();
        let given = json!({ "since": journal["since"], "cost": journal["cost"], "lines": numbered, "asks": journal["asks"].as_array().map(|a| a.len()).unwrap_or(0) });
        let def = graph.instantiate(&json!({ "journal": given })).map_err(|e| e.to_string())?;
        let mut services = crate::dataflow::ServiceRegistry::new();
        services.register::<std::sync::Arc<dyn crate::llm::Llm>>(crate::dataflow::llm_nodes::LLM_SERVICE, llm);
        let out = execute_definition(&def, super::step_graphs::node_registry(), std::sync::Arc::new(services), &NodeTypePolicy::All, graph.result()).map_err(|e| e.to_string())?;
        let written: Value = serde_json::from_str(&out).map_err(|e| format!("le rapport ne se lit pas : {e} — {out}"))?;
        // **The four sections in their fixed order**, whatever the model's; one it left out is empty.
        let sections: Vec<Value> = SECTIONS
            .iter()
            .map(|t| {
                let items = written["sections"].as_array().into_iter().flatten().find(|s| s["title"] == *t).map(|s| s["items"].clone()).unwrap_or_else(|| json!([]));
                json!({ "title": t, "items": items })
            })
            .collect();
        // **A source is a line of the journal**: any other is set aside, counted.
        let mut sources = Vec::new();
        let mut discarded = 0;
        for s in written["sources"].as_array().into_iter().flatten() {
            match s["line"].as_u64().and_then(|i| lines.get(i as usize)) {
                Some(l) => sources.push(json!({ "text": s["text"], "at": l["at"], "kind": l["kind"], "project": l["project"], "link": l["link"] })),
                None => discarded += 1,
            }
        }
        Ok(json!({
            "author": author,
            "model": model,
            "model_said": model_said,
            "written": now_ms(),
            "since": journal["since"],
            "title": written["title"],
            "sections": sections,
            "sources": sources,
            "discarded_sources": discarded,
        }))
    }

    /// Keeps `person`'s visit at `at` (ms), now by default.
    pub fn record_visit(&self, person: &str, at: Option<u64>) -> Result<Value, String> {
        let person = person.trim();
        if person.is_empty() {
            return Err("journal/visite : il faut person".into());
        }
        let file = self.visits_file().ok_or("journal/visite : pas de dossier de données")?;
        let at = at.unwrap_or_else(now_ms);
        let mut visits = self.visits();
        visits.insert(person.to_string(), at);
        std::fs::create_dir_all(file.parent().unwrap_or(&file)).map_err(|e| e.to_string())?;
        let tmp = file.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(&visits).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &file).map_err(|e| e.to_string())?;
        Ok(json!({ "person": person, "at": at }))
    }

    /// The journal since `since` (ms), or since `person`'s last visit, or the last 24 hours.
    /// The journal at the thread's default verbosity.
    pub fn journal(&self, since: Option<u64>, person: &str, ledger: &crate::usage_ledger::Ledger) -> Value {
        self.journal_as(since, person, ledger, None)
    }

    /// **The journal at a verbosity of the thread's table** (1 Dec 2026, Lucie: the host's lines were « le bruit »):
    /// `teammate/thread.json` (the person's copy in its place) gives the verbosity's default and values, and under
    /// `journal` the sorts of lines kept in `conversation`; `verbose` keeps every line. One table, one parameter, the
    /// thread's and the journal's.
    pub fn journal_as(&self, since: Option<u64>, person: &str, ledger: &crate::usage_ledger::Ledger, verbosity: Option<&str>) -> Value {
        // The host's own configuration (a witness's is its own), read key by key as the thread reads it.
        let table = super::thread_progress::table_in(self.racines_de_code().ok().map(|r| r.config).as_deref());
        let values: Vec<&str> = table["verbosity"]["values"].as_array().map(|a| a.iter().filter_map(|v| v.as_str()).collect()).unwrap_or_default();
        let default = table["verbosity"]["default"].as_str().unwrap_or("conversation");
        let verbosity = verbosity.filter(|v| values.contains(v)).unwrap_or(default).to_string();
        let kept: Vec<String> = table["journal"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
        let until = now_ms();
        let last = self.visits().get(person).copied();
        let since = since.or(last).unwrap_or(until.saturating_sub(DAY_MS));
        let mut lines: Vec<Value> = Vec::new();
        let mut asks: Vec<Value> = Vec::new();
        let mut agent_project: BTreeMap<String, String> = BTreeMap::new();
        // The session a task signs its calls with, and its project and link (30 Nov 2026).
        let mut session_task: BTreeMap<String, (String, Value)> = BTreeMap::new();
        for (t, files) in self.every_teammate() {
            let project = t.depot.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            agent_project.insert(super::taches::agent_key_for(&t.manifest, &t.nom), project.clone());
            session_task.insert(format!("teammate:{}/{}", t.parent, t.nom), (project.clone(), json!({ "backend": t.parent, "task": t.nom, "line": null })));
            let mailbox = files.mailbox();
            for l in &mailbox {
                let Some(at) = l["at"].as_u64().filter(|a| *a >= since) else { continue };
                let text = short(l["text"].as_str().unwrap_or_default());
                let from = l["from"].as_str().unwrap_or_default();
                let kind = l["kind"].as_str().unwrap_or_default();
                // Its sort, by which the thread's table keeps it in `conversation`: a host's notice by its kind.
                let (genre, sort, said) = match kind {
                    "request" | "instruction" if l["by"]["kind"] == "human" => ("tâche", "demande", format!("demande : {text}")),
                    "ended" => ("tâche", "fin", format!("fin : {text}")),
                    "report" if from == "teammate" => ("tâche", "compte_rendu", text),
                    "step_done" if from == "teammate" => ("pas", "conclusion", text),
                    "approval" if from == "teammate" => ("accord", "accord", text),
                    "question" if from == "teammate" => ("accord", "question", format!("question : {text}")),
                    // A graph's question to the person (Qc, 5 December 2026): its line already says « question du graphe ».
                    "question" if from == "graph" => ("accord", "question", text),
                    "answer" if l["reply_to"].as_str().is_some_and(|r| mailbox.iter().any(|a| a["id"] == r && matches!(a["kind"].as_str(), Some("approval" | "question")))) => {
                        ("accord", "accord", short(l["granted"].as_str().unwrap_or(&text)))
                    }
                    k if from == "host" && NOTICE_KINDS.contains(&k) => ("notice", k, text),
                    _ => continue,
                };
                let line = json!({
                    "at": at, "kind": genre, "sort": sort, "project": project, "text": said,
                    "link": { "backend": t.parent, "task": t.nom, "line": l["id"] },
                });
                let open = matches!(kind, "approval" | "question") && (from == "teammate" || (from == "graph" && kind == "question")) && !mailbox.iter().any(|a| a["kind"] == "answer" && a["reply_to"] == l["id"]);
                if open {
                    asks.push(line.clone());
                }
                lines.push(line);
            }
        }
        // **The spending** of the ledger since the instant: one line per day and agent, never one per call.
        let mut amount = 0.0;
        let mut by_project: BTreeMap<String, f64> = BTreeMap::new();
        let mut spent: BTreeMap<(String, String), (u64, f64, usize, Value)> = BTreeMap::new();
        let prices = crate::usage_ledger::Prices::in_force(&ledger.prices_path).ok();
        let currency = prices.as_ref().map(|p| p.currency.clone()).unwrap_or_else(|| "USD".into());
        if let Some(prices) = &prices {
            for month in months(since, until) {
                for c in ledger.calls(prices, &month).0.into_iter().filter(|c| !c.stale && !c.open) {
                    // A ledger line is dated to the second, the instant to the millisecond: a spending in the very second
                    // of the instant is since it (its second ends after the instant).
                    let Some(at) = crate::usage_ledger::iso_secs(&c.line.t).map(|s| s as u64 * 1000).filter(|a| a + 999 >= since) else { continue };
                    let at = at.max(since);
                    let cost = c.cost.unwrap_or(0.0);
                    // Signed by a task: its project and its link; else by its agent; else outside the tasks.
                    let (project, link, key) = match session_task.get(&c.line.caller.session) {
                        Some((p, l)) => (p.clone(), l.clone(), c.line.caller.session.clone()),
                        None => {
                            let p = agent_project.get(&c.line.caller.agent).cloned().unwrap_or_else(|| "hors des tâches".to_string());
                            (p.clone(), Value::Null, p)
                        }
                    };
                    amount += cost;
                    *by_project.entry(project.clone()).or_default() += cost;
                    let e = spent.entry((c.line.day.clone(), key)).or_insert((0, 0.0, 0, json!({ "project": project, "link": link })));
                    e.0 = e.0.max(at);
                    e.1 += cost;
                    e.2 += 1;
                }
            }
        }
        for (_, (at, cost, n, of)) in spent {
            lines.push(json!({ "at": at, "kind": "dépense", "sort": "dépense", "project": of["project"], "text": format!("{cost:.2} {currency} de modèle ({n} appel(s))"), "link": of["link"] }));
        }
        lines.sort_by_key(|l| l["at"].as_u64().unwrap_or(0));
        if verbosity != "verbose" {
            lines.retain(|l| l["sort"].as_str().is_some_and(|s| kept.iter().any(|k| k == s)));
        }
        json!({
            "verbosity": verbosity,
            "since": since,
            "until": until,
            "last_visit": { "person": person, "at": last },
            "cost": { "amount": amount, "currency": currency, "by_project": by_project },
            "lines": lines,
            "asks": asks,
            "covered": COVERED,
            "not_covered": {
                "ticket": "les tickets se lisent sur le tableau (/ide/board), mais leurs changements d'état ne sont pas encore datés",
                "lot": "les lots posés par le pousseur ne sont pas encore une source de l'hôte",
                "mémoire": "les rangements de l'archiviste ne sont pas encore une source de l'hôte",
            },
        })
    }
}
