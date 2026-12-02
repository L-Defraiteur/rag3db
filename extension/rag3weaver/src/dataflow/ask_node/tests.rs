//! The witnesses of `AskNode`: a question answered, a question unanswered past its delay — its default, said —, and a
//! graph that runs for no one, refused.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::{QuestionBox, SharedQuestionBox, QUESTION_SERVICE};
use crate::dataflow::background::{Registry, BACKGROUND_SERVICE};
use crate::dataflow::graph_tool::{execute_definition, GraphTool, NodeTypePolicy};
use crate::dataflow::{NodeRegistry, ServiceRegistry};

/// The questions put, as `(handle, question, choices)`.
#[derive(Default)]
struct Asked(Mutex<Vec<(String, String, Vec<String>)>>);

impl QuestionBox for Asked {
    fn ask(&self, handle: &str, question: &str, choices: &[String], _default: Option<&Value>) -> Result<(), String> {
        self.0.lock().unwrap().push((handle.to_string(), question.to_string(), choices.to_vec()));
        Ok(())
    }
}

fn run(graph: &str, result: &str, runs: Arc<Registry>, asked: Option<Arc<Asked>>) -> Result<Value, String> {
    let mut r = NodeRegistry::new();
    crate::dataflow::node_factories::register_builtins(&mut r);
    let mmd = format!("%% tool: t\n%% description: a witness\n%% result: {result}\ngraph LR\n{graph}");
    let tool = GraphTool::from_mermaid(&mmd).and_then(|t| t.bind(&r)).map_err(|e| e.to_string())?;
    let def = tool.instantiate(&json!({})).map_err(|e| e.to_string())?;
    let mut s = ServiceRegistry::new();
    s.register(BACKGROUND_SERVICE, runs);
    if let Some(a) = asked {
        let shared: SharedQuestionBox = a;
        s.register(QUESTION_SERVICE, shared);
    }
    let out = execute_definition(&def, &r, Arc::new(s), &NodeTypePolicy::All, tool.result()).map_err(|e| e.to_string())?;
    Ok(serde_json::from_str(&out).unwrap_or(Value::String(out)))
}

const ASK: &str = "    q[\"AskNode(question='Prix est-il un nombre ?', choices=[\"oui\", \"non\"], default='oui', timeout_s=$T)\"]\n    l[\"ListenNode(mode='all', timeout_s=30)\"]\n    q -->|run:channels| l\n";

