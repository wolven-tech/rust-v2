//! Opt-in static asset profile for Cloudflare Workers.

use crate::Fallible;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    io::Write,
    path::{Component, Path},
    process::Command,
};

pub(crate) fn is_hex(value: &str, length: usize) -> bool {
    value.len() == length && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub(crate) fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn prepare() -> Fallible {
    let root = crate::styles::workspace_root()?;
    let revision = clean_revision(&root)?;
    let config_file = std::env::var("CLOUDFLARE_WRANGLER_CONFIG")
        .map_err(|_| "CLOUDFLARE_WRANGLER_CONFIG must name the local Wrangler configuration")?;
    let config_path = root.join(&config_file);
    let config_bytes = fs::read(&config_path)?;
    let asset_directory = validate_static_config(std::str::from_utf8(&config_bytes)?)?;
    let route_file = std::env::var("CLOUDFLARE_ROUTE_MANIFEST")
        .map_err(|_| "CLOUDFLARE_ROUTE_MANIFEST must name a tracked product route manifest")?;
    let route_path = Path::new(&route_file);
    if route_file.is_empty()
        || route_path
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err("route manifest must be a relative path within the checkout".into());
    }
    if !fs::symlink_metadata(root.join(route_path))?
        .file_type()
        .is_file()
    {
        return Err("route manifest must be a regular file".into());
    }
    git(&root, &["ls-files", "--error-unmatch", "--", &route_file])?;
    if std::env::var("PUBLIC_DISCOVERY_RUNTIME").as_deref() != Ok("static") {
        return Err("Cloudflare static profile requires PUBLIC_DISCOVERY_RUNTIME=static".into());
    }
    let timeout = if cfg!(target_os = "macos") {
        "gtimeout"
    } else {
        "timeout"
    };
    // The SSG renderer keeps pages already on disk (`clear_cache(false)`), so a
    // page left by an earlier build would be staged still linking the old
    // asset hashes beside the new assets.
    let output = root.join(crate::discovery::DX_OUTPUT);
    if output.try_exists()? {
        fs::remove_dir_all(&output)?;
    }
    let status = Command::new(timeout)
        .current_dir(&root)
        .env("CARGO_INCREMENTAL", "0")
        .args([
            "-k",
            "5",
            "240",
            "dx",
            "build",
            "--package",
            "web",
            "--platform",
            "web",
            "--release",
            "--ssg",
            "--fullstack",
            "true",
            "--force-sequential",
            "true",
            "--debug-symbols",
            "false",
        ])
        .status()?;
    if !status.success() {
        return Err(format!("SSG build failed: {status}").into());
    }
    if clean_revision(&root)? != revision {
        return Err("checkout changed during build".into());
    }
    stage()?;
    if clean_revision(&root)? != revision {
        return Err("checkout changed during staging".into());
    }
    if fs::read(&config_path)? != config_bytes {
        return Err("Wrangler config changed during build".into());
    }
    let config_parent = config_path
        .parent()
        .ok_or("Wrangler config has no parent")?;
    if fs::canonicalize(config_parent.join(asset_directory))?
        != fs::canonicalize(root.join(".cloudflare-artifacts/web"))?
    {
        return Err("Wrangler config must serve the prepared Cloudflare bundle".into());
    }
    let route_digest = hex_bytes(&Sha256::digest(fs::read(root.join(route_path))?));
    let bundle_hash = bundle_digest(&root.join(".cloudflare-artifacts/web"))?;
    let config_digest = hex_bytes(&Sha256::digest(&config_bytes));
    let records = root.join(".cloudflare-artifacts/preparations");
    fs::create_dir_all(&records)?;
    let path = records.join(format!("{revision}-{bundle_hash}-{config_digest}.json"));
    let record = serde_json::json!({"status":"prepared", "git_sha":revision, "route_manifest":route_file, "route_manifest_sha256":route_digest, "bundle_sha256":bundle_hash, "config_sha256":config_digest});
    let bytes = serde_json::to_vec_pretty(&record)?;
    write_immutable(&path, &bytes)?;
    println!("Prepared local build record: {}", path.display());
    Ok(())
}

pub(crate) fn write_immutable(path: &Path, bytes: &[u8]) -> Fallible {
    let parent = path.parent().ok_or("record has no parent directory")?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let temporary = parent.join(format!(".record-{}-{stamp}.tmp", std::process::id()));
    let mut owns_temporary = false;
    let result = (|| -> Fallible {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        owns_temporary = true;
        file.write_all(bytes)?;
        file.sync_all()?;
        match fs::hard_link(&temporary, path) {
            Ok(()) => Ok(()),
            Err(error)
                if error.kind() == std::io::ErrorKind::AlreadyExists
                    && fs::read(path)? == bytes =>
            {
                Ok(())
            }
            Err(error) => Err(error.into()),
        }
    })();
    if owns_temporary {
        fs::remove_file(&temporary)?;
    }
    result
}

