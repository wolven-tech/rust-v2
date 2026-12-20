//! Production boundary for public discovery sites.
//!
//! Dioxus owns rendering. This module owns what is allowed to leave the
//! repository: public origins, crawl controls, a complete sitemap, a concise
//! fact record, and executable-script policy chosen explicitly per product.

use crate::ssg_template::{canonical_count, page_needs_render};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use crate::{Fallible, process, walk, workspace_root};

pub const DX_OUTPUT: &str = "target/dx/web/release/web/public";
const STAGED_OUTPUT: &str = ".fly-artifacts/web";
pub const CLOUDFLARE_OUTPUT: &str = ".cloudflare-artifacts/web";
const APP_DX_OUTPUT: &str = "target/dx/app/release/web/public";
const APP_STAGED_OUTPUT: &str = ".fly-artifacts/app";
const CLOUDFLARE_APP_OUTPUT: &str = ".cloudflare-artifacts/app";

/// The page both static profiles serve for an unknown path. The router's
/// catch-all renders it; staging requests this path, which no real route takes.
const NOT_FOUND_PATH: &str = "/__not-found";
const NOT_FOUND_PAGE: &str = "404.html";

/// Origins a release bundle must never reference.
const FORBIDDEN_ORIGINS: [&str; 3] = ["localhost", "127.0.0.1", "example.invalid"];

/// The starter's own name, which a product's release must have replaced.
const STARTER_NAME: &str = "rust-v2";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Runtime {
    Static,
    Hydrate,
}

#[derive(Debug)]
pub struct DiscoveryConfig {
    site_url: String,
    app_url: String,
    product_name: String,
    product_summary: String,
    social_image_url: String,
    last_modified: String,
    runtime: Runtime,
    google_verification_file: Option<String>,
}

impl DiscoveryConfig {
    pub fn from_env() -> Fallible<Self> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// The config from `lookup`, which answers each variable name; the caller
    /// decides where values come from without touching the process env.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Fallible<Self> {
        let required = |name: &str| required_from(&lookup, name);
        let product_name = parse_product_name(&required("PUBLIC_PRODUCT_NAME")?)?;

        let product_summary = required("PUBLIC_PRODUCT_SUMMARY")?;
        if product_summary.trim() != product_summary || !(40..=320).contains(&product_summary.len())
        {
            return Err("PUBLIC_PRODUCT_SUMMARY must be 40–320 trimmed characters".into());
        }

        let last_modified = required("PUBLIC_LAST_MODIFIED")?;
        validate_date(&last_modified)?;

        let runtime = match required("PUBLIC_DISCOVERY_RUNTIME")?.as_str() {
            "static" => Runtime::Static,
            "hydrate" => Runtime::Hydrate,
            _ => return Err("PUBLIC_DISCOVERY_RUNTIME must be `static` or `hydrate`".into()),
        };

        let google_verification_file = lookup("GOOGLE_SITE_VERIFICATION_FILE")
            .map(|value| validate_google_file(&value))
            .transpose()?;

        let site_url = parse_public_origin("PUBLIC_SITE_URL", &required("PUBLIC_SITE_URL")?)?;
        let social_image_url = parse_public_asset_url(
            "PUBLIC_SOCIAL_IMAGE_URL",
            &site_url,
            &required("PUBLIC_SOCIAL_IMAGE_URL")?,
        )?;

        Ok(Self {
            site_url,
            app_url: parse_public_origin("PUBLIC_APP_URL", &required("PUBLIC_APP_URL")?)?,
            product_name,
            product_summary,
            social_image_url,
            last_modified,
            runtime,
            google_verification_file,
        })
    }
}

pub fn stage_app() -> Fallible {
    stage_app_at(APP_STAGED_OUTPUT)
}

pub fn stage_app_cloudflare() -> Fallible {
    stage_app_at(CLOUDFLARE_APP_OUTPUT)
}

