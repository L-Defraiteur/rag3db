//! Reading pauses for the scripted film only. No product event or UI content is synthesized.
use super::*;
use crate::daemon_host::navigateur::Navigateur;
use std::path::Path;
use std::sync::Condvar;
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct ReadHold {
    state: Mutex<(bool, bool)>,
    changed: Condvar,
}
impl ReadHold {
    pub fn after_source(&self, turns: &[crate::llm::Turn]) -> Result<(), crate::llm::LlmError> {
        if !turns.iter().any(|t| t.role == "tool" && t.content.contains("A17,ready,Wednesday")
            && t.content.contains("B04,cancelled,Wednesday") && t.content.contains("C21,ready,Thursday")) { return Ok(()); }
        let mut state=self.state.lock().unwrap();state.0=true;self.changed.notify_all();
        let (state,_)=self.changed.wait_timeout_while(state,Duration::from_secs(40),|s|!s.1).unwrap();
        if !state.1 { return Err(crate::llm::LlmError::Model("scripted capture hold timed out after actual source read".into())); }
        Ok(())
    }
    pub fn held(&self) -> bool { let s=self.state.lock().unwrap();s.0 && !s.1 }
    pub fn release(&self) { self.state.lock().unwrap().1=true;self.changed.notify_all(); }
}
pub(super) struct ReleaseOnDrop(pub Arc<ReadHold>);
impl Drop for ReleaseOnDrop {fn drop(&mut self){self.0.release();}}

fn latest_frame(dir: &Path) -> String {
    std::fs::read_dir(dir).unwrap().flatten().map(|e|e.file_name().to_string_lossy().to_string())
        .filter(|s|s.ends_with(".jpg")).max().expect("persisted stage image")
}
/// Frame identifiers are mapped to exported-film seconds through the original concat durations.
pub(super) fn stage(n:&mut Navigateur,proof:&Path,frames:&Path,label:&str,seconds:u64) {
    n.film_checkpoint().unwrap();let first=latest_frame(frames);let began=Instant::now();
    hold_frame(n,seconds);n.film_checkpoint().unwrap();
    let entry=json!({"label":label,"requested_read_s":seconds,"actual_hold_s":began.elapsed().as_secs_f64(),"first_frame":first,"last_frame":latest_frame(frames)});
    use std::io::Write;
    let mut f=std::fs::OpenOptions::new().create(true).append(true).open(proof.join("reading-stages.jsonl")).unwrap();
    writeln!(f,"{entry}").unwrap();
}
