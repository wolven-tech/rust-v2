//! Completes the SSG output by rendering, from the built server, every static
//! route and the not-found page that `dx build --ssg` left out.

use crate::curl::{curl, curl_raw};
use crate::process::Background;
use crate::ssg_template::{canonical_count, page_needs_render};
use crate::{Fallible, process, workspace_root};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

/// The page both static profiles serve for an unknown path. The router's
/// catch-all renders it; staging requests this path, which no real route takes.
const NOT_FOUND_PATH: &str = "/__not-found";
pub const NOT_FOUND_PAGE: &str = "404.html";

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
pub fn complete_ssg(public: &Path) -> Fallible {
    let deadline = Instant::now() + process::step_deadline();
    let server = public
        .parent()
        .ok_or("SSG output has no parent directory")?
        .join("server");
    if !server.is_file() {
        return Err(format!("missing SSG server at {}", server.display()).into());
    }
    let (child, origin) = start_server(&server, public)?;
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
    let missing = routes_to_render(public, &server, &routes)?;
    for route in &missing {
        if page(public, route).is_file() {
            fs::remove_file(page(public, route))?;
        }
    }
    for route in &missing {
        curl(deadline, &["-o", "/dev/null", &format!("{origin}{route}")])?;
    }
    render_not_found(&origin, public, deadline)?;
    drop(child);

    check_rendered(public, routes.len(), &missing)?;
    if !missing.is_empty() {
        println!(
            "rendered {} of {} static routes the SSG pass missed",
            missing.len(),
            routes.len()
        );
    }
    Ok(())
}

fn page(public: &Path, route: &str) -> PathBuf {
    public
        .join(route.trim_start_matches('/'))
        .join("index.html")
}

/// Starts the SSG server on a free port from the clean template, and returns
/// once it listens. The rendered home page is back in place by then.
fn start_server(server: &Path, public: &Path) -> Fallible<(Background, String)> {
    let port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    let home = public.join("index.html");
    let rendered = fs::read_to_string(&home)?;
    fs::write(&home, ssr_template(&rendered)?)?;
    let _restore = RestoreOnDrop(&home, rendered);
    let mut child = Background::spawn(
        Command::new(server)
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
    Ok((child, format!("http://127.0.0.1:{port}")))
}

/// The routes whose page must be rendered again.
///
/// `clear_cache(false)` keeps pages from earlier builds, so a route reset in
/// this pass still has a page, rendered with the old `PUBLIC_*` values. A page
/// older than this server is treated as missing, and so is one without exactly
/// one canonical link: the unrendered template, or a page rendered inside
/// another.
fn routes_to_render<'a>(
    public: &Path,
    server: &Path,
    routes: &'a [String],
) -> Fallible<Vec<&'a String>> {
    let built = fs::metadata(server)?.modified()?;
    Ok(routes
        .iter()
        .filter(|route| {
            let page = page(public, route);
            page_needs_render(
                fs::metadata(&page).and_then(|meta| meta.modified()).ok(),
                built,
                fs::read_to_string(&page).ok().as_deref(),
            )
        })
        .collect())
}

/// Every re-rendered route has a page, linked by bundled asset paths, holding
/// exactly one page.
fn check_rendered(public: &Path, total: usize, rendered: &[&String]) -> Fallible {
    let unrendered: Vec<&str> = rendered
        .iter()
        .filter(|route| !page(public, route).is_file())
        .map(|route| route.as_str())
        .collect();
    if !unrendered.is_empty() {
        return Err(format!(
            "{} of {total} static routes have no page after a second render: {}",
            unrendered.len(),
            unrendered.join(", ")
        )
        .into());
    }
    let root = workspace_root()?;
    let root = root.to_string_lossy();
    for route in rendered {
        let html = fs::read_to_string(page(public, route))?;
        if html.contains(root.as_ref()) {
            return Err(format!("{route} was rendered with source-path asset links").into());
        }
        if canonical_count(&html) != 1 {
            return Err(format!("{route} was rendered inside another page's template").into());
        }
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
