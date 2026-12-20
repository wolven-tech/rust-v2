//! Opt-in static asset profile for Cloudflare Workers.

use crate::discovery::DX_OUTPUT;
use crate::{
    Fallible,
    cloudflare_assets::{Surface, check_redirects, headers, load_static_config},
    process, workspace_root,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    io::Write,
    path::{Component, Path},
    process::Command,
};

pub fn is_hex(value: &str, length: usize) -> bool {
    value.len() == length && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Build, stage and record one surface from a clean checkout.
pub fn prepare(surface: Option<&str>) -> Fallible {
    let surface = Surface::parse(surface)?;
    let root = workspace_root()?;
    let revision = clean_revision(&root)?;
    let config_file = std::env::var("CLOUDFLARE_WRANGLER_CONFIG")
        .map_err(|_| "CLOUDFLARE_WRANGLER_CONFIG must name the local Wrangler configuration")?;
    let config_path = root.join(&config_file);
    let config_bytes = fs::read(&config_path)?;
    let config = load_static_config(&config_file, std::str::from_utf8(&config_bytes)?)?;
    if config.surface != surface {
        return Err(format!(
            "Wrangler config serves the {} bundle, not {}",
            config.surface.name(),
            surface.name()
        )
        .into());
    }
    let route_file = match surface {
        Surface::Web => Some(tracked_route_manifest(&root)?),
        Surface::App => None,
    };
    // The SSG renderer keeps pages already on disk (`clear_cache(false)`), so a
    // page left by an earlier build would be staged still linking the old
    // asset hashes beside the new assets.
    if surface == Surface::Web {
        let output = root.join(DX_OUTPUT);
        if output.try_exists()? {
            fs::remove_dir_all(&output)?;
        }
    }
    let build: &[&str] = match surface {
        Surface::Web => &[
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
        ],
        Surface::App => &[
            "build",
            "--package",
            "app",
            "--platform",
            "web",
            "--release",
            "--debug-symbols",
            "false",
        ],
    };
    process::run_with_deadline(
        Command::new("dx")
            .current_dir(&root)
            .env("CARGO_INCREMENTAL", "0")
            .args(build),
        process::step_deadline(),
    )
    .map_err(|error| format!("{} build failed: {error}", surface.name()))?;
    if clean_revision(&root)? != revision {
        return Err("checkout changed during build".into());
    }
    stage(Some(surface.name()))?;
    if clean_revision(&root)? != revision {
        return Err("checkout changed during staging".into());
    }
    if fs::read(&config_path)? != config_bytes {
        return Err("Wrangler config changed during build".into());
    }
    let config_parent = config_path
        .parent()
        .ok_or("Wrangler config has no parent")?;
    let bundle = root.join(surface.output());
    if fs::canonicalize(config_parent.join(&config.directory))? != fs::canonicalize(&bundle)? {
        return Err("Wrangler config must serve the prepared Cloudflare bundle".into());
    }
    let worker_digest = config
        .worker
        .as_ref()
        .map(|main| tracked_worker(&root, &config_parent.join(main)))
        .transpose()?;
    let route_digest = route_file
        .as_ref()
        .map(|file| fs::read(root.join(file)).map(|bytes| hex_bytes(&Sha256::digest(bytes))))
        .transpose()?;
    let bundle_hash = bundle_digest(&bundle)?;
    let config_digest = hex_bytes(&Sha256::digest(&config_bytes));
    let records = root.join(".cloudflare-artifacts/preparations");
    fs::create_dir_all(&records)?;
    let path = records.join(format!(
        "{}-{revision}-{bundle_hash}-{config_digest}.json",
        surface.name()
    ));
    let record = serde_json::json!({"status":"prepared", "surface":surface.name(), "git_sha":revision, "route_manifest":route_file, "route_manifest_sha256":route_digest, "bundle_sha256":bundle_hash, "config_sha256":config_digest, "worker_sha256":worker_digest});
    let bytes = serde_json::to_vec_pretty(&record)?;
    write_immutable(&path, &bytes)?;
    println!("Prepared local build record: {}", path.display());
    Ok(())
}

/// The app Worker ships from the checkout, so a clean revision pins its code.
fn tracked_worker(root: &Path, main: &Path) -> Fallible<String> {
    let main = fs::canonicalize(main).map_err(|_| "Wrangler `main` must name an existing file")?;
    let relative = main
        .strip_prefix(fs::canonicalize(root)?)
        .map_err(|_| "Wrangler `main` must be inside the checkout")?
        .to_str()
        .ok_or("Wrangler `main` path is not UTF-8")?
        .to_string();
    git(root, &["ls-files", "--error-unmatch", "--", &relative])
        .map_err(|_| format!("Wrangler `main` ({relative}) must be a tracked file"))?;
    Ok(hex_bytes(&Sha256::digest(fs::read(&main)?)))
}

fn tracked_route_manifest(root: &Path) -> Fallible<String> {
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
    git(root, &["ls-files", "--error-unmatch", "--", &route_file])?;
    require_discovery_runtime()?;
    Ok(route_file)
}

/// Checked before the SSG build so a missing policy fails in seconds. Both
/// policies serve as plain assets: `hydrate` adds same-origin JS and WASM, which
/// the Worker serves like any other file.
fn require_discovery_runtime() -> Fallible {
    match std::env::var("PUBLIC_DISCOVERY_RUNTIME").as_deref() {
        Ok("static" | "hydrate") => Ok(()),
        _ => Err("PUBLIC_DISCOVERY_RUNTIME must be `static` or `hydrate`".into()),
    }
}

pub fn write_immutable(path: &Path, bytes: &[u8]) -> Fallible {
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

pub fn git(root: &Path, args: &[&str]) -> Fallible<String> {
    let output = crate::capture(Command::new("git").current_dir(root).args(args))
        .map_err(|error| format!("git {} failed: {error}", args.join(" ")))?;
    Ok(output.trim().to_string())
}

pub fn clean_revision(root: &Path) -> Fallible<String> {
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

/// Stage one surface into `.cloudflare-artifacts/<surface>` with `_headers`.
pub fn stage(surface: Option<&str>) -> Fallible {
    let surface = Surface::parse(surface)?;
    let root = workspace_root()?;
    let bundle = root.join(surface.output());
    match surface {
        Surface::Web => {
            require_discovery_runtime()?;
            let expected_file = std::env::var("CLOUDFLARE_ROUTE_MANIFEST")
                .map_err(|_| "CLOUDFLARE_ROUTE_MANIFEST must name the product route manifest")?;
            let expected_routes: Vec<String> =
                serde_json::from_slice(&fs::read(root.join(expected_file))?)?;
            let source = root.join(DX_OUTPUT);
            collect_html(&source, &source, &mut BTreeSet::new())?;
            // Staging renders the router's not-found page as `404.html`, which
            // Wrangler's `not_found_handling = "404-page"` serves.
            crate::discovery::stage_cloudflare()?;
            verify_bundle(&bundle, &expected_routes)?;
            if !fs::read_to_string(bundle.join("404.html"))?.contains("noindex") {
                return Err("the staged 404.html has no noindex meta".into());
            }
        }
        Surface::App => crate::discovery::stage_app_cloudflare()?,
    }
    write_headers(&bundle, surface)?;
    println!(
        "Cloudflare {} bundle verified at {}",
        surface.name(),
        bundle.display()
    );
    println!("bundle sha256: {}", bundle_digest(&bundle)?);
    Ok(())
}

pub fn write_headers(bundle: &Path, surface: Surface) -> Fallible {
    if let Ok(redirects) = fs::read_to_string(bundle.join("_redirects")) {
        check_redirects(&redirects)?;
    }
    let mut files = BTreeSet::new();
    collect_files(bundle, bundle, &mut files)?;
    let paths = files
        .iter()
        .map(|file| {
            file.to_str()
                .map(|path| path.replace('\\', "/"))
                .ok_or("non-UTF-8 bundle path")
        })
        .collect::<Result<Vec<_>, _>>()?;
    fs::write(bundle.join("_headers"), headers(surface, &paths)?)?;
    Ok(())
}

pub fn bundle_digest(bundle: &Path) -> Fallible<String> {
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

fn without_comments(mut html: &str) -> Fallible<String> {
    let mut result = String::new();
    while let Some((before, rest)) = html.split_once("<!--") {
        result.push_str(before);
        html = rest.split_once("-->").ok_or("unclosed HTML comment")?.1;
    }
    result.push_str(html);
    Ok(result)
}