pub fn validate_static_config(config: &str) -> Result<String, Box<dyn std::error::Error>> {
    let config: toml::Value = toml::from_str(config)?;
    let table = config.as_table().ok_or("invalid Wrangler config")?;
    if table.keys().any(|key| {
        !matches!(
            key.as_str(),
            "name" | "account_id" | "compatibility_date" | "workers_dev" | "assets"
        )
    }) {
        return Err("static config contains unsupported settings".into());
    }
    let name = table
        .get("name")
        .and_then(toml::Value::as_str)
        .ok_or("missing Worker name")?;
    if name.is_empty()
        || name.len() > 63
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        || name.starts_with('-')
        || name.ends_with('-')
        || name == "replace-with-worker-name"
        || table.get("workers_dev").and_then(toml::Value::as_bool) != Some(false)
    {
        return Err("configure a Worker name and disable workers.dev".into());
    }
    let date = table
        .get("compatibility_date")
        .and_then(toml::Value::as_str)
        .ok_or("missing compatibility date")?;
    chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|error| error.to_string())?;
    let account_id = table
        .get("account_id")
        .and_then(toml::Value::as_str)
        .ok_or("missing Cloudflare account ID")?;
    if !is_hex(account_id, 32) {
        return Err("invalid Cloudflare account ID".into());
    }
    let assets = table
        .get("assets")
        .and_then(toml::Value::as_table)
        .ok_or("missing static assets")?;
    if assets.keys().any(|key| {
        !matches!(
            key.as_str(),
            "directory" | "html_handling" | "not_found_handling"
        )
    }) || assets.get("html_handling").and_then(toml::Value::as_str)
        != Some("drop-trailing-slash")
        || assets
            .get("not_found_handling")
            .and_then(toml::Value::as_str)
            != Some("404-page")
    {
        return Err("invalid static asset routing".into());
    }
    Ok(assets
        .get("directory")
        .and_then(toml::Value::as_str)
        .filter(|path| !path.is_empty())
        .ok_or("missing assets directory")?
        .to_string())
}

pub(crate) fn git(root: &Path, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("git").current_dir(root).args(args).output()?;
    if !output.status.success() {
        return Err(format!("git {} failed", args.join(" ")).into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}

pub(crate) fn clean_revision(root: &Path) -> Result<String, Box<dyn std::error::Error>> {
    if !git(root, &["status", "--porcelain", "--untracked-files=all"])?.is_empty() {
        return Err("Cloudflare preparation requires a clean checkout".into());
    }
    let revision = git(root, &["rev-parse", "HEAD"])?;
    if !matches!(revision.len(), 40 | 64) || !revision.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err("git returned an invalid commit ID".into());
    }
    Ok(revision)
}

pub fn stage() -> Fallible {
    if std::env::var("PUBLIC_DISCOVERY_RUNTIME").as_deref() != Ok("static") {
        return Err("Cloudflare static profile requires PUBLIC_DISCOVERY_RUNTIME=static".into());
    }
    let expected_file = std::env::var("CLOUDFLARE_ROUTE_MANIFEST")
        .map_err(|_| "CLOUDFLARE_ROUTE_MANIFEST must name the product route manifest")?;
    let root = crate::styles::workspace_root()?;
    let expected_routes: Vec<String> =
        serde_json::from_slice(&fs::read(root.join(expected_file))?)?;
    let source = root.join("target/dx/web/release/web/public");
    collect_html(&source, &source, &mut BTreeSet::new())?;
    crate::discovery::stage_cloudflare()?;
    let bundle = root.join(".cloudflare-artifacts/web");
    verify_bundle(&bundle, &expected_routes)?;
    fs::write(
        bundle.join("404.html"),
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"robots\" content=\"noindex\"><title>Page not found</title></head><body><main><h1>Page not found</h1><p><a href=\"/\">Return to the home page</a></p></main></body></html>\n",
    )?;
    println!("Cloudflare static bundle verified at {}", bundle.display());
    println!("bundle sha256: {}", bundle_digest(&bundle)?);
    Ok(())
}

pub fn bundle_digest(bundle: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let mut files = BTreeSet::new();
    collect_files(bundle, bundle, &mut files)?;
    let mut hash = Sha256::new();
    for file in files {
        let name = file.to_str().ok_or("non-UTF-8 bundle path")?.as_bytes();
        let contents = fs::read(bundle.join(&file))?;
        hash.update((name.len() as u64).to_be_bytes());
        hash.update(name);
        hash.update((contents.len() as u64).to_be_bytes());
        hash.update(contents);
    }
    Ok(hex_bytes(&hash.finalize()))
}

fn collect_files(
    root: &Path,
    directory: &Path,
    files: &mut BTreeSet<std::path::PathBuf>,
) -> Fallible {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let ty = entry.file_type()?;
        if ty.is_symlink() {
            return Err("symlinks are not allowed in a static bundle".into());
        }
        if ty.is_dir() {
            collect_files(root, &path, files)?;
        } else if ty.is_file() {
            files.insert(path.strip_prefix(root)?.to_path_buf());
        } else {
            return Err("non-file in static bundle".into());
        }
    }
    Ok(())
}

