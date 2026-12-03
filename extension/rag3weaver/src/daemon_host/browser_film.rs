//! **The film of a page** (2 December 2026, Lucie: every attempt at a demo is filmed, « au cas où ça devient la démo du
//! siècle »). The browser films its page itself (`Page.startScreencast`): each frame is written as it comes, with its
//! time, under a persistent frames folder beside the film; at the end, ffmpeg — called as an outside tool, never linked — assembles them at their
//! real pace into a webm, put with a sheet of its own (`<film>.json`: the date, the name, the host's head, the frames,
//! the duration, the keeping) in the films' folder, outside the repository. `RAG3WEAVER_FILMER=<folder>` films every page
//! of the browser witnesses; the films of that folder older than `RAG3WEAVER_FILM_GARDE_JOURS` days (30 by default) go
//! at each new optional film — only the films this module made, known by their sheet. Strict model capture never purges its evidence.

use base64::Engine as _;
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[path = "capture_gate.rs"]
mod gate;
pub(crate) use gate::CaptureGate;

/// The days a film is kept, by default.
pub(crate) const KEEPING_DAYS: u64 = 30;

/// A film in the making: its frames on disk, each with its time.
pub(crate) struct Film {
    /// Where the finished film goes.
    out: PathBuf,
    /// Its name: what was filmed (a witness, a task).
    name: String,
    /// Persistent frames, including a failed attempt; never removed at Drop.
    frames_dir: PathBuf,
    gate: CaptureGate,
    strict: bool,
    frames: Vec<(f64, PathBuf)>,
}

impl Film {
    /// A film of `name`, to be put in `out`.
    pub(crate) fn new(out: &Path, name: &str) -> Film {
        let gate = CaptureGate::default();
        let made = std::fs::create_dir_all(out)
            .and_then(|_| tempfile::Builder::new().prefix("frames-").tempdir_in(out));
        let frames_dir = match made {
            Ok(d) => d.keep(),
            Err(e) => {
                gate.fail(format!("capture storage {}: {e}", out.display()));
                out.join("unavailable")
            }
        };
        Film {
            out: out.to_path_buf(),
            name: name.to_string(),
            frames_dir,
            frames: Vec::new(),
            gate,
            strict: false,
        }
    }

    /// The film `RAG3WEAVER_FILMER` asks for, if it does.
    pub(crate) fn from_env(name: &str) -> Option<Film> {
        std::env::var_os("RAG3WEAVER_FILMER")
            .filter(|v| !v.is_empty())
            .map(|out| Film::new(Path::new(&out), name))
    }

    /// A frame of the screencast (`Page.screencastFrame`): its JPEG in base64, its time in seconds.
    pub(crate) fn frame(&mut self, data: &str, at: f64) {
        let result = (|| {
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(data)
                .map_err(|e| format!("invalid capture frame: {e}"))?;
            let path = self
                .frames_dir
                .join(format!("{:06}.jpg", self.frames.len()));
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .map_err(|e| e.to_string())?;
            file.write_all(&bytes)
                .and_then(|_| file.sync_data())
                .map_err(|e| e.to_string())?;
            self.frames.push((at, path));
            Ok::<_, String>(())
        })();
        if let Err(why) = result {
            self.gate.fail(why);
        }
    }

    pub(crate) fn gate(&self) -> CaptureGate {
        self.gate.clone()
    }
    pub(crate) fn frame_count(&self) -> usize {
        self.frames.len()
    }

    pub(crate) fn has_frame(&self) -> bool {
        !self.frames.is_empty()
    }

