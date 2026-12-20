//! Child processes that cannot outlive the gate.
//!
//! `timeout 300 cargo xtask ci build` signals xtask, not the `cargo build` it
//! started: xtask died, its cargo reparented to PID 1 and kept the build
//! directory's lock, so the next gate queued behind a build nobody owned. The
//! invariant here is that xtask owns every child for its whole life. Each one
//! runs in its own process group, which xtask polls against a deadline and kills
//! as a group (cargo's rustc children included) on the deadline or on SIGINT,
//! SIGTERM or SIGHUP, then reaps.

use std::io::Read;
use std::process::{Command, ExitStatus, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// The 5-minute ceiling, less the grace an outer `timeout -k 15 300` allows,
/// so xtask's own kill lands first and names the step.
pub const STEP_DEADLINE: Duration = Duration::from_secs(285);

const POLL: Duration = Duration::from_millis(50);

static STOP: AtomicBool = AtomicBool::new(false);

use crate::Fallible;

/// Route SIGINT, SIGTERM and SIGHUP to [`request_stop`]. Call once, before the
/// first child.
#[cfg_attr(unix, expect(unsafe_code, reason = "FFI to libc `signal`"))]
pub fn install_signal_handlers() {
    #[cfg(unix)]
    {
        extern "C" fn on_signal(_: i32) {
            request_stop();
        }
        for signal in [sys::SIGHUP, sys::SIGINT, sys::SIGTERM] {
            // SAFETY: the handler only stores to an atomic, which is
            // async-signal-safe.
            unsafe { sys::signal(signal, on_signal as *const () as usize) };
        }
    }
}

/// Stop the running child as if xtask had been signalled.
pub fn request_stop() {
    STOP.store(true, Ordering::SeqCst);
}

/// The per-step deadline: [`STEP_DEADLINE`], or `XTASK_STEP_TIMEOUT` seconds
/// when that is lower. Raising it is not possible by design.
pub fn step_deadline() -> Duration {
    std::env::var("XTASK_STEP_TIMEOUT")
        .ok()
        .and_then(|secs| secs.parse().ok())
        .map(Duration::from_secs)
        .map_or(STEP_DEADLINE, |wanted| wanted.min(STEP_DEADLINE))
}

/// Run `command` to completion with inherited stdio, killing its whole process
/// group on the deadline or a stop request.
pub fn run_with_deadline(command: &mut Command, deadline: Duration) -> Fallible {
    let shown = describe(command);
    command
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    let status = supervise(command, deadline, &shown)?;
    if !status.success() {
        return Err(format!("`{shown}` failed: {status}").into());
    }
    Ok(())
}

/// Run `command` to completion with its output captured, under the same
/// ownership as [`run_with_deadline`]. A non-zero exit is not an error here:
/// the caller reads [`Output::status`], since some tools (`grep`) exit non-zero
/// to report an answer.
///
/// Every child runs in its own process group, so it no longer receives the
/// terminal's or an outer `timeout`'s signal; polling the stop flag here is
/// what still ends it.
pub fn output_with_deadline(command: &mut Command, deadline: Duration) -> Result<Output, String> {
    let shown = describe(command);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut stdout = None;
    let mut stderr = None;
    let status = supervise_with(command, deadline, &shown, |child| {
        // Drained on threads: a child blocked on a full pipe never exits.
        stdout = child.stdout.take().map(drain);
        stderr = child.stderr.take().map(drain);
    })?;
    let collect = |pipe: Option<std::thread::JoinHandle<Vec<u8>>>| {
        pipe.map(|handle| handle.join().unwrap_or_default())
            .unwrap_or_default()
    };
    Ok(Output {
        status,
        stdout: collect(stdout),
        stderr: collect(stderr),
    })
}

fn drain(mut pipe: impl Read + Send + 'static) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        bytes
    })
}

fn supervise(command: &mut Command, deadline: Duration, shown: &str) -> Result<ExitStatus, String> {
    supervise_with(command, deadline, shown, |_| {})
}

