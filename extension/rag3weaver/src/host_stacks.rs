//! **The stacks of a process, read by gdb** (1 December 2026), for the witnesses: an index wait past its bound
//! (`tests/common`), a browser witness's request in flight past its bound (`daemon_host::navigateur`). Compiled under
//! `cfg(test)` in the lib, and included by path in the e2e suites: never in the delivered binary.

/// **The stacks of every thread of this process**, read by `gdb -batch -p <pid> -ex "thread apply all bt"`. Under
/// `kernel.yama.ptrace_scope = 1` a process is traced only by its ancestors: this process allows any tracer for the time
/// of the reading (`PR_SET_PTRACER`), then takes it back. When the stacks cannot be read, says why (« piles non
/// relevées : … »).
pub fn host_stacks() -> String {
    stacks_of(std::process::id())
}

/// The stacks of every thread of process `pid`, read by gdb. For this process, any tracer is allowed for the time of the
/// reading; another process (a child) allows its tracer itself. gdb stops every thread of `pid` while it reads.
pub fn stacks_of(pid: u32) -> String {
    #[cfg(target_os = "linux")]
    {
        let own = pid == std::process::id();
        // SAFETY: prctl with integer arguments only; it changes who may trace this process, and is taken back below.
        if own {
            unsafe { libc::prctl(libc::PR_SET_PTRACER, libc::PR_SET_PTRACER_ANY, 0, 0, 0) };
        }
        // Into files, never a pipe: gdb stops every thread of this process, the one that would read the pipe too, and a
        // full pipe (64 KiB, a suite's dozens of threads) would hold gdb forever (1 December 2026, seen in the suite).
        let dir = std::env::temp_dir();
        let (out_path, err_path) = (dir.join(format!("host-stacks-{}.txt", std::process::id())), dir.join(format!("host-stacks-{}.err", std::process::id())));
        let status = (|| -> std::io::Result<std::process::ExitStatus> {
            std::process::Command::new("gdb")
                .args(["-batch", "-nx", "-p", &pid.to_string(), "-ex", "thread apply all bt"])
                .stdin(std::process::Stdio::null())
                .stdout(std::fs::File::create(&out_path)?)
                .stderr(std::fs::File::create(&err_path)?)
                .status()
        })();
        // SAFETY: as above, back to no designated tracer.
        if own {
            unsafe { libc::prctl(libc::PR_SET_PTRACER, 0, 0, 0, 0) };
        }
        let text = std::fs::read_to_string(&out_path).unwrap_or_default();
        let err = std::fs::read_to_string(&err_path).unwrap_or_default();
        let _ = (std::fs::remove_file(&out_path), std::fs::remove_file(&err_path));
        match status {
            Err(e) => format!("piles non relevées : gdb ne se lance pas ({e})"),
            Ok(_) if text.contains("Thread ") => text,
            Ok(_) => format!(
                "piles non relevées : gdb n'a rien lu (ptrace_scope {}) — {}",
                std::fs::read_to_string("/proc/sys/kernel/yama/ptrace_scope").unwrap_or_default().trim(),
                err.lines().take(3).collect::<Vec<_>>().join(" | ")
            ),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        "piles non relevées : hors Linux".to_string()
    }
}
