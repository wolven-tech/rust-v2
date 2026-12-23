//! Wrangler configuration and `_headers` for the assets-only Worker profile.
//!
//! Both public surfaces ship as static assets: `web` is SSG HTML with a 404
//! page and no Worker script, `app` is the CSR shell with SPA fallback plus a
//! Worker on `/assets/*` only, because SPA mode alone answers a missing asset
//! with 200 `index.html`. The API stays on its own origin.

use serde_json::Value;
use std::{error::Error, path::Path};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Surface {
    Web,
    App,
}

impl Surface {
    pub fn parse(value: Option<&str>) -> Result<Self, Box<dyn Error>> {
        match value {
            None | Some("web") => Ok(Self::Web),
            Some("app") => Ok(Self::App),
            Some(other) => {
                Err(format!("unknown Cloudflare surface `{other}`: use web or app").into())
            }
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::App => "app",
        }
    }

    pub const fn output(self) -> &'static str {
        match self {
            Self::Web => ".cloudflare-artifacts/web",
            Self::App => ".cloudflare-artifacts/app",
        }
    }

    fn not_found_handling(self) -> &'static str {
        match self {
            Self::Web => "404-page",
            Self::App => "single-page-application",
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct StaticConfig {
    pub directory: String,
    pub surface: Surface,
    /// `main`, relative to the config file; set only for `app`.
    pub worker: Option<String>,
}

/// The one Worker-first path the `app` surface allows.
const APP_WORKER_FIRST: &str = "/assets/*";

/// Parse a Wrangler config by extension: `.jsonc`/`.json` or TOML.
pub fn load_static_config(file_name: &str, text: &str) -> Result<StaticConfig, Box<dyn Error>> {
    let value = if file_name.ends_with(".jsonc") || file_name.ends_with(".json") {
        serde_json::from_str(&strip_jsonc(text)?)?
    } else {
        serde_json::to_value(toml::from_str::<toml::Value>(text)?)?
    };
    validate(&value)
}

/// Remove `//` and `/* */` comments and trailing commas outside strings.
pub fn strip_jsonc(text: &str) -> Result<String, Box<dyn Error>> {
    let mut output = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut in_string = false;
    while let Some(character) = chars.next() {
        if in_string {
            output.push(character);
            if character == '\\' {
                output.extend(chars.next());
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        match (character, chars.peek()) {
            ('"', _) => {
                in_string = true;
                output.push(character);
            }
            ('/', Some('/')) => {
                for next in chars.by_ref() {
                    if next == '\n' {
                        output.push('\n');
                        break;
                    }
                }
            }
            ('/', Some('*')) => {
                chars.next();
                let mut closed = false;
                while let Some(next) = chars.next() {
                    if next == '*' && chars.peek() == Some(&'/') {
                        chars.next();
                        closed = true;
                        break;
                    }
                }
                if !closed {
                    return Err("unclosed comment in Wrangler config".into());
                }
            }
            (']' | '}', _) => {
                let kept = output.trim_end().len();
                if output[..kept].ends_with(',') {
                    output.truncate(kept - 1);
                }
                output.push(character);
            }
            _ => output.push(character),
        }
    }
    if in_string {
        return Err("unterminated string in Wrangler config".into());
    }
    Ok(output)
}

fn validate(config: &Value) -> Result<StaticConfig, Box<dyn Error>> {
    let table = config.as_object().ok_or("invalid Wrangler config")?;
    if table.keys().any(|key| {
        !matches!(
            key.as_str(),
            "$schema"
                | "name"
                | "account_id"
                | "main"
                | "compatibility_date"
                | "workers_dev"
                | "preview_urls"
                | "assets"
                | "observability"
        )
    }) {
        return Err("static config contains unsupported settings".into());
    }
    let name = table
        .get("name")
        .and_then(Value::as_str)
        .ok_or("missing Worker name")?;
    if name.is_empty()
        || name.len() > 63
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        || name.starts_with('-')
        || name.ends_with('-')
        || name.starts_with("replace-with-")
        || table.get("workers_dev").and_then(Value::as_bool) != Some(false)
    {
        return Err("configure a Worker name and disable workers.dev".into());
    }
    if table
        .get("preview_urls")
        .is_some_and(|value| !value.is_boolean())
    {
        return Err("preview_urls must be a boolean".into());
    }
    let date = table
        .get("compatibility_date")
        .and_then(Value::as_str)
        .ok_or("missing compatibility date")?;
    chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|error| error.to_string())?;
    let account_id = table
        .get("account_id")
        .and_then(Value::as_str)
        .ok_or("missing Cloudflare account ID")?;
    if !crate::cloudflare::is_hex(account_id, 32) {
        return Err("invalid Cloudflare account ID".into());
    }
    let invocation_logs = match table.get("observability") {
        None => None,
        Some(observability) => {
            let observability = observability
                .as_object()
                .ok_or("observability must be a table")?;
            let logs = observability
                .get("logs")
                .map(|logs| logs.as_object().ok_or("observability.logs must be a table"))
                .transpose()?;
            if observability
                .keys()
                .any(|key| !matches!(key.as_str(), "enabled" | "head_sampling_rate" | "logs"))
                || observability
                    .get("enabled")
                    .is_some_and(|v| !v.is_boolean())
                || logs.is_some_and(|logs| {
                    logs.keys().any(|key| {
                        !matches!(
                            key.as_str(),
                            "enabled" | "head_sampling_rate" | "invocation_logs"
                        )
                    }) || ["enabled", "invocation_logs"]
                        .iter()
                        .any(|key| logs.get(*key).is_some_and(|v| !v.is_boolean()))
                        || logs
                            .get("head_sampling_rate")
                            .is_some_and(|v| !v.as_f64().is_some_and(|r| (0.0..=1.0).contains(&r)))
                })
            {
                return Err("invalid observability settings".into());
            }
            logs.and_then(|logs| logs.get("invocation_logs"))
                .and_then(Value::as_bool)
        }
    };
    let assets = table
        .get("assets")
        .and_then(Value::as_object)
        .ok_or("missing static assets")?;
    let surface = match assets.get("not_found_handling").and_then(Value::as_str) {
        Some("404-page") => Surface::Web,
        Some("single-page-application") => Surface::App,
        _ => return Err("invalid static asset routing".into()),
    };
    if assets.keys().any(|key| {
        !matches!(
            key.as_str(),
            "directory" | "html_handling" | "not_found_handling" | "binding" | "run_worker_first"
        )
    }) || assets.get("html_handling").and_then(Value::as_str) != Some("drop-trailing-slash")
    {
        return Err("invalid static asset routing".into());
    }
    let worker = match surface {
        Surface::Web => {
            if table.contains_key("main")
                || assets.contains_key("binding")
                || assets.contains_key("run_worker_first")
            {
                return Err(
                    "the web surface is assets-only: remove main, binding and run_worker_first"
                        .into(),
                );
            }
            None
        }
        Surface::App => {
            let main = table
                .get("main")
                .and_then(Value::as_str)
                .filter(|path| path.ends_with(".js"))
                .ok_or("the app surface needs `main`: the /assets/* 404 Worker")?;
            if assets.get("binding").and_then(Value::as_str) != Some("ASSETS")
                || assets.get("run_worker_first") != Some(&serde_json::json!([APP_WORKER_FIRST]))
            {
                return Err(format!(
                    "the app Worker needs binding \"ASSETS\" and run_worker_first [\"{APP_WORKER_FIRST}\"] only"
                )
                .into());
            }
            // Invocation logs persist each request URL, query string included,
            // and request metadata in Workers Logs.
            if invocation_logs != Some(false) {
                return Err(
                    "the app Worker must set observability.logs.invocation_logs = false".into(),
                );
            }
            Some(main.to_string())
        }
    };
    let directory = assets
        .get("directory")
        .and_then(Value::as_str)
        .filter(|path| !path.is_empty())
        .ok_or("missing assets directory")?
        .to_string();
    let mut parts = Path::new(&directory).components().rev();
    let leaf = parts.next().and_then(|part| part.as_os_str().to_str());
    if leaf != Some(surface.name()) {
        return Err(format!(
            "not_found_handling `{}` serves the {} bundle; its directory must end in `{}`",
            surface.not_found_handling(),
            surface.name(),
            surface.name()
        )
        .into());
    }
    Ok(StaticConfig {
        directory,
        surface,
        worker,
    })
}

/// Security headers every response carries. CSP values match
/// `deploy/nginx.static.conf` and `deploy/nginx.spa.conf`; a test keeps them equal.
const SECURITY_HEADERS: &[(&str, &str)] = &[
    ("X-Content-Type-Options", "nosniff"),
    ("Strict-Transport-Security", "max-age=31536000"),
    ("Referrer-Policy", "strict-origin-when-cross-origin"),
    (
        "Permissions-Policy",
        "camera=(), geolocation=(), microphone=()",
    ),
    ("Cross-Origin-Opener-Policy", "same-origin"),
    ("X-Frame-Options", "DENY"),
];

pub const WEB_CSP: &str = "default-src 'self'; script-src 'self' 'unsafe-eval' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'; upgrade-insecure-requests";
pub const APP_CSP: &str = "default-src 'self'; script-src 'self' 'unsafe-eval' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self' https:; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'; upgrade-insecure-requests";

const IMMUTABLE: &str = "public, max-age=31536000, immutable";

/// Cloudflare documents at most 100 rules in a `_headers` file.
const MAX_RULES: usize = 100;

/// Dioxus fingerprints as `name-dxh<hex>.ext`, a 64-bit hash without leading
/// zeros (one asset in sixteen has 15 digits); other bundlers as
/// `name-<16+ hex>.ext`. Mirrors the nginx `immutable` match.
pub fn is_fingerprinted(file_name: &str) -> bool {
    let all_hex = |text: &str| text.bytes().all(|b| b.is_ascii_hexdigit());
    file_name.match_indices('-').any(|(index, _)| {
        index > 0
            && file_name[index + 1..]
                .split_once('.')
                .is_some_and(|(hash, extension)| {
                    !extension.is_empty()
                        && (hash
                            .strip_prefix("dxh")
                            .is_some_and(|hex| (1..=16).contains(&hex.len()) && all_hex(hex))
                            || (hash.len() >= 16 && all_hex(hash)))
                })
    })
}

/// Build `_headers` for a staged bundle. `asset_paths` are bundle-relative
/// paths under `assets/`, with `/` separators.
///
/// Public HTML keeps Cloudflare's default revalidating cache. App responses are
/// `private, no-store` and noindex: every unknown path serves the shell, which
/// may render private state after sign-in. `/assets/*` is immutable, and each
/// unversioned file under it gets a rule detaching that again, so the rule
/// count follows the exceptions rather than the asset count (the template's
/// own site has ~600 assets; Cloudflare accepts 100 rules). A header repeated
/// across matching rules is comma-joined, so each rule detaches the inherited
/// `Cache-Control` before setting its own.
pub fn headers(surface: Surface, asset_paths: &[String]) -> Result<String, Box<dyn Error>> {
    let mut body = String::from("/*\n");
    for (name, value) in SECURITY_HEADERS {
        body.push_str(&format!("  {name}: {value}\n"));
    }
    let csp = match surface {
        Surface::Web => WEB_CSP,
        Surface::App => APP_CSP,
    };
    body.push_str(&format!("  Content-Security-Policy: {csp}\n"));
    if surface == Surface::App {
        body.push_str("  Cache-Control: private, no-store\n");
        body.push_str("  X-Robots-Tag: noindex, nofollow, noarchive\n");
    }
    let mut rules = 1;
    let assets: Vec<&String> = asset_paths
        .iter()
        .filter(|path| path.starts_with("assets/"))
        .collect();
    if !assets.is_empty() {
        rules += 1;
        body.push_str("/assets/*\n");
        if surface == Surface::App {
            body.push_str("  ! Cache-Control\n");
        }
        body.push_str(&format!("  Cache-Control: {IMMUTABLE}\n"));
    }
    let mut unversioned: Vec<&String> = assets
        .into_iter()
        .filter(|path| !path.rsplit('/').next().is_some_and(is_fingerprinted))
        .collect();
    unversioned.sort();
    for path in unversioned {
        if path.contains(['*', ':', ' ', '\n', '!']) {
            return Err(format!("asset path `{path}` cannot be a _headers rule").into());
        }
        rules += 1;
        body.push_str(&format!("/{path}\n  ! Cache-Control\n"));
        if surface == Surface::App {
            body.push_str("  Cache-Control: private, no-store\n");
        }
    }
    if rules > MAX_RULES {
        return Err(
            format!("_headers would need {rules} rules; Cloudflare allows {MAX_RULES}").into(),
        );
    }
    Ok(body)
}

/// Rejects a `_redirects` rewrite (status 200) from a wildcard source.
///
/// In production `_redirects` runs before asset matching, so `/* /index.html
/// 200` answers the JS and wasm bundle with the HTML shell and the app never
/// boots; `wrangler dev` matched assets first and hid it. SPA fallback belongs
/// to `not_found_handling = "single-page-application"`, which runs only on a
/// miss (asset misses included; the app's `/assets/*` Worker 404s those).
pub fn check_redirects(redirects: &str) -> Result<(), Box<dyn Error>> {
    for line in redirects.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.first().is_none_or(|source| source.starts_with('#')) {
            continue;
        }
        // A `:name` placeholder matches a whole segment, so it shadows assets like `*`.
        if fields
            .first()
            .is_some_and(|source| source.contains('*') || source.contains("/:"))
            && fields.get(2) == Some(&"200")
        {
            return Err(format!(
                "_redirects rewrites a wildcard with 200 (`{}`): it shadows real assets; \
                 use assets.not_found_handling = \"single-page-application\"",
                line.trim()
            )
            .into());
        }
    }
    Ok(())
}