fn stage_app_at(output: &str) -> Fallible {
    let root = workspace_root()?;
    let source = root.join(APP_DX_OUTPUT);
    let destination = root.join(output);
    if !source.join("index.html").is_file() {
        return Err(format!(
            "missing Dioxus app output at {}\n         run documented `dx build --package app ...` command first",
            source.display()
        )
        .into());
    }

    let site_url = public_origin("PUBLIC_SITE_URL")?;
    let api_url = public_origin("PUBLIC_API_URL")?;
    let product_name = parse_product_name(&required("PUBLIC_PRODUCT_NAME")?)?;
    if destination.exists() {
        fs::remove_dir_all(&destination)?;
    }
    copy_tree(&source, &destination)?;

    let index = destination.join("index.html");
    let original = fs::read_to_string(&index)?;
    if !original.contains("noindex,nofollow,noarchive") {
        return Err("app HTML is missing production noindex policy".into());
    }
    let mut runtime_assets = BTreeMap::new();
    let transformed = replace_title(
        &externalize_runtime(&original, &mut runtime_assets),
        &format!("{product_name} — app"),
    )?;
    reject_template_placeholders(&index, &transformed)?;
    if transformed.contains("<script>") {
        return Err("app release contains an inline executable script".into());
    }
    fs::write(&index, transformed)?;
    let assets = destination.join("assets");
    fs::create_dir_all(&assets)?;
    for (name, source) in runtime_assets {
        fs::write(assets.join(name), source)?;
    }
    prune_unreferenced_assets(&destination)?;

    // One read per file, every needle checked against it.
    let identity = [&site_url, &api_url, &product_name];
    let mut compiled = [false; 3];
    for path in walk::files(&destination, None)? {
        let bytes = fs::read(&path)?;
        if path.extension().is_some_and(|ext| ext == "wasm") {
            for (found, needle) in compiled.iter_mut().zip(identity) {
                *found |= contains_bytes(&bytes, needle.as_bytes());
            }
        }
        if let Some(forbidden) = FORBIDDEN_ORIGINS
            .into_iter()
            .find(|origin| contains_bytes(&bytes, origin.as_bytes()))
        {
            return Err(format!("app bundle contains forbidden origin `{forbidden}`").into());
        }
    }
    if let Some((_, missing)) = compiled.iter().zip(identity).find(|(found, _)| !**found) {
        return Err(format!(
            "app WASM is missing compiled identity `{missing}`; rebuild with PUBLIC_* variables"
        )
        .into());
    }
    assert_not_starter(&index, &fs::read_to_string(&index)?, &product_name)?;

    fs::write(
        destination.join("robots.txt"),
        "User-agent: *\nDisallow: /\n",
    )?;
    println!("staged app at {}", destination.display());
    Ok(())
}

pub fn stage() -> Fallible {
    stage_with(&DiscoveryConfig::from_env()?)
}

/// The Fly/nginx profile with `config` rather than the process env.
pub fn stage_with(config: &DiscoveryConfig) -> Fallible {
    stage_at(STAGED_OUTPUT, config)
}

pub fn stage_cloudflare() -> Fallible {
    stage_at(CLOUDFLARE_OUTPUT, &DiscoveryConfig::from_env()?)
}

