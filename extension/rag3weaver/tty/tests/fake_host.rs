//! **The fake host of the script witnesses listens before it says where** (the pusher's tty step, 23 November 2026:
//! `plain_stays_attached` met « Connection refused », the fake host had written its `daemon.json` before binding its
//! port). Asked for port 0, it takes a free port, binds it, then writes the address it listens on; whoever reads the
//! file can connect at once. Two fake hosts never share a port.
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn start(dir: &std::path::Path) -> (Child, PathBuf) {
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("mesures/faux_hote.py");
    let dj = dir.join("daemon.json");
    let child = Command::new("python3")
        .arg(&script)
        .arg("0")
        .arg(dir.join("faux.jsonl"))
        .arg(&dj)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("python3 runs the fake host");
    (child, dj)
}

/// Reads the address as soon as the file holds a whole JSON document.
fn address(dj: &std::path::Path) -> String {
    let t0 = Instant::now();
    loop {
        if let Ok(s) = std::fs::read_to_string(dj) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
                return v["address"].as_str().expect("an address").to_string();
            }
        }
        assert!(t0.elapsed() < Duration::from_secs(30), "no daemon.json in 30 s");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn the_fake_host_listens_before_writing_its_address() {
    let d1 = tempfile_dir("a");
    let d2 = tempfile_dir("b");
    let (mut h1, dj1) = start(&d1);
    let (mut h2, dj2) = start(&d2);
    let (a1, a2) = (address(&dj1), address(&dj2));
    // Connected at once, without any retry: the file is written only once the port listens.
    let c1 = std::net::TcpStream::connect(&a1);
    let c2 = std::net::TcpStream::connect(&a2);
    let _ = h1.kill();
    let _ = h2.kill();
    assert!(!a1.ends_with(":0") && a1 != a2, "two fake hosts, two free ports: {a1} {a2}");
    assert!(c1.is_ok() && c2.is_ok(), "the address is written before the port listens: {c1:?} {c2:?}");
}

fn tempfile_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("tty-fake-host-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// **The terminal resolves its repository without waiting for the host's whole state** (a measure on 23 November
/// 2026: the terminal read `/ide/etat` after each resolution, only for the branch, 6.5 s each with 84 backends; the
/// start took 19 s). With a host whose state takes 3 s, the resolution answers in under a second, with the branch.
#[test]
fn the_resolution_does_not_wait_for_the_hosts_state() {
    let d = tempfile_dir("etat-lent");
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("mesures/faux_hote.py");
    let dj = d.join("daemon.json");
    let mut h = Command::new("python3").arg(&script).arg("0").arg(d.join("faux.jsonl")).arg(&dj).env("FAUX_ETAT_MS", "3000").stdout(Stdio::null()).stderr(Stdio::null()).spawn().expect("python3 runs the fake host");
    let ep = rag3weaver_tty::endpoint::Endpoint { address: address(&dj), token: "jeton-de-mesure".into(), user_token: None };
    let t0 = Instant::now();
    let r = rag3weaver_tty::client::resoudre(&rag3weaver_tty::client::agent(), &ep, "faux");
    let duree = t0.elapsed();
    let _ = h.kill();
    let _ = h.wait();
    let depot = r.expect("the repository resolves");
    assert_eq!(depot.branch, "master", "the branch comes with the resolution");
    assert!(duree < Duration::from_secs(1), "the resolution waited for the host's state: {duree:?}");
}

/// **The plain mode writes the line of a restart's gap, once** (28 November 2026: after a restart of the host, the
/// plain mode counted the mailbox's lines written meanwhile and never wrote them). On the fake host: a request, the
/// scripted step, then `POST /faux/restart` — another epoch, a line written to the mailbox while no stream carried it,
/// then the turn's end on the new series. The session's journal carries that line once, and the terminal exits.
#[test]
fn the_plain_mode_writes_the_line_of_a_restarts_gap_once() {
    let d = tempfile_dir("restart");
    let (mut fake, dj) = start(&d);
    let addr = address(&dj);
    let journal = d.join("plain.journal");
    let mut tty = Command::new(env!("CARGO_BIN_EXE_rag3weaver-tty"))
        .args(["--plain", "--depot", "faux", "--tache", "mesure", "--demande", "go", "--daemon-json"])
        .arg(&dj)
        .arg("--journal")
        .arg(&journal)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the terminal starts");
    std::thread::sleep(Duration::from_secs(6));
    let gap = "la ligne écrite pendant la relance, 28 nov.";
    let body = serde_json::json!({ "text": gap }).to_string();
    let mut c = std::net::TcpStream::connect(&addr).expect("the fake host answers");
    use std::io::{Read, Write};
    write!(c, "POST /faux/restart HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer jeton-de-mesure\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
    let mut answer = String::new();
    let _ = c.read_to_string(&mut answer);
    assert!(answer.contains("200"), "the fake host restarts: {answer}");
    let t0 = Instant::now();
    let code = loop {
        if let Some(s) = tty.try_wait().unwrap() {
            break Some(s);
        }
        if t0.elapsed() > Duration::from_secs(20) {
            let _ = tty.kill();
            break None;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let _ = fake.kill();
    let written = std::fs::read_to_string(&journal).unwrap_or_default();
    assert_eq!(written.matches(gap).count(), 1, "the gap's line is written once: {written}");
    assert!(code.is_some_and(|c| c.success()), "the terminal sees the turn's end and exits: {code:?}");
}