/// **A question answered**: put to whoever the graph runs for with its choices, its answer comes out of the
/// listening node on the question's port.
#[test]
fn a_question_is_put_and_its_answer_comes_out_of_the_listening_node() {
    let (runs, asked) = (Arc::new(Registry::new()), Arc::new(Asked::default()));
    let answering = {
        let (runs, asked) = (runs.clone(), asked.clone());
        std::thread::spawn(move || {
            let t0 = Instant::now();
            loop {
                if let Some((handle, _, _)) = asked.0.lock().unwrap().first().cloned() {
                    return runs.answer(&handle, json!("non, c'est un texte"));
                }
                if t0.elapsed() > Duration::from_secs(20) {
                    return Err("no question was put".into());
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        })
    };
    let out = run(&ASK.replace("$T", "20"), "l.q", runs, Some(asked.clone())).expect("the graph runs");
    answering.join().unwrap().expect("the answer is taken");
    assert_eq!(out, json!("non, c'est un texte"));
    let put = asked.0.lock().unwrap().clone();
    assert_eq!((put[0].1.as_str(), put[0].2.clone()), ("Prix est-il un nombre ?", vec!["oui".to_string(), "non".to_string()]));
}

/// **Unanswered past its delay, the default is the answer, and it is said**: the port carries the default, `errors`
/// says it came by default — an agent never blocks on a human.
#[test]
fn an_unanswered_question_gives_its_default_past_the_delay_and_says_so() {
    let t0 = Instant::now();
    let out = run(&ASK.replace("$T", "1"), "l.q", Arc::new(Registry::new()), Some(Arc::new(Asked::default()))).expect("the graph runs");
    assert_eq!(out, json!("oui"), "the default");
    let errors = run(&ASK.replace("$T", "1"), "l.errors", Arc::new(Registry::new()), Some(Arc::new(Asked::default()))).expect("the graph runs");
    assert_eq!((errors[0]["channel"].clone(), errors[0]["kind"].clone()), (json!("q"), json!("default")), "{errors}");
    assert!(t0.elapsed() < Duration::from_secs(20), "not the listening node's own delay: {:?}", t0.elapsed());
}

/// An expired question without a default is lost, not an execution failure or a fabricated answer.
#[test]
fn an_expired_question_without_a_default_is_kept_and_reported_as_lost() {
    let (runs, asked) = (Arc::new(Registry::new()), Arc::new(Asked::default()));
    let graph = "    q[\"AskNode(question='Le prix est-il HT ou TTC ?', choices=[\"HT\", \"TTC\"], within='1s')\"]\n    l[\"ListenNode(mode='all', timeout_s=30)\"]\n    q -->|run:channels| l\n";
    let t0 = Instant::now();
    let errors = run(graph, "l.errors", runs.clone(), Some(asked.clone())).expect("the graph reports its lost question");
    let given = asked.0.lock().unwrap()[0].0.clone();
    let end = runs.end_of(&given).expect("the expired question has a kept end");
    assert_eq!(end["statut"], "perdu", "{end}");
    assert!(end["erreur"].as_str().is_some_and(|s| s.contains("no answer") && s.contains("delay")), "{end}");
    assert!(end.get("résultat").is_none() && end.get("défaut").is_none(), "no fabricated answer: {end}");
    assert_eq!(errors.as_array().unwrap().len(), 1, "{errors}");
    assert_eq!((errors[0]["channel"].clone(), errors[0]["kind"].clone()), (json!("q"), json!("lost")), "{errors}");
    assert_eq!(errors[0]["message"], end["erreur"], "the reason reaches the graph");
    assert!(!runs.contains(&given), "the question is no longer living");
    assert!(runs.answer(&given, json!("HT")).is_err(), "an answer past the deadline is refused");
    assert!(t0.elapsed() < Duration::from_secs(20), "not the listening node's own delay: {:?}", t0.elapsed());
}

/// **A graph that runs for no one still waits its delay and takes its default**; only a question with neither someone
/// to ask nor a default is refused, by why.
#[test]
fn a_question_with_no_one_to_ask_takes_its_default_and_without_one_is_refused() {
    let out = run(&ASK.replace("$T", "1"), "l.q", Arc::new(Registry::new()), None).expect("no one to ask, a default");
    assert_eq!(out, json!("oui"));
    let bare = "    q[\"AskNode(question='Prix est-il un nombre ?', timeout_s=1)\"]\n    l[\"ListenNode(mode='all', timeout_s=30)\"]\n    q -->|run:channels| l\n";
    let e = run(bare, "l.q", Arc::new(Registry::new()), None).expect_err("no one to ask, no default");
    assert!(e.contains("AskNode") && e.contains("no one to ask") && e.contains("default"), "{e}");
}

/// **Open questions are bounded per execution**: past the bound, no question is opened — the caller takes its default.
#[test]
fn open_questions_are_bounded_per_execution() {
    let runs = Registry::new();
    for n in 0..2 {
        runs.open_question_within("q", Some("run-1".into()), "?", 2).unwrap_or_else(|e| panic!("question {n}: {e}"));
    }
    let e = runs.open_question_within("q", Some("run-1".into()), "?", 2).expect_err("a third one");
    assert!(e.contains("2") && e.contains("open"), "{e}");
    runs.open_question_within("q", Some("run-2".into()), "?", 2).expect("another execution has its own");
}

/// **A question's timer closes its own question, never another opened since under the same handle** (2 December 2026,
/// the pusher's red on `questions-within`): a handle is free again once its end is gone, and the timer of an answered
/// question, still asleep, closed past its delay the next question opened as `#q` — another call's, which then ended
/// without its answer (« output l.q absent »).
#[test]
fn a_questions_timer_closes_its_own_question_never_a_later_one_under_the_same_handle() {
    use crate::dataflow::background::{Entry, Kind};
    let (runs, asked) = (Arc::new(Registry::new()), Arc::new(Asked::default()));
    let answering = {
        let (runs, asked) = (runs.clone(), asked.clone());
        std::thread::spawn(move || {
            let t0 = Instant::now();
            loop {
                if let Some((handle, _, _)) = asked.0.lock().unwrap().first().cloned() {
                    runs.answer(&handle, json!("non")).expect("answered");
                    // Another question, opened at once under the same handle (as when its end has left the registry).
                    let later = Entry::new(Kind::Question, "question:q".into(), Some("another-run".into()), None, "AskNode".into(), "?".into(), Box::new(|| true), Box::new(|| {}), None);
                    runs.insert(&handle, later);
                    return handle;
                }
                assert!(t0.elapsed() < Duration::from_secs(20), "no question was put");
                std::thread::sleep(Duration::from_millis(5));
            }
        })
    };
    let graph = { let runs = runs.clone(); let asked = asked.clone(); std::thread::spawn(move || run(&ASK.replace("$T", "1"), "l.q", runs, Some(asked))) };
    let handle = answering.join().unwrap();
    std::thread::sleep(Duration::from_millis(1600));
    let alive = runs.contains(&handle);
    let _ = runs.answer(&handle, json!("fin"));
    let _ = graph.join();
    assert!(alive, "the later question under {handle} is still open past the first one's delay");
}

/// **An answer goes to its own question, never to one opened since under the same handle** (2 December 2026, ticket
/// « une réponse tardive peut tomber sur une question neuve »): the handle given to whoever answers names its question,
/// and a late answer to it — once a later question took the handle — is refused, saying so; the later one stays open.
#[test]
fn a_late_answer_is_refused_once_a_later_question_took_its_handle() {
    use crate::dataflow::background::{Entry, Kind};
    let (runs, asked) = (Arc::new(Registry::new()), Arc::new(Asked::default()));
    let answering = {
        let (runs, asked) = (runs.clone(), asked.clone());
        std::thread::spawn(move || {
            let t0 = Instant::now();
            loop {
                if let Some((given, _, _)) = asked.0.lock().unwrap().first().cloned() {
                    runs.answer(&given, json!("non")).expect("answered");
                    let bare = given.split('@').next().unwrap().trim_start_matches('#').to_string();
                    let later = Entry::new(Kind::Question, "question:q".into(), Some("another-run".into()), None, "AskNode".into(), "?".into(), Box::new(|| true), Box::new(|| {}), None);
                    runs.insert(&bare, later);
                    return (given, bare);
                }
                assert!(t0.elapsed() < Duration::from_secs(20), "no question was put");
                std::thread::sleep(Duration::from_millis(5));
            }
        })
    };
    let graph = { let runs = runs.clone(); let asked = asked.clone(); std::thread::spawn(move || run(&ASK.replace("$T", "20"), "l.q", runs, Some(asked))) };
    let (given, bare) = answering.join().unwrap();
    let late = runs.answer(&given, json!("une réponse tardive"));
    let alive = runs.contains(&bare);
    let _ = runs.answer(&bare, json!("fin"));
    let _ = graph.join();
    assert!(late.as_ref().is_err_and(|e| e.contains(&given)), "the late answer to {given} is refused, naming it: {late:?}");
    assert!(alive, "the later question under #{bare} is still open");
}
