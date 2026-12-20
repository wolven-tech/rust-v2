//! Read-only Cloudflare deployment observations.

use crate::{
    Fallible,
    cloudflare::{
        bundle_digest, clean_revision, git, hex_bytes, is_hex, verify_bundle, write_immutable,
    },
    cloudflare_assets::Surface,
    process, workspace_root,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Component, Path},
    process::Command,
    time::{Duration, Instant},
};

pub fn receipt(args: &[String]) -> Fallible {
    if args.len() != 4 || !matches!(args[0].as_str(), "release" | "rollback") {
        return Err("usage: cargo xtask receipt-cloudflare <release|rollback> <source.json> <version-id> <wrangler-config>".into());
    }
    if !valid_id(&args[2]) {
        return Err("invalid provider version ID".into());
    }
    let root = workspace_root()?;
    let source: Value = serde_json::from_slice(&fs::read(root.join(&args[1]))?)?;
    let sha = source["git_sha"].as_str().ok_or("missing source git SHA")?;
    let digest = source["bundle_sha256"]
        .as_str()
        .ok_or("missing source bundle digest")?;
    let config_digest = source["config_sha256"]
        .as_str()
        .ok_or("missing source config digest")?;
    let surface = Surface::parse(source["surface"].as_str())?;
    let route_digest = source["route_manifest_sha256"].as_str();
    if (surface == Surface::Web) != route_digest.is_some() {
        return Err("route manifest digest must be present for web and absent for app".into());
    }
    if !is_hex(sha, 40) && !is_hex(sha, 64) {
        return Err("invalid source git SHA".into());
    }
    if !is_hex(digest, 64) {
        return Err("invalid source bundle digest".into());
    }
    if route_digest.is_some_and(|digest| !is_hex(digest, 64)) {
        return Err("invalid source route manifest digest".into());
    }
    if !is_hex(config_digest, 64)
        || hex_bytes(&Sha256::digest(fs::read(root.join(&args[3]))?)) != config_digest
    {
        return Err("Wrangler config differs from preparation".into());
    }
    let required_status = if args[0] == "release" {
        "prepared"
    } else {
        "provider_version_observed"
    };
    if source["status"].as_str() != Some(required_status) {
        return Err("source record has the wrong status".into());
    }
    if args[0] == "release"
        && (clean_revision(&root)? != sha || bundle_digest(&root.join(surface.output()))? != digest)
    {
        return Err("checkout or current bundle differs from preparation".into());
    }
    if args[0] == "release" && surface == Surface::App {
        let bundle = root.join(surface.output());
        if !fs::read_to_string(bundle.join("robots.txt"))?.contains("Disallow: /")
            || !fs::read_to_string(bundle.join("_headers"))?.contains("private, no-store")
        {
            return Err("app bundle lost its noindex or private cache policy".into());
        }
    } else if args[0] == "release" {
        let manifest_path = source["route_manifest"]
            .as_str()
            .ok_or("missing prepared route manifest")?;
        if manifest_path.is_empty()
            || Path::new(manifest_path)
                .components()
                .any(|part| !matches!(part, Component::Normal(_)))
            || !fs::symlink_metadata(root.join(manifest_path))?
                .file_type()
                .is_file()
        {
            return Err("invalid prepared route manifest path".into());
        }
        git(&root, &["ls-files", "--error-unmatch", "--", manifest_path])?;
        let manifest = fs::read(root.join(manifest_path))?;
        if source["route_manifest_sha256"].as_str()
            != Some(hex_bytes(&Sha256::digest(&manifest)).as_str())
        {
            return Err("route manifest differs from preparation".into());
        }
        let routes: Vec<String> = serde_json::from_slice(&manifest)?;
        let bundle = root.join(surface.output());
        verify_bundle(&bundle, &routes)?;
        if !fs::read_to_string(bundle.join("404.html"))?.contains("noindex") {
            return Err("missing noindex 404 page".into());
        }
    } else if source["provider_version_id"].as_str() != Some(args[2].as_str()) {
        return Err("rollback version differs from prior receipt".into());
    }
    let deadline = Instant::now() + Duration::from_secs(60);
    let version = wrangler_json(
        &root,
        &args[3],
        &["versions", "view", &args[2], "--json"],
        deadline,
    )?;
    let deployments = wrangler_json(
        &root,
        &args[3],
        &["deployments", "list", "--json"],
        deadline,
    )?;
    let (deployment_id, observed_at) =
        verify_provider(&version, &deployments, &args[2], sha, digest, config_digest)?;
    let previous_version = if args[0] == "rollback" {
        Some(rollback_source(&deployments, &args[2])?)
    } else {
        None
    };
    if !valid_id(deployment_id) {
        return Err("invalid provider deployment ID".into());
    }
    let recorded_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();
    let record = serde_json::json!({"status":"provider_version_observed", "kind":args[0], "git_sha":sha, "bundle_sha256":digest, "surface":surface.name(), "route_manifest_sha256":route_digest, "config_sha256":config_digest, "provider_version_id":args[2], "from_provider_version_id":previous_version, "provider_deployment_id":deployment_id, "deployment_created_at_utc":observed_at, "recorded_at_unix_seconds":recorded_at, "public_surface_verified":false});
    let directory = root.join(".cloudflare-artifacts/receipts");
    fs::create_dir_all(&directory)?;
    let path = directory.join(format!("{}-{}.json", args[0], deployment_id));
    write_immutable(&path, &serde_json::to_vec_pretty(&record)?)?;
    println!("Provider observation recorded: {}", path.display());
    Ok(())
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 100
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

pub fn rollback_source<'a>(deployments: &'a Value, target: &str) -> Fallible<&'a str> {
    let mut ordered = Vec::new();
    for entry in deployments
        .as_array()
        .ok_or("invalid provider deployments")?
    {
        let time = chrono::DateTime::parse_from_rfc3339(
            entry["created_on"]
                .as_str()
                .ok_or("missing deployment time")?,
        )
        .map_err(|error| error.to_string())?;
        if ordered.iter().any(|(previous, _)| *previous == time) {
            return Err("ambiguous provider deployment timestamps".into());
        }
        ordered.push((time, entry));
    }
    ordered.sort_by_key(|(time, _)| *time);
    let previous = ordered
        .iter()
        .rev()
        .nth(1)
        .ok_or("rollback has no prior deployment")?
        .1;
    let versions = previous["versions"]
        .as_array()
        .ok_or("invalid prior deployment versions")?;
    if versions.len() != 1 || versions[0]["percentage"].as_f64() != Some(100.0) {
        return Err("prior deployment is not a single version".into());
    }
    let source = versions[0]["version_id"]
        .as_str()
        .ok_or("missing prior version")?;
    if !valid_id(source) || source == target {
        return Err("invalid rollback source version".into());
    }
    Ok(source)
}