fn stage_at(output: &str, config: &DiscoveryConfig) -> Fallible {
    let root = workspace_root()?;
    let source = root.join(DX_OUTPUT);
    crate::collection_art::reviewed(&root)?;
    let destination = root.join(output);
    if !source.join("index.html").is_file() {
        return Err(format!(
            "missing Dioxus SSG output at {}\n         run documented `dx build ... --ssg` command first",
            source.display()
        )
        .into());
    }
    complete_ssg(&source)?;

    if destination.exists() {
        fs::remove_dir_all(&destination)?;
    }
    copy_tree(&source, &destination)?;

    let html_files = walk::files(&destination, Some("html"))?;
    if html_files.is_empty() {
        return Err("SSG output contains no HTML".into());
    }

    let assets = destination.join("assets");
    fs::create_dir_all(&assets)?;
    let mut runtime_assets = BTreeMap::new();
    let mut routes = Vec::new();

    let not_found = destination.join(NOT_FOUND_PAGE);
    for path in html_files {
        let original = fs::read_to_string(&path)?;
        if path == not_found {
            // Served for unknown paths, not a route: no discovery record, no
            // sitemap entry, but the same runtime policy and origin checks.
            let transformed = match config.runtime {
                Runtime::Static => strip_runtime(&original)?,
                Runtime::Hydrate => externalize_runtime(&original, &mut runtime_assets),
            };
            assert_release_page(&path, &transformed, config)?;
            if !transformed.contains("noindex") {
                return Err(format!("{} has no noindex meta", path.display()).into());
            }
            fs::write(&path, transformed)?;
            continue;
        }
        if !original.contains("application/ld+json") {
            return Err(format!("{} has no JSON-LD discovery record", path.display()).into());
        }

        let transformed = match config.runtime {
            Runtime::Static => strip_runtime(&original)?,
            Runtime::Hydrate => externalize_runtime(&original, &mut runtime_assets),
        };
        assert_release_html(&path, &transformed, config)?;
        fs::write(&path, transformed)?;
        routes.push(route_for_html(&destination, &path)?);
    }

    if config.runtime == Runtime::Static {
        remove_script_assets(&assets)?;
    }

    for (name, source) in runtime_assets {
        fs::write(assets.join(name), source)?;
    }
    prune_unreferenced_assets(&destination)?;
    crate::collection_art::stage(&root, &destination)?;

    routes.sort();
    routes.dedup();
    if !routes.iter().any(|route| route == "/") {
        return Err("SSG output has no root route".into());
    }
    let home = fs::read_to_string(destination.join("index.html"))?;
    if !home.contains(&config.product_summary) {
        return Err("root HTML does not contain PUBLIC_PRODUCT_SUMMARY".into());
    }

    write_discovery_files(&destination, config, &routes)?;
    let broken = broken_internal_links(&destination, &routes)?;
    if !broken.is_empty() {
        return Err(format!(
            "staged page(s) link to no staged route or file:\n         {}",
            broken.join("\n         ")
        )
        .into());
    }
    if output == CLOUDFLARE_OUTPUT {
        fs::write(
            destination.join("route-manifest.json"),
            serde_json::to_vec_pretty(&serde_json::json!({
                "origin": config.site_url,
                "routes": routes,
            }))?,
        )?;
    }
    println!(
        "staged {} routes at {} ({:?} runtime)",
        routes.len(),
        destination.display(),
        config.runtime
    );
    Ok(())
}

