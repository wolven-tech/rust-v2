//! `curl` under a shared deadline, owned by xtask like every child.

use crate::{Fallible, process};
use std::{
    process::Command,
    time::{Duration, Instant},
};

/// `curl` with the time left before `deadline` as its own limit.
pub fn curl_raw(deadline: Instant, args: &[&str]) -> Fallible<std::process::Output> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err(format!(
            "over the {}s deadline before `curl {}`",
            process::step_deadline().as_secs(),
            args.last().copied().unwrap_or_default()
        )
        .into());
    }
    let max_time = remaining.as_secs().clamp(1, 30).to_string();
    Ok(process::output_with_deadline(
        Command::new("curl")
            .args(["--max-time", &max_time])
            .args(args),
        remaining + Duration::from_secs(1),
    )?)
}

pub fn curl(deadline: Instant, args: &[&str]) -> Fallible<Vec<u8>> {
    let mut full = vec!["-sS", "--fail"];
    full.extend_from_slice(args);
    let output = curl_raw(deadline, &full)?;
    if !output.status.success() {
        return Err(format!(
            "curl {} failed: {}",
            args.last().copied().unwrap_or_default(),
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    Ok(output.stdout)
}