    /// Encode the first persisted frame, then persist the readiness receipt. No model is called here.
    pub(crate) fn prepare_models(&mut self, encoder: &Path) -> Result<CaptureGate, String> {
        self.strict = true;
        let result = (|| {
            if let Some(why) = self.gate.failure() {
                return Err(why);
            }
            let frame = &self
                .frames
                .first()
                .ok_or("capture not ready: no image received")?
                .1;
            let probe = self.frames_dir.join("encoder-probe.webm");
            let log = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(self.frames_dir.join("encoder-probe.log"))
                .map_err(|e| e.to_string())?;
            let mut child = Command::new(encoder)
                .args(["-hide_banner", "-loglevel", "error", "-n", "-i"])
                .arg(frame)
                .args([
                    "-frames:v",
                    "1",
                    "-vf",
                    "scale=trunc(iw/2)*2:trunc(ih/2)*2",
                    "-c:v",
                    "libvpx",
                    "-pix_fmt",
                    "yuv420p",
                ])
                .arg(&probe)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(log)
                .spawn()
                .map_err(|e| format!("capture encoder {}: {e}", encoder.display()))?;
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            let status = loop {
                if let Some(s) = child.try_wait().map_err(|e| e.to_string())? {
                    break s;
                }
                if std::time::Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("capture encoder timed out after 10 s".into());
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            };
            if !status.success() || !probe.metadata().is_ok_and(|m| m.len() > 0) {
                return Err(format!(
                    "capture encoder failed ({status}); frames and encoder-probe.log preserved"
                ));
            }
            std::fs::File::open(&probe)
                .and_then(|f| f.sync_all())
                .map_err(|e| e.to_string())?;
            let receipt = json!({"ready_at_ns":gate::now_ns(), "directory":self.frames_dir,
                "frame":{"path":frame,"blake3":gate::digest(frame)?},
                "probe":{"path":probe,"blake3":gate::digest(&probe)?}, "encoder":encoder});
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(self.frames_dir.join("capture-ready.json"))
                .map_err(|e| e.to_string())?;
            serde_json::to_writer_pretty(&mut file, &receipt).map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())?;
            std::fs::File::open(&self.frames_dir)
                .and_then(|f| f.sync_all())
                .map_err(|e| e.to_string())?;
            self.gate.ready(receipt);
            Ok(self.gate.clone())
        })();
        if let Err(why) = &result {
            self.gate.fail(why.clone());
        }
        result
    }

    /// **The film assembled**: the frames at their real pace (each lasts until the next; the last one second), ffmpeg's
    /// webm and its sheet in `out`, the films past their keeping gone. Gives the webm's path.
    pub(crate) fn assemble(self, extra: Value) -> Result<PathBuf, String> {
        self.gate.fail("capture stopped");
        if self.frames.is_empty() {
            return Err(format!("the film {}: no frame", self.name));
        }
        std::fs::create_dir_all(&self.out).map_err(|e| format!("{}: {e}", self.out.display()))?;
        let mut list = String::new();
        for (i, (at, path)) in self.frames.iter().enumerate() {
            let lasts = self
                .frames
                .get(i + 1)
                .map(|(next, _)| (next - at).max(0.001))
                .unwrap_or(1.0);
            list.push_str(&format!("file '{}'\nduration {lasts:.3}\n", path.display()));
        }
        // The concat demuxer takes the last duration only from a file repeated after it.
        list.push_str(&format!(
            "file '{}'\n",
            self.frames.last().unwrap().1.display()
        ));
        let list_path = self.frames_dir.join("frames.txt");
        std::fs::write(&list_path, list).map_err(|e| e.to_string())?;
        let head = head();
        let stem = format!("{}-{}-{head}", stamp(), safe(&self.name));
        let webm = self.out.join(format!("{stem}.webm"));
        let made = Command::new("ffmpeg")
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-y",
                "-f",
                "concat",
                "-safe",
                "0",
                "-i",
            ])
            .arg(&list_path)
            .args([
                "-vf",
                "fps=25,scale=trunc(iw/2)*2:trunc(ih/2)*2",
                "-c:v",
                "libvpx",
                "-b:v",
                "2M",
                "-pix_fmt",
                "yuv420p",
            ])
            .arg(&webm)
            .output()
            .map_err(|e| {
                format!(
                    "ffmpeg, an outside tool, is not there to assemble the film {}: {e}",
                    self.name
                )
            })?;
        if !made.status.success() {
            return Err(format!("ffmpeg: {}", String::from_utf8_lossy(&made.stderr)));
        }
        let duration = self.frames.last().unwrap().0 - self.frames[0].0 + 1.0;
        let keeping = keeping_days();
        let sheet = json!({
            "rag3weaver_film": true, "name": self.name, "date": stamp(), "head": head,
            "frames": self.frames.len(), "duration_s": (duration * 10.0).round() / 10.0, "keeping_days": keeping, "extra": extra,
        });
        std::fs::write(
            webm.with_extension("json"),
            serde_json::to_vec_pretty(&sheet).unwrap(),
        )
        .map_err(|e| e.to_string())?;
        if !self.strict {
            purge(&self.out, keeping);
        }
        Ok(webm)
    }
}

/// The days of keeping: `RAG3WEAVER_FILM_GARDE_JOURS`, else [`KEEPING_DAYS`].
fn keeping_days() -> u64 {
    std::env::var("RAG3WEAVER_FILM_GARDE_JOURS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(KEEPING_DAYS)
}

/// **The films past their keeping go**: only those with a sheet of this module (`rag3weaver_film`), the webm and its
/// sheet; nothing else of the folder is touched.
pub(crate) fn purge(out: &Path, keeping_days: u64) {
    let Ok(entries) = std::fs::read_dir(out) else {
        return;
    };
    let bound = std::time::Duration::from_secs(keeping_days * 86_400);
    for entry in entries.flatten() {
        let sheet = entry.path();
        if sheet.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let ours = std::fs::read(&sheet)
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .is_some_and(|v| v["rag3weaver_film"] == true);
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > bound);
        if ours && old {
            let _ = std::fs::remove_file(sheet.with_extension("webm"));
            let _ = std::fs::remove_file(&sheet);
        }
    }
}

/// The date and time, for the film's name.
fn stamp() -> String {
    Command::new("date")
        .arg("+%Y-%m-%d-%H%M%S")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "date".into())
}

/// The host's head: `RAG3WEAVER_FILM_TETE`, else the head of the tree the crate is built from.
fn head() -> String {
    if let Ok(h) = std::env::var("RAG3WEAVER_FILM_TETE") {
        return safe(&h);
    }
    Command::new("git")
        .args([
            "-C",
            env!("CARGO_MANIFEST_DIR"),
            "rev-parse",
            "--short=10",
            "HEAD",
        ])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "tete".into())
}

/// A name as a file name: letters, digits, - and _.
fn safe(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    s.chars().take(80).collect()
}

impl Drop for Film {
    fn drop(&mut self) {
        self.gate.fail("capture stopped");
    }
}
