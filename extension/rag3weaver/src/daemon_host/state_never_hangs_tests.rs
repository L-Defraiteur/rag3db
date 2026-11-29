//! The witness of the lot `state-never-hangs` (29 November 2026, Lucie: the IDE's page stuck « des fois » on « l'état
//! de l'hôte se lit », unblocked only by killing it): no load waits for ever. A relay between the browser and the host
//! holds the first answer of `/ide/etat`; the page says the host does not answer, offers to retry, and recovers by
//! itself when a new attempt is answered. The relay holds every read of the state until the witness has seen the page
//! say so — a read the stream's opening makes meanwhile is held too, so the page cannot render around the hold.

use serde_json::json;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

/// A relay in front of `upstream`: one request per connection (both ways closed after it), every `GET /ide/etat` held
/// until `open` is set (at most `hold`). Its address, how many `/ide/etat` it saw, and the gate.
fn holding_relay(upstream: String, hold: std::time::Duration) -> (String, Arc<AtomicUsize>, Arc<AtomicBool>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let seen = Arc::new(AtomicUsize::new(0));
    let count = seen.clone();
    let gate = Arc::new(AtomicBool::new(false));
    let opened = gate.clone();
    std::thread::spawn(move || {
        for client in listener.incoming().flatten() {
            let upstream = upstream.clone();
            let count = count.clone();
            let opened = opened.clone();
            std::thread::spawn(move || {
                let mut reader = BufReader::new(client.try_clone().unwrap());
                let mut head = Vec::new();
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 {
                        return;
                    }
                    let end = line == "\r\n";
                    if !line.to_ascii_lowercase().starts_with("connection:") {
                        head.extend_from_slice(line.as_bytes());
                    }
                    if end {
                        break;
                    }
                }
                let text = String::from_utf8_lossy(&head).to_string();
                if text.starts_with("GET /ide/etat") {
                    count.fetch_add(1, Ordering::SeqCst);
                    let since = std::time::Instant::now();
                    while !opened.load(Ordering::SeqCst) && since.elapsed() < hold {
                        std::thread::sleep(std::time::Duration::from_millis(100));
                    }
                }
                let length: usize = text.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0))).unwrap_or(0);
                let mut body = vec![0u8; length];
                if length > 0 && reader.read_exact(&mut body).is_err() {
                    return;
                }
                let Ok(mut up) = TcpStream::connect(&upstream) else { return };
                // The head without its blank line, then « Connection: close » on a line of its own: the host closes
                // after its answer, and the relay with it.
                let mut request = text.trim_end_matches("\r\n").to_string();
                request.push_str("\r\nConnection: close\r\n\r\n");
                let _ = up.write_all(request.as_bytes());
                let _ = up.write_all(&body);
                let mut client = client;
                let _ = std::io::copy(&mut up, &mut client);
                let _ = client.shutdown(std::net::Shutdown::Both);
            });
        }
    });
    (address, seen, gate)
}

/// **The page recovers from a held answer by itself**: the first `/ide/etat` held a minute, the page says within a few
/// seconds that the host does not answer and offers « Réessayer »; a new attempt, made by itself, is answered and the
/// page renders the host's home — without anyone reloading it.
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn the_page_recovers_by_itself_from_a_held_answer() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("the_page_recovers_by_itself_from_a_held_answer") else {
        return;
    };
    let (address, thread) = super::tests::hote_garde("j");
    let (relay, seen, gate) = holding_relay(address.to_string(), std::time::Duration::from_secs(120));
    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("http://{relay}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    n.attendre("(document.querySelector('[data-state-waiting]')?.innerText ?? '').includes('ne répond pas')", "the page says the host does not answer");
    assert_eq!(n.evaluer("!!document.querySelector('[data-state-waiting] button[data-retry]')"), json!(true), "it offers to retry");
    // The host answers again: the page must come back by itself, nobody reloading it.
    gate.store(true, Ordering::SeqCst);
    n.attendre("!document.querySelector('[data-state-waiting]') && (document.querySelector('#vue')?.innerText ?? '').includes('aucun dépôt')", "the page recovers by itself and renders the host's home");
    assert!(seen.load(Ordering::SeqCst) >= 2, "a new attempt was made");
    drop(n);
    let (status, _) = super::tests::demander("POST", &format!("http://{address}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