fn supervise_with(
    command: &mut Command,
    deadline: Duration,
    shown: &str,
    started_child: impl FnOnce(&mut std::process::Child),
) -> Result<ExitStatus, String> {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);

    let mut child = command
        .spawn()
        .map_err(|e| format!("could not run `{shown}`: {e}"))?;
    started_child(&mut child);
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {}
            Err(e) => return Err(format!("waiting on `{shown}`: {e}")),
        }
        let why = if STOP.load(Ordering::SeqCst) {
            "xtask was interrupted".to_string()
        } else if started.elapsed() > deadline {
            format!("over the {}s step deadline", deadline.as_secs())
        } else {
            std::thread::sleep(POLL);
            continue;
        };
        kill_group(&mut child);
        let _ = child.wait();
        return Err(format!("`{shown}` killed: {why}"));
    }
}

/// A child that runs beside xtask's own work, such as a server xtask requests
/// pages from. Dropping it kills its process group and reaps it, on every path
/// out of the caller, `?` included.
pub struct Background(std::process::Child);

impl Background {
    pub fn spawn(command: &mut Command) -> Result<Self, String> {
        let shown = describe(command);
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(command, 0);
        command
            .spawn()
            .map(Self)
            .map_err(|e| format!("could not run `{shown}`: {e}"))
    }

    pub fn exited(&mut self) -> bool {
        !matches!(self.0.try_wait(), Ok(None))
    }

    /// Wait for the child to exit on its own, until a stop request. On a stop,
    /// its group gets SIGTERM and `grace` to shut down cleanly before the drop
    /// kills it.
    pub fn wait_until_stopped(mut self, grace: Duration) -> Result<ExitStatus, String> {
        loop {
            match self.0.try_wait() {
                Ok(Some(status)) => return Ok(status),
                Ok(None) => {}
                Err(e) => return Err(format!("waiting on a background child: {e}")),
            }
            if STOP.load(Ordering::SeqCst) {
                break;
            }
            std::thread::sleep(POLL);
        }
        signal_group(&self.0, Signal::Term);
        let asked = Instant::now();
        while asked.elapsed() < grace {
            if let Ok(Some(_)) = self.0.try_wait() {
                break;
            }
            std::thread::sleep(POLL);
        }
        Err("xtask was interrupted".to_string())
    }
}

impl Drop for Background {
    fn drop(&mut self) {
        kill_group(&mut self.0);
        let _ = self.0.wait();
    }
}

enum Signal {
    Term,
    Kill,
}

#[cfg_attr(unix, expect(unsafe_code, reason = "FFI to libc `kill`"))]
fn signal_group(child: &std::process::Child, signal: Signal) {
    #[cfg(unix)]
    {
        // The child leads its own group, so its pid is the group id.
        let group = child.id() as i32;
        let signal = match signal {
            Signal::Term => sys::SIGTERM,
            Signal::Kill => sys::SIGKILL,
        };
        // SAFETY: plain syscall; a negative pid addresses the process group.
        unsafe { sys::kill(-group, signal) };
    }
    #[cfg(not(unix))]
    let _ = (child, signal);
}

fn kill_group(child: &mut std::process::Child) {
    signal_group(child, Signal::Kill);
    let _ = child.kill();
}

fn describe(command: &Command) -> String {
    std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(|part| part.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(unix)]
mod sys {
    // Signal numbers shared by Linux and macOS.
    pub const SIGHUP: i32 = 1;
    pub const SIGINT: i32 = 2;
    pub const SIGKILL: i32 = 9;
    pub const SIGTERM: i32 = 15;

    #[expect(unsafe_code, reason = "libc `signal` and `kill` declarations")]
    unsafe extern "C" {
        pub fn signal(signum: i32, handler: usize) -> usize;
        pub fn kill(pid: i32, sig: i32) -> i32;
    }
}
