//! A process family for the runner tests: a shell that backgrounds a
//! grandchild, the shape of `cargo` waiting on `rustc`.

use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

pub fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xtask-process-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

pub fn family(pidfile: &std::path::Path) -> Command {
    let mut command = Command::new("sh");
    command.args([
        "-c",
        &format!("sleep 60 & echo $! > '{}'; wait", pidfile.display()),
    ]);
    command
}

pub fn alive(pid: &str) -> bool {
    Command::new("kill")
        .args(["-0", pid])
        .status()
        .is_ok_and(|status| status.success())
}

pub fn grandchild_is_gone(pidfile: &std::path::Path) -> bool {
    let pid = std::fs::read_to_string(pidfile).unwrap();
    let pid = pid.trim();
    // A killed orphan is reaped by init, which takes a moment.
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until {
        if !alive(pid) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}