/// Renders every static route the SSG pass left out of `public`.
///
/// `dx build --ssg` requests all ~290 routes at once. macOS caps a listen
/// backlog at 128 (`kern.ipc.somaxconn`): 136 requests were reset, dx still
/// printed "SSG complete", and the site staged without those pages. The
/// server's incremental renderer writes each page it renders into `public`, so
/// requesting the missing routes one at a time completes the output. A route
/// still missing afterwards fails the stage.
///
/// The same server renders the not-found page into `404.html`. The whole
/// operation shares one deadline, so ~290 serial requests cannot run past the
/// step ceiling.
///
/// The server reads `public/index.html` as its template once, at start, and the
/// SSG pass has already overwritten that file with the rendered home page. It
/// starts from [`ssr_template`] of it instead; otherwise every page rendered
/// here carries the home page's `<head>` tags (a second canonical URL) and its
/// whole body after its own.
fn complete_ssg(public: &Path) -> Fallible {
    let deadline = Instant::now() + process::step_deadline();
    let server = public
        .parent()
        .ok_or("SSG output has no parent directory")?
        .join("server");
    if !server.is_file() {
        return Err(format!("missing SSG server at {}", server.display()).into());
    }
    let port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    let origin = format!("http://127.0.0.1:{port}");
    let home = public.join("index.html");
    let rendered = fs::read_to_string(&home)?;
    fs::write(&home, ssr_template(&rendered)?)?;
    let restore = RestoreOnDrop(&home, rendered);
    let mut child = crate::process::Background::spawn(
        Command::new(&server)
            // `cargo xtask` is `cargo run`, which sets CARGO_MANIFEST_DIR; the
            // server reads it as "not bundled" and links assets by source path.
            .env_remove("CARGO_MANIFEST_DIR")
            .env("IP", "127.0.0.1")
            .env("PORT", port.to_string())
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )?;
    let started = Instant::now();
    while std::net::TcpStream::connect(("127.0.0.1", port)).is_err() {
        if child.exited() {
            return Err("the SSG server exited before it listened".into());
        }
        if started.elapsed() > Duration::from_secs(30) {
            return Err("the SSG server did not listen within 30s".into());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    drop(restore);

    let routes: Vec<String> = serde_json::from_slice(&curl(
        deadline,
        &[
            "-X",
            "POST",
            "-H",
            "content-type: application/json",
            "-d",
            "{}",
            &format!("{origin}/api/static_routes"),
        ],
    )?)?;
    let page = |route: &str| {
        public
            .join(route.trim_start_matches('/'))
            .join("index.html")
    };
    // `clear_cache(false)` keeps pages from earlier builds, so a route reset in
    // this pass still has a page, rendered with the old `PUBLIC_*` values. A
    // page older than this server is treated as missing, and so is one without
    // exactly one canonical link: the unrendered template, or a page rendered
    // inside another.
    let built = fs::metadata(&server)?.modified()?;
    let missing: Vec<&String> = routes
        .iter()
        .filter(|route| {
            page_needs_render(
                fs::metadata(page(route))
                    .and_then(|meta| meta.modified())
                    .ok(),
                built,
                fs::read_to_string(page(route)).ok().as_deref(),
            )
        })
        .collect();
    for route in &missing {
        if page(route).is_file() {
            fs::remove_file(page(route))?;
        }
    }
    for route in &missing {
        curl(deadline, &["-o", "/dev/null", &format!("{origin}{route}")])?;
    }
    render_not_found(&origin, public, deadline)?;
    drop(child);

    let unrendered: Vec<&str> = missing
        .iter()
        .filter(|route| !page(route).is_file())
        .map(|route| route.as_str())
        .collect();
    if !unrendered.is_empty() {
        return Err(format!(
            "{} of {} static routes have no page after a second render: {}",
            unrendered.len(),
            routes.len(),
            unrendered.join(", ")
        )
        .into());
    }
    let root = workspace_root()?;
    let root = root.to_string_lossy();
    for route in &missing {
        let html = fs::read_to_string(page(route))?;
        if html.contains(root.as_ref()) {
            return Err(format!("{route} was rendered with source-path asset links").into());
        }
        if canonical_count(&html) != 1 {
            return Err(format!("{route} was rendered inside another page's template").into());
        }
    }
    if !missing.is_empty() {
        println!(
            "rendered {} of {} static routes the SSG pass missed",
            missing.len(),
            routes.len()
        );
    }
    Ok(())
}

/// Ends the template's own `<head>`; a rendered page's head tags follow it.
/// `apps/web/index.html` carries it.
pub const HEAD_END: &str = "<!-- page head -->";

/// The SSR template a rendered page was made from: the page's `<head>` tags
/// after [`HEAD_END`] and everything it rendered inside `#main`, up to and
/// including its hydration data, removed. A page that was never rendered (no
/// hydration data) is already a template and comes back unchanged.
pub fn ssr_template(rendered: &str) -> Fallible<String> {
    const DATA: &str = "window.initial_dioxus_hydration_data=";
    let Some(data) = rendered.find(DATA) else {
        return Ok(rendered.to_string());
    };
    let head_start = rendered
        .find(HEAD_END)
        .ok_or("the rendered page has no head marker; apps/web/index.html must keep it")?
        + HEAD_END.len();
    let head_end = head_start
        + rendered[head_start..]
            .find("</head>")
            .ok_or("no </head> after the head marker")?;
    let main = rendered
        .find(r#"id="main""#)
        .ok_or(r#"no id="main" element"#)?;
    let body_start = main + rendered[main..].find('>').ok_or("unclosed #main tag")? + 1;
    let body_end = data
        + rendered[data..]
            .find("</script>")
            .ok_or("unclosed hydration data script")?
        + "</script>".len();
    if !(head_end < body_start && body_start <= data) {
        return Err("the rendered page's head and #main are out of order".into());
    }
    Ok(format!(
        "{}{}{}",
        &rendered[..head_start],
        &rendered[head_end..body_start],
        &rendered[body_end..]
    ))
}

/// Writes the rendered home page back, however `complete_ssg` leaves.
struct RestoreOnDrop<'a>(&'a Path, String);

impl Drop for RestoreOnDrop<'_> {
    fn drop(&mut self) {
        let _ = fs::write(self.0, &self.1);
    }
}

/// The not-found page, requested from the running SSG server and written as
/// [`NOT_FOUND_PAGE`]. The catch-all route answers it like any page, so the
/// check is on the body: it must be the `noindex` NotFound page, not a route
/// that happens to match.
fn render_not_found(origin: &str, public: &Path, deadline: Instant) -> Fallible {
    let page = public.join(NOT_FOUND_PAGE);
    let page_arg = page.to_string_lossy();
    let output = curl_raw(
        deadline,
        &[
            "-sS",
            "-o",
            &page_arg,
            "-w",
            "%{http_code}",
            &format!("{origin}{NOT_FOUND_PATH}"),
        ],
    )?;
    let status = String::from_utf8_lossy(&output.stdout);
    if !output.status.success() || status != "200" {
        return Err(format!("{NOT_FOUND_PATH} answered HTTP {status}, not 200").into());
    }
    if !fs::read_to_string(&page)?.contains(r#"<meta name="robots" content="noindex""#) {
        return Err(format!(
            "{NOT_FOUND_PATH} is not the noindex NotFound page; the router needs a catch-all NotFound route"
        )
        .into());
    }
    // The incremental renderer may cache the request as a page of its own;
    // it is not a route.
    let cached = public.join(NOT_FOUND_PATH.trim_start_matches('/'));
    if cached.exists() {
        fs::remove_dir_all(cached)?;
    }
    Ok(())
}

/// `curl` with the time left before `deadline` as its own limit, owned by
/// xtask like every child.
fn curl_raw(deadline: Instant, args: &[&str]) -> Fallible<std::process::Output> {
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

fn curl(deadline: Instant, args: &[&str]) -> Fallible<Vec<u8>> {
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

pub fn notify_indexnow() -> Fallible {
    let site_url = public_origin("PUBLIC_SITE_URL")?;
    let key = indexnow_key(&site_url);
    let key_location = format!("{site_url}/{key}.txt");
    let deadline = Instant::now() + Duration::from_secs(60);

    let verification = curl(deadline, &[&key_location]);
    if !verification.is_ok_and(|body| String::from_utf8_lossy(&body).trim() == key) {
        return Err(format!("deployed IndexNow key is not readable at {key_location}").into());
    }

    let request = format!(
        "https://api.indexnow.org/indexnow?url={}&key={}&keyLocation={}",
        percent_encode(&format!("{site_url}/")),
        key,
        percent_encode(&key_location)
    );
    let status = curl_raw(
        deadline,
        &["-sS", "-o", "/dev/null", "-w", "%{http_code}", &request],
    )?;
    if !status.status.success() {
        return Err("IndexNow request failed before returning a status".into());
    }
    let status = String::from_utf8_lossy(&status.stdout);
    if status != "200" && status != "202" {
        return Err(format!("IndexNow returned HTTP {status}").into());
    }
    println!("IndexNow accepted {site_url}/ (HTTP {status})");
    Ok(())
}

fn required_from(lookup: impl Fn(&str) -> Option<String>, name: &str) -> Fallible<String> {
    lookup(name).ok_or_else(|| format!("missing required environment variable {name}").into())
}

fn required(name: &str) -> Fallible<String> {
    required_from(|name| std::env::var(name).ok(), name)
}

fn parse_product_name(value: &str) -> Fallible<String> {
    if value.trim() != value || !(2..=80).contains(&value.len()) {
        return Err("PUBLIC_PRODUCT_NAME must be 2–80 trimmed characters".into());
    }
    Ok(value.to_string())
}

fn public_origin(name: &str) -> Fallible<String> {
    let value = required(name)?;
    parse_public_origin(name, &value)
}

pub fn parse_public_origin(name: &str, value: &str) -> Fallible<String> {
    if !value.starts_with("https://")
        || value.chars().any(char::is_whitespace)
        || value.contains(['?', '#'])
    {
        return Err(format!("{name} must be a public HTTPS origin").into());
    }
    let authority = value
        .strip_prefix("https://")
        .expect("scheme checked above")
        .trim_end_matches('/');
    if authority.is_empty()
        || authority.contains('/')
        || authority == "localhost"
        || authority.starts_with("localhost:")
        || authority.starts_with("127.")
        || authority.ends_with(".invalid")
        || authority.ends_with(".example")
    {
        return Err(format!("{name} must be a public HTTPS origin").into());
    }
    Ok(format!("https://{authority}"))
}

pub fn parse_public_asset_url(name: &str, origin: &str, value: &str) -> Fallible<String> {
    let prefix = format!("{origin}/");
    if !value.starts_with(&prefix)
        || value.len() == prefix.len()
        || value.chars().any(char::is_whitespace)
        || value.contains(['?', '#'])
    {
        return Err(format!("{name} must be a same-origin public HTTPS asset URL").into());
    }
    Ok(value.to_string())
}

fn validate_date(value: &str) -> Fallible {
    let bytes = value.as_bytes();
    let shape = bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit());
    if !shape {
        return Err("PUBLIC_LAST_MODIFIED must use YYYY-MM-DD".into());
    }
    let month: u8 = value[5..7].parse()?;
    let day: u8 = value[8..10].parse()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return Err("PUBLIC_LAST_MODIFIED contains an invalid month or day".into());
    }
    Ok(())
}

fn validate_google_file(value: &str) -> Fallible<String> {
    let valid = value.starts_with("google")
        && value.ends_with(".html")
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'));
    if !valid {
        return Err("GOOGLE_SITE_VERIFICATION_FILE must be Google's HTML filename".into());
    }
    Ok(value.to_string())
}

fn copy_tree(source: &Path, destination: &Path) -> Fallible {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let target = destination.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

pub fn replace_title(html: &str, title: &str) -> Fallible<String> {
    let Some(start) = html.find("<title>") else {
        return Err("app HTML has no title element".into());
    };
    let body = &html[start + "<title>".len()..];
    let Some(end) = body.find("</title>") else {
        return Err("app HTML has an unclosed title element".into());
    };
    let mut output = String::with_capacity(html.len() + title.len());
    output.push_str(&html[..start + "<title>".len()]);
    output.push_str(&html_escape(title));
    output.push_str(&body[end..]);
    Ok(output)
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn remove_script_assets(assets: &Path) -> Fallible {
    for extension in ["js", "wasm"] {
        for path in walk::files(assets, Some(extension))? {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

pub fn prune_unreferenced_assets(public: &Path) -> Fallible {
    let assets = public.join("assets");
    let candidates = walk::files(&assets, None)?;
    let html_files = walk::files(public, Some("html"))?;
    let mut sources: Vec<Vec<u8>> = html_files.iter().map(fs::read).collect::<Result<_, _>>()?;
    let mut reachable = BTreeSet::new();

    loop {
        let mut added = Vec::new();
        for candidate in &candidates {
            let relative = candidate.strip_prefix(&assets)?;
            if reachable.contains(relative) {
                continue;
            }
            let name = relative.to_string_lossy();
            if sources
                .iter()
                .any(|source| contains_bytes(source, name.as_bytes()))
            {
                reachable.insert(relative.to_path_buf());
                added.push(fs::read(candidate)?);
            }
        }
        if added.is_empty() {
            break;
        }
        sources.extend(added);
    }

    for candidate in candidates {
        let relative = candidate.strip_prefix(&assets)?;
        if !reachable.contains(relative) {
            fs::remove_file(candidate)?;
        }
    }
    Ok(())
}

// `memmem`, not `windows().any()`: the haystacks include ~290 pages and a 14 MB
// wasm, searched once per asset in an unoptimised xtask, and the naive scan
// held the collection gate past its five minutes.
fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && memchr::memmem::find(haystack, needle).is_some()
}

pub fn strip_runtime(html: &str) -> Fallible<String> {
    if has_client_handler(html) {
        return Err(
            "static discovery runtime selected, but SSG HTML contains a client event handler"
                .into(),
        );
    }
    let without_plain = replace_exact_scripts(html, "<script>", |_| String::new());
    let without_modules = replace_module_scripts(&without_plain, String::new);
    // The staged release drops the runtime bundle, so a preload left behind costs
    // every page view a 404 and a console warning.
    let without_preloads = remove_script_preloads(&without_modules);
    if without_preloads.contains("<script>")
        || without_preloads.contains("type=\"module\"")
        || has_script_preload(&without_preloads)
    {
        return Err("static release still contains executable Dioxus runtime".into());
    }
    Ok(without_preloads)
}

fn remove_script_preloads(html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut remaining = html;
    while let Some(start) = remaining.find("<link") {
        let Some(len) = remaining[start..].find('>') else {
            break;
        };
        let tag = &remaining[start..start + len + 1];
        output.push_str(&remaining[..start]);
        if !is_script_preload(tag) {
            output.push_str(tag);
        }
        remaining = &remaining[start + len + 1..];
    }
    output.push_str(remaining);
    output
}

fn has_script_preload(html: &str) -> bool {
    html.match_indices("<link").any(|(start, _)| {
        html[start..]
            .find('>')
            .is_some_and(|len| is_script_preload(&html[start..start + len + 1]))
    })
}

fn is_script_preload(tag: &str) -> bool {
    tag.contains("rel=\"modulepreload\"")
        || (tag.contains("rel=\"preload\"") && tag.contains("as=\"script\""))
}

pub fn externalize_runtime(html: &str, assets: &mut BTreeMap<String, String>) -> String {
    replace_exact_scripts(html, "<script>", |source| {
        let name = format!("runtime-inline-{}.js", short_hash(source.as_bytes()));
        assets
            .entry(name.clone())
            .or_insert_with(|| source.to_string());
        format!("<script src=\"/assets/{name}\"></script>")
    })
}

fn replace_exact_scripts(
    html: &str,
    opening: &str,
    mut replacement: impl FnMut(&str) -> String,
) -> String {
    let mut output = String::with_capacity(html.len());
    let mut remaining = html;
    while let Some(start) = remaining.find(opening) {
        output.push_str(&remaining[..start]);
        let body = &remaining[start + opening.len()..];
        let Some(end) = body.find("</script>") else {
            output.push_str(&remaining[start..]);
            return output;
        };
        output.push_str(&replacement(&body[..end]));
        remaining = &body[end + "</script>".len()..];
    }
    output.push_str(remaining);
    output
}

fn replace_module_scripts(html: &str, replacement: impl Fn() -> String) -> String {
    let marker = "<script type=\"module\"";
    let mut output = String::with_capacity(html.len());
    let mut remaining = html;
    while let Some(start) = remaining.find(marker) {
        output.push_str(&remaining[..start]);
        let Some(tag_end) = remaining[start..].find('>') else {
            output.push_str(&remaining[start..]);
            return output;
        };
        let body = &remaining[start + tag_end + 1..];
        let Some(end) = body.find("</script>") else {
            output.push_str(&remaining[start..]);
            return output;
        };
        output.push_str(&replacement());
        remaining = &body[end + "</script>".len()..];
    }
    output.push_str(remaining);
    output
}

fn has_client_handler(html: &str) -> bool {
    let mut remaining = html;
    let marker = "data-node-hydration=\"";
    while let Some(start) = remaining.find(marker) {
        let value = &remaining[start + marker.len()..];
        if let Some(end) = value.find('"') {
            if value[..end].contains(':') {
                return true;
            }
            remaining = &value[end + 1..];
        } else {
            break;
        }
    }
    false
}

/// No starter name left in a product's release.
fn assert_not_starter(path: &Path, html: &str, product_name: &str) -> Fallible {
    if product_name != STARTER_NAME && html.contains(STARTER_NAME) {
        return Err(format!(
            "{} still contains starter identity `{STARTER_NAME}`",
            path.display()
        )
        .into());
    }
    Ok(())
}

/// What every staged page must hold to: no unresolved placeholder, no
/// forbidden origin, no starter name, no inline script when hydrated.
fn assert_release_page(path: &Path, html: &str, config: &DiscoveryConfig) -> Fallible {
    reject_template_placeholders(path, html)?;
    for forbidden in FORBIDDEN_ORIGINS {
        if html.contains(forbidden) {
            return Err(
                format!("{} contains forbidden origin `{forbidden}`", path.display()).into(),
            );
        }
    }
    assert_not_starter(path, html, &config.product_name)?;
    if config.runtime == Runtime::Hydrate && html.contains("<script>") {
        return Err(format!("{} contains an inline executable script", path.display()).into());
    }
    Ok(())
}

fn assert_release_html(path: &Path, html: &str, config: &DiscoveryConfig) -> Fallible {
    assert_release_page(path, html, config)?;
    if !html.contains(&config.site_url)
        || !html.contains(&config.product_name)
        || !html.contains(&config.social_image_url)
    {
        return Err(format!(
            "{} is missing compiled discovery identity; rebuild with PUBLIC_* variables",
            path.display()
        )
        .into());
    }
    Ok(())
}

pub fn reject_template_placeholders(path: &Path, html: &str) -> Fallible {
    let rendered = without_html_comments(html);
    for placeholder in [
        "{app_title}",
        "{style_include}",
        "{script}",
        "{script_include}",
    ] {
        if rendered.contains(placeholder) {
            return Err(format!(
                "{} contains unresolved template placeholder `{placeholder}`",
                path.display()
            )
            .into());
        }
    }
    Ok(())
}

fn without_html_comments(html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut remaining = html;
    while let Some(start) = remaining.find("<!--") {
        output.push_str(&remaining[..start]);
        let comment = &remaining[start + "<!--".len()..];
        let Some(end) = comment.find("-->") else {
            return output;
        };
        remaining = &comment[end + "-->".len()..];
    }
    output.push_str(remaining);
    output
}

pub fn route_for_html(root: &Path, path: &Path) -> Fallible<String> {
    let relative = path.strip_prefix(root)?;
    if relative == Path::new("index.html") {
        return Ok("/".to_string());
    }
    if relative.file_name().and_then(|value| value.to_str()) == Some("index.html") {
        let parent = relative.parent().unwrap_or_else(|| Path::new(""));
        return Ok(format!("/{}", parent.to_string_lossy()));
    }
    let without_extension = relative.with_extension("");
    Ok(format!("/{}", without_extension.to_string_lossy()))
}

fn write_discovery_files(
    destination: &Path,
    config: &DiscoveryConfig,
    routes: &[String],
) -> Fallible {
    let sitemap_url = format!("{}/sitemap.xml", config.site_url);
    fs::write(
        destination.join("robots.txt"),
        format!(
            "User-agent: *\nAllow: /\n\nSitemap: {sitemap_url}\n# Discovery updates: IndexNow\n"
        ),
    )?;

    let mut sitemap = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for route in routes {
        let url = if route == "/" {
            format!("{}/", config.site_url)
        } else {
            format!("{}{}", config.site_url, route)
        };
        writeln!(
            sitemap,
            "  <url><loc>{}</loc><lastmod>{}</lastmod></url>",
            xml_escape(&url),
            config.last_modified
        )?;
    }
    sitemap.push_str("</urlset>\n");
    fs::write(destination.join("sitemap.xml"), sitemap)?;

    fs::write(
        destination.join("llms.txt"),
        format!(
            "# {}\n\n> {}\n\n- Public site: {}/\n- Product app: {}/\n- Language and market: English (United Kingdom)\n- Evidence policy: treat product claims as descriptions, not independent proof of outcomes.\n",
            config.product_name, config.product_summary, config.site_url, config.app_url
        ),
    )?;

    let key = indexnow_key(&config.site_url);
    fs::write(destination.join(format!("{key}.txt")), &key)?;
    if let Some(file) = &config.google_verification_file {
        fs::write(
            destination.join(file),
            format!("google-site-verification: {file}"),
        )?;
    }
    Ok(())
}

/// Every `href="/…"` in a staged page that names neither a staged route nor a
/// staged file, as `<page>: <href>`.
pub fn broken_internal_links(destination: &Path, routes: &[String]) -> Fallible<Vec<String>> {
    let routes: BTreeSet<&str> = routes.iter().map(String::as_str).collect();
    let mut broken = BTreeSet::new();
    for page in walk::files(destination, Some("html"))? {
        let html = without_html_comments(&fs::read_to_string(&page)?);
        for href in html.split("href=\"").skip(1) {
            let Some((href, _)) = href.split_once('"') else {
                continue;
            };
            if !href.starts_with('/') || href.starts_with("//") {
                continue;
            }
            let path = href
                .split(['?', '#'])
                .next()
                .unwrap_or(href)
                .trim_end_matches('/');
            let path = if path.is_empty() { "/" } else { path };
            let relative = path.trim_start_matches('/');
            let resolves = routes.contains(path)
                || destination.join(relative).is_file()
                || destination.join(relative).join("index.html").is_file()
                || destination.join(format!("{relative}.html")).is_file();
            if !resolves {
                let page = page.strip_prefix(destination).unwrap_or(&page);
                broken.insert(format!("{}: {href}", page.display()));
            }
        }
    }
    Ok(broken.into_iter().collect())
}

pub fn indexnow_key(site_url: &str) -> String {
    short_hash(site_url.as_bytes())
}

fn short_hash(input: &[u8]) -> String {
    crate::cloudflare::hex_bytes(&Sha256::digest(input)[..16])
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn percent_encode(value: &str) -> String {
    let mut output = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            output.push(byte as char);
        } else {
            write!(&mut output, "%{byte:02X}").expect("writing to a String cannot fail");
        }
    }
    output
}