pub fn verify_bundle(bundle: &Path, required_routes: &[String]) -> Fallible {
    let manifest: Value = serde_json::from_slice(&fs::read(bundle.join("route-manifest.json"))?)?;
    let origin = manifest["origin"].as_str().ok_or("missing origin")?;
    let routes = manifest["routes"].as_array().ok_or("missing routes")?;
    let mut actual_files = BTreeSet::new();
    collect_html(bundle, bundle, &mut actual_files)?;
    let mut expected = BTreeSet::new();
    let mut expected_files = BTreeSet::new();
    for route in routes {
        let route = route.as_str().ok_or("route must be a string")?;
        if !route.starts_with('/')
            || route.contains("//")
            || route == "/404"
            || (route != "/" && route.ends_with('/'))
            || route.contains(['?', '#', '\\'])
            || route.chars().any(char::is_control)
            || route.split('/').any(|part| part == "." || part == "..")
        {
            return Err(format!("invalid route {route:?}").into());
        }
        let target = if route == "/" {
            bundle.join("index.html")
        } else {
            bundle
                .join(route.trim_start_matches('/'))
                .join("index.html")
        };
        let flat = if route == "/" {
            target.clone()
        } else {
            bundle.join(format!("{}.html", route.trim_start_matches('/')))
        };
        if route != "/" && target.is_file() && flat.is_file() {
            return Err(format!("ambiguous HTML for {route}").into());
        }
        let file = if target.is_file() { target } else { flat };
        let html = fs::read_to_string(&file)?;
        expected_files.insert(file.strip_prefix(bundle)?.to_path_buf());
        let url = if route == "/" {
            format!("{origin}/")
        } else {
            format!("{origin}{route}")
        };
        let head = html
            .split_once("<head>")
            .and_then(|(_, rest)| rest.split_once("</head>"))
            .map(|(head, _)| head)
            .ok_or("missing HTML head")?;
        let head = without_comments(head)?;
        let canonical = head
            .split("<link ")
            .skip(1)
            .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
            .filter(|tag| attribute(tag, "rel") == Some("canonical"))
            .filter_map(|tag| attribute(tag, "href"))
            .collect::<Vec<_>>();
        if canonical.as_slice() != [url.as_str()] {
            return Err(format!("canonical mismatch for {route}").into());
        }
        if !expected.insert(url) {
            return Err(format!("duplicate route {route}").into());
        }
    }
    if !expected.contains(&format!("{origin}/")) {
        return Err("root route missing".into());
    }
    let required: BTreeSet<String> = required_routes
        .iter()
        .map(|route| {
            if route == "/" {
                format!("{origin}/")
            } else {
                format!("{origin}{route}")
            }
        })
        .collect();
    if required.len() != required_routes.len() || required != expected {
        return Err("staged routes and product route manifest differ".into());
    }
    if actual_files != expected_files {
        return Err("HTML files and route manifest differ".into());
    }
    let sitemap = without_comments(&fs::read_to_string(bundle.join("sitemap.xml"))?)?;
    if !sitemap.contains("<urlset ") || !sitemap.contains("</urlset>") {
        return Err("invalid sitemap root".into());
    }
    let mut actual = BTreeSet::new();
    for item in sitemap.split("<loc>").skip(1) {
        let (url, _) = item.split_once("</loc>").ok_or("invalid sitemap loc")?;
        if !actual.insert(url.to_string()) {
            return Err("duplicate sitemap URL".into());
        }
    }
    if actual != expected {
        return Err("sitemap and route manifest differ".into());
    }
    Ok(())
}

fn collect_html(
    root: &Path,
    directory: &Path,
    files: &mut BTreeSet<std::path::PathBuf>,
) -> Fallible {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let ty = entry.file_type()?;
        if ty.is_symlink() {
            return Err("symlinks are not allowed in a static bundle".into());
        }
        if ty.is_dir() {
            collect_html(root, &path, files)?;
        } else if ty.is_file()
            && path
                .extension()
                .is_some_and(|extension| extension == "html")
        {
            let relative = path.strip_prefix(root)?;
            if relative != Path::new("404.html") {
                files.insert(relative.to_path_buf());
            }
        } else if !ty.is_file() {
            return Err("non-file in static bundle".into());
        }
    }
    Ok(())
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let prefix = format!("{name}=\"");
    tag.split_ascii_whitespace().find_map(|field| {
        field
            .strip_prefix(&prefix)?
            .split_once('"')
            .map(|(value, _)| value)
    })
}

fn without_comments(mut html: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut result = String::new();
    while let Some((before, rest)) = html.split_once("<!--") {
        result.push_str(before);
        html = rest.split_once("-->").ok_or("unclosed HTML comment")?.1;
    }
    result.push_str(html);
    Ok(result)
}