fn wrangler_json(root: &Path, config: &str, args: &[&str], deadline: Instant) -> Fallible<Value> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err("provider observation timed out".into());
    }
    let output = process::output_with_deadline(
        Command::new("wrangler")
            .current_dir(root)
            .args(["--config", config])
            .args(args),
        remaining,
    )?;
    if !output.status.success() {
        return Err("provider observation failed".into());
    }
    Ok(serde_json::from_slice(&output.stdout)?)
}

pub fn verify_provider<'a>(
    version: &Value,
    deployments: &'a Value,
    id: &str,
    sha: &str,
    digest: &str,
    config_digest: &str,
) -> Fallible<(&'a str, &'a str)> {
    let message = format!("rv2 sha={sha} bundle={digest} config={config_digest}");
    if version["id"].as_str() != Some(id)
        || version["annotations"]["workers/message"].as_str() != Some(message.as_str())
    {
        return Err("provider version identity or annotation does not match".into());
    }
    let mut latest = None;
    for entry in deployments
        .as_array()
        .ok_or("invalid provider deployments")?
    {
        let timestamp = chrono::DateTime::parse_from_rfc3339(
            entry["created_on"]
                .as_str()
                .ok_or("missing deployment time")?,
        )
        .map_err(|error| error.to_string())?;
        if latest
            .as_ref()
            .is_some_and(|(previous, _)| timestamp == *previous)
        {
            return Err("ambiguous provider deployment timestamps".into());
        }
        if latest
            .as_ref()
            .is_none_or(|(previous, _)| timestamp > *previous)
        {
            latest = Some((timestamp, entry));
        }
    }
    let (_, latest) = latest.ok_or("no provider deployment")?;
    let versions = latest["versions"]
        .as_array()
        .ok_or("invalid deployment versions")?;
    if versions.len() != 1
        || versions[0]["version_id"].as_str() != Some(id)
        || versions[0]["percentage"].as_f64() != Some(100.0)
    {
        return Err("version does not have all deployment traffic".into());
    }
    Ok((
        latest["id"].as_str().ok_or("missing deployment ID")?,
        latest["created_on"]
            .as_str()
            .ok_or("missing deployment time")?,
    ))
}
