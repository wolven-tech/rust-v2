use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
use xtask::{cloudflare, cloudflare_assets, cloudflare_receipt};

fn validate_toml(config: &str) -> Result<String, Box<dyn std::error::Error>> {
    cloudflare_assets::load_static_config("wrangler.toml", config).map(|config| config.directory)
}

fn routes() -> Vec<String> {
    vec!["/".into(), "/guide".into()]
}

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "rv2-cloudflare-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(path.join("guide")).unwrap();
        fs::write(
            path.join("route-manifest.json"),
            r#"{"origin":"https://product.test","routes":["/","/guide"]}"#,
        )
        .unwrap();
        fs::write(
            path.join("index.html"),
            r#"<head><link rel="canonical" href="https://product.test/"></head>"#,
        )
        .unwrap();
        fs::write(
            path.join("guide/index.html"),
            r#"<head><link href="https://product.test/guide" rel="canonical"></head>"#,
        )
        .unwrap();
        fs::write(path.join("sitemap.xml"), "<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"><url><loc>https://product.test/</loc></url><url><loc>https://product.test/guide</loc></url></urlset>").unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn manifest_canonicals_and_sitemap_must_agree() {
    let fixture = Fixture::new();
    cloudflare::verify_bundle(&fixture.0, &routes()).unwrap();
    fs::write(
        fixture.0.join("guide/index.html"),
        r#"<head><link rel="canonical" href="https://product.test/wrong"></head>"#,
    )
    .unwrap();
    assert!(cloudflare::verify_bundle(&fixture.0, &routes()).is_err());
    fs::write(
        fixture.0.join("guide/index.html"),
        r#"<head><link data-rel="canonical" href="https://product.test/guide"></head>"#,
    )
    .unwrap();
    assert!(cloudflare::verify_bundle(&fixture.0, &routes()).is_err());
    fs::write(
        fixture.0.join("guide/index.html"),
        r#"<head><!-- <link rel="canonical" href="https://product.test/guide"> --></head>"#,
    )
    .unwrap();
    assert!(cloudflare::verify_bundle(&fixture.0, &routes()).is_err());
}

#[test]
fn missing_extra_or_duplicate_sitemap_entries_fail() {
    let fixture = Fixture::new();
    for sitemap in [
        "<loc>https://product.test/</loc>",
        "<loc>https://product.test/</loc><loc>https://product.test/guide</loc><loc>https://product.test/extra</loc>",
        "<loc>https://product.test/</loc><loc>https://product.test/</loc><loc>https://product.test/guide</loc>",
    ] {
        fs::write(
            fixture.0.join("sitemap.xml"),
            format!(
                "<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{sitemap}</urlset>"
            ),
        )
        .unwrap();
        assert!(cloudflare::verify_bundle(&fixture.0, &routes()).is_err());
    }
}

#[test]
fn path_traversal_and_ambiguous_route_files_fail() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("guide.html"), "duplicate").unwrap();
    assert!(cloudflare::verify_bundle(&fixture.0, &routes()).is_err());
    fs::remove_file(fixture.0.join("guide.html")).unwrap();
    fs::write(
        fixture.0.join("route-manifest.json"),
        r#"{"origin":"https://product.test","routes":["/","/../secret"]}"#,
    )
    .unwrap();
    assert!(cloudflare::verify_bundle(&fixture.0, &routes()).is_err());
}

#[test]
fn unlisted_html_is_rejected() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("unexpected.html"), "unexpected").unwrap();
    assert!(cloudflare::verify_bundle(&fixture.0, &routes()).is_err());
}

#[test]
fn an_article_missing_from_both_bundle_and_sitemap_is_still_detected() {
    let fixture = Fixture::new();
    let required = vec!["/".into(), "/guide".into(), "/missing-article".into()];
    assert!(cloudflare::verify_bundle(&fixture.0, &required).is_err());
}

#[test]
fn an_unclosed_comment_in_a_head_fails_verification() {
    let fixture = Fixture::new();
    fs::write(
        fixture.0.join("index.html"),
        r#"<head><link rel="canonical" href="https://product.test/"><!-- never closed</head>"#,
    )
    .unwrap();
    assert!(cloudflare::verify_bundle(&fixture.0, &routes()).is_err());
}

#[cfg(unix)]
#[test]
fn a_symlink_in_the_bundle_fails_the_digest() {
    let fixture = Fixture::new();
    std::os::unix::fs::symlink(fixture.0.join("index.html"), fixture.0.join("alias.html")).unwrap();
    assert!(cloudflare::bundle_digest(&fixture.0).is_err());
}

#[test]
fn empty_directories_do_not_change_the_bundle_digest() {
    let fixture = Fixture::new();
    let original = cloudflare::bundle_digest(&fixture.0).unwrap();
    fs::create_dir_all(fixture.0.join("assets/empty")).unwrap();
    assert_eq!(original, cloudflare::bundle_digest(&fixture.0).unwrap());
}

#[test]
fn bundle_digest_changes_when_content_or_path_changes() {
    let fixture = Fixture::new();
    let original = cloudflare::bundle_digest(&fixture.0).unwrap();
    assert_eq!(original, cloudflare::bundle_digest(&fixture.0).unwrap());
    fs::write(fixture.0.join("new.css"), "body{}").unwrap();
    let added = cloudflare::bundle_digest(&fixture.0).unwrap();
    assert_ne!(original, added);
    fs::rename(fixture.0.join("new.css"), fixture.0.join("renamed.css")).unwrap();
    assert_ne!(added, cloudflare::bundle_digest(&fixture.0).unwrap());
}

#[test]
fn immutable_records_never_overwrite_conflicting_evidence() {
    let fixture = Fixture::new();
    let path = fixture.0.join("receipt.json");
    cloudflare::write_immutable(&path, b"first").unwrap();
    cloudflare::write_immutable(&path, b"first").unwrap();
    assert!(cloudflare::write_immutable(&path, b"different").is_err());
    assert_eq!(fs::read(path).unwrap(), b"first");
}

#[test]
fn example_config_keeps_static_404_and_no_public_worker_endpoint() {
    let config = include_str!("../../../../deploy/cloudflare/wrangler.toml.example");
    assert!(config.contains("workers_dev = false"));
    assert!(config.contains("html_handling = \"drop-trailing-slash\""));
    assert!(config.contains("not_found_handling = \"404-page\""));
    assert!(config.contains("../../.cloudflare-artifacts/web"));
    assert!(!config.contains("single-page-application"));
    assert!(validate_toml(config).is_err());
    let configured = config
        .replace("replace-with-worker-name", "example-static-worker")
        .replace("replace-with-account-id", &"a".repeat(32));
    assert!(validate_toml(&configured.replace(&"a".repeat(32), "bad-account")).is_err());
    assert!(validate_toml(&configured.replace("2025-03-11", "2025-99-11")).is_err());
    assert_eq!(
        validate_toml(&configured).unwrap(),
        "../../.cloudflare-artifacts/web"
    );
    assert!(
        validate_toml(&configured.replace("workers_dev = false", "workers_dev = true")).is_err()
    );
    assert!(
        validate_toml(&configured.replace(
            "not_found_handling = \"404-page\"",
            "not_found_handling = \"single-page-application\""
        ))
        .is_err()
    );
    assert!(validate_toml(&format!("main = \"index.js\"\n{configured}")).is_err());
    assert!(validate_toml(&format!("routes = [\"example.com/*\"]\n{configured}")).is_err());
    assert!(validate_toml("").is_err());
}

#[test]
fn receipt_requires_matching_version_annotation_and_all_active_traffic() {
    let sha = "a".repeat(40);
    let digest = "b".repeat(64);
    let config = "c".repeat(64);
    let version = serde_json::json!({"id":"version-1", "annotations":{"workers/message":format!("rv2 sha={sha} bundle={digest} config={config}")}});
    let deployments = serde_json::json!([
        {"id":"deployment-old","created_on":"2026-01-01T00:00:00Z","versions":[{"version_id":"old","percentage":100}]},
        {"id":"deployment-new","created_on":"2026-01-02T00:00:00Z","versions":[{"version_id":"version-1","percentage":100}]}
    ]);
    assert_eq!(
        cloudflare_receipt::verify_provider(
            &version,
            &deployments,
            "version-1",
            &sha,
            &digest,
            &config
        )
        .unwrap()
        .0,
        "deployment-new"
    );
    assert_eq!(
        cloudflare_receipt::rollback_source(&deployments, "version-1").unwrap(),
        "old"
    );
    assert!(cloudflare_receipt::rollback_source(&deployments, "old").is_err());
    assert!(
        cloudflare_receipt::verify_provider(
            &version,
            &deployments,
            "version-1",
            &"c".repeat(40),
            &digest,
            &config
        )
        .is_err()
    );
    let mut partial = deployments.clone();
    partial[1]["versions"][0]["percentage"] = serde_json::json!(50);
    assert!(
        cloudflare_receipt::verify_provider(
            &version,
            &partial,
            "version-1",
            &sha,
            &digest,
            &config
        )
        .is_err()
    );
    assert!(
        cloudflare_receipt::verify_provider(
            &version,
            &serde_json::json!([]),
            "version-1",
            &sha,
            &digest,
            &config
        )
        .is_err()
    );
    let fractional = serde_json::json!([
        {"id":"later","created_on":"2026-01-02T00:00:00.9Z","versions":[{"version_id":"version-1","percentage":100}]},
        {"id":"earlier","created_on":"2026-01-02T00:00:00Z","versions":[{"version_id":"old","percentage":100}]}
    ]);
    assert_eq!(
        cloudflare_receipt::verify_provider(
            &version,
            &fractional,
            "version-1",
            &sha,
            &digest,
            &config
        )
        .unwrap()
        .0,
        "later"
    );
}

const WEB_JSONC: &str = include_str!("../../../../deploy/cloudflare/wrangler.jsonc.example");
const APP_JSONC: &str = include_str!("../../../../deploy/cloudflare/wrangler.app.jsonc.example");

fn configured(example: &str) -> String {
    example
        .replace("replace-with-worker-name", "example-static-worker")
        .replace("replace-with-account-id", &"a".repeat(32))
}

#[test]
fn jsonc_examples_need_a_real_name_and_account_before_they_validate() {
    use cloudflare_assets::{Surface, load_static_config};
    for example in [WEB_JSONC, APP_JSONC] {
        assert!(load_static_config("wrangler.jsonc", example).is_err());
    }
    let web = load_static_config("wrangler.jsonc", &configured(WEB_JSONC)).unwrap();
    assert_eq!(web.surface, Surface::Web);
    assert_eq!(web.directory, "../../.cloudflare-artifacts/web");
    let app = load_static_config("wrangler.app.jsonc", &configured(APP_JSONC)).unwrap();
    assert_eq!(app.surface, Surface::App);
    assert_eq!(app.directory, "../../.cloudflare-artifacts/app");
    assert_eq!(web.worker, None);
    assert_eq!(app.worker.as_deref(), Some("app-assets-worker.js"));
}

#[test]
fn jsonc_examples_pin_a_date_and_never_expose_workers_dev() {
    for example in [WEB_JSONC, APP_JSONC] {
        assert!(example.contains("\"workers_dev\": false"));
        assert!(example.contains("\"compatibility_date\": \"20"));
        assert!(example.contains("\"observability\": { \"enabled\": true"));
    }
    assert!(APP_JSONC.contains("\"logs\": { \"invocation_logs\": false }"));
    assert!(!WEB_JSONC.contains("run_worker_first"));
    assert!(!WEB_JSONC.contains("\"main\""));
    assert!(APP_JSONC.contains("\"run_worker_first\": [\"/assets/*\"]"));
}

const APP_WORKER: &str = include_str!("../../../../deploy/cloudflare/app-assets-worker.js");

#[test]
fn the_app_worker_turns_an_asset_miss_or_html_into_an_uncached_404() {
    // SPA mode answered /assets/nope.js with 200 text/html on a live deploy.
    assert!(APP_WORKER.contains("env.ASSETS.fetch(request)"));
    assert!(APP_WORKER.contains("response.status === 404 || type.startsWith(\"text/html\")"));
    assert!(APP_WORKER.contains("status: 404"));
    assert!(APP_WORKER.contains("\"cache-control\": \"no-store\""));
}

#[test]
fn a_worker_script_or_worker_first_routing_is_rejected_from_the_assets_profile() {
    use cloudflare_assets::load_static_config;
    let web = configured(WEB_JSONC);
    for (from, to) in [
        (
            "\"workers_dev\"",
            "\"main\": \"src/index.js\", \"workers_dev\"",
        ),
        (
            "\"html_handling\"",
            "\"run_worker_first\": [\"/api/*\"], \"html_handling\"",
        ),
        (
            "\"html_handling\"",
            "\"binding\": \"ASSETS\", \"html_handling\"",
        ),
    ] {
        let changed = web.replacen(from, to, 1);
        assert_ne!(changed, web, "{from}");
        assert!(load_static_config("w.jsonc", &changed).is_err(), "{to}");
    }
    let app = configured(APP_JSONC);
    for (from, to) in [
        ("\"main\": \"app-assets-worker.js\",", ""),
        (
            "\"main\": \"app-assets-worker.js\"",
            "\"main\": \"worker.ts\"",
        ),
        ("\"binding\": \"ASSETS\",", ""),
        ("[\"/assets/*\"]", "[\"/*\"]"),
        ("[\"/assets/*\"]", "[\"/assets/*\", \"/api/*\"]"),
        ("[\"/assets/*\"]", "true"),
        ("\"workers_dev\": false", "\"workers_dev\": true"),
        ("\"preview_urls\": true", "\"preview_urls\": \"yes\""),
        ("\"invocation_logs\": false", "\"invocation_logs\": true"),
        ("\"logs\": { \"invocation_logs\": false }", "\"logs\": {}"),
        (
            "\"logs\": { \"invocation_logs\": false }",
            "\"logs\": { \"invocation_logs\": false, \"persist\": true }",
        ),
        ("\"name\"", "\"routes\": [\"example.com/*\"], \"name\""),
    ] {
        let changed = app.replacen(from, to, 1);
        assert_ne!(changed, app, "{from}");
        assert!(load_static_config("w.jsonc", &changed).is_err(), "{to}");
    }
}

#[test]
fn the_cloudflare_docs_logs_shape_passes_with_invocation_logs_still_required_off() {
    use cloudflare_assets::load_static_config;
    let app = configured(APP_JSONC);
    let logs = "\"logs\": { \"invocation_logs\": false }";
    for accepted in [
        "\"logs\": { \"enabled\": true, \"invocation_logs\": false }",
        "\"logs\": { \"enabled\": false, \"head_sampling_rate\": 0.5, \"invocation_logs\": false }",
        "\"logs\": { \"head_sampling_rate\": 1, \"invocation_logs\": false }",
    ] {
        let changed = app.replacen(logs, accepted, 1);
        assert_ne!(changed, app);
        assert!(
            load_static_config("w.jsonc", &changed).is_ok(),
            "{accepted}"
        );
    }
    for rejected in [
        "\"logs\": { \"enabled\": true, \"invocation_logs\": true }",
        "\"logs\": { \"enabled\": true }",
        "\"logs\": { \"enabled\": \"yes\", \"invocation_logs\": false }",
        "\"logs\": { \"head_sampling_rate\": 1.5, \"invocation_logs\": false }",
        "\"logs\": { \"head_sampling_rate\": \"all\", \"invocation_logs\": false }",
        "\"logs\": { \"enabled\": true, \"invocation_logs\": false, \"destinations\": [] }",
    ] {
        let changed = app.replacen(logs, rejected, 1);
        assert_ne!(changed, app);
        assert!(
            load_static_config("w.jsonc", &changed).is_err(),
            "{rejected}"
        );
    }
}

#[test]
fn not_found_handling_must_match_the_bundle_it_serves() {
    use cloudflare_assets::load_static_config;
    let web_as_spa = configured(WEB_JSONC).replace("\"404-page\"", "\"single-page-application\"");
    assert!(load_static_config("w.jsonc", &web_as_spa).is_err());
    let app_as_404 = configured(APP_JSONC).replace("\"single-page-application\"", "\"404-page\"");
    assert!(load_static_config("w.jsonc", &app_as_404).is_err());
}

#[test]
fn jsonc_comments_and_trailing_commas_go_but_slashes_inside_strings_stay() {
    let stripped = cloudflare_assets::strip_jsonc(
        "{\n  // line\n  \"url\": \"https://x.test/a//b\", /* block */\n  \"list\": [1, 2,],\n  \"q\": \"say \\\"//\\\"\",\n}",
    )
    .unwrap();
    let value: serde_json::Value = serde_json::from_str(&stripped).unwrap();
    assert_eq!(value["url"], "https://x.test/a//b");
    assert_eq!(value["list"], serde_json::json!([1, 2]));
    assert_eq!(value["q"], "say \"//\"");
    assert!(cloudflare_assets::strip_jsonc("{ /* open").is_err());
    assert!(cloudflare_assets::strip_jsonc("{ \"open").is_err());
}

#[test]
fn fingerprint_detection_matches_the_nginx_immutable_rule() {
    use cloudflare_assets::is_fingerprinted;
    assert!(is_fingerprinted("main-dxh0123456789abcdef.css"));
    assert!(is_fingerprinted("policy-rule-table-dxh5da393dc76da483.css"));
    assert!(is_fingerprinted("app_bg-0123456789abcdef01.wasm"));
    assert!(!is_fingerprinted("main-dxh.css"));
    assert!(!is_fingerprinted("main-dxh0123456789abcdef0.css"));
    assert!(!is_fingerprinted("hero-render.png"));
    assert!(!is_fingerprinted("-0123456789abcdef.css"));
    assert!(!is_fingerprinted("main-0123456789abcdef"));
}

#[test]
fn app_headers_keep_every_response_private_except_fingerprinted_assets() {
    use cloudflare_assets::{Surface, headers};
    let paths = vec![
        "index.html".to_string(),
        "assets/app-dxh0123456789abcdef.wasm".to_string(),
        "assets/logo.png".to_string(),
    ];
    let body = headers(Surface::App, &paths).unwrap();
    assert!(body.starts_with("/*\n"));
    assert!(body.contains("  Cache-Control: private, no-store\n"));
    assert!(body.contains("  X-Robots-Tag: noindex, nofollow, noarchive\n"));
    assert!(body.contains(
        "/assets/*\n  ! Cache-Control\n  Cache-Control: public, max-age=31536000, immutable\n"
    ));
    assert!(
        body.contains("/assets/logo.png\n  ! Cache-Control\n  Cache-Control: private, no-store\n")
    );
    assert!(!body.contains("/assets/app-dxh"));
    assert!(!body.contains("/index.html"));
}

#[test]
fn web_headers_leave_public_html_revalidating_and_carry_security_headers() {
    use cloudflare_assets::{Surface, headers};
    let body = headers(
        Surface::Web,
        &[
            "assets/main-dxh0123456789abcdef.css".to_string(),
            "assets/a2ui/hero-288.webp".to_string(),
        ],
    )
    .unwrap();
    assert!(!body.contains("private, no-store"));
    assert!(!body.contains("X-Robots-Tag"));
    assert!(body.contains("/assets/a2ui/hero-288.webp\n  ! Cache-Control\n"));
    for header in [
        "X-Content-Type-Options: nosniff",
        "Strict-Transport-Security: max-age=31536000",
        "X-Frame-Options: DENY",
        "Content-Security-Policy: default-src 'self';",
    ] {
        assert!(body.contains(header), "{header}");
    }
    assert!(body.contains("/assets/*\n  Cache-Control: public, max-age=31536000, immutable\n"));
}

#[test]
fn many_fingerprinted_assets_share_one_rule() {
    use cloudflare_assets::{Surface, headers};
    let paths: Vec<String> = (0..600)
        .map(|index| format!("assets/a{index}-dxh0123456789abcdef.js"))
        .collect();
    let body = headers(Surface::Web, &paths).unwrap();
    assert_eq!(body.lines().filter(|line| line.starts_with('/')).count(), 2);
}

#[test]
fn headers_refuse_more_rules_than_cloudflare_accepts() {
    use cloudflare_assets::{Surface, headers};
    let paths: Vec<String> = (0..99)
        .map(|index| format!("assets/render-{index}.png"))
        .collect();
    assert!(headers(Surface::App, &paths).is_err());
    assert!(headers(Surface::App, &paths[..98]).is_ok());
}

#[test]
fn cloudflare_csp_matches_the_nginx_fallback() {
    let web = include_str!("../../../../deploy/nginx.static.conf");
    let app = include_str!("../../../../deploy/nginx.spa.conf");
    assert!(web.contains(&format!(
        "Content-Security-Policy \"{}\"",
        cloudflare_assets::WEB_CSP
    )));
    assert!(app.contains(&format!(
        "Content-Security-Policy \"{}\"",
        cloudflare_assets::APP_CSP
    )));
}

#[test]
fn surface_names_parse_and_default_to_web() {
    use cloudflare_assets::Surface;
    assert_eq!(Surface::parse(None).unwrap(), Surface::Web);
    assert_eq!(Surface::parse(Some("app")).unwrap(), Surface::App);
    assert!(Surface::parse(Some("api")).is_err());
}

#[test]
fn a_wildcard_rewrite_in_redirects_is_refused_because_it_shadows_real_assets() {
    assert!(cloudflare_assets::check_redirects("/* /index.html 200\n").is_err());
    assert!(cloudflare_assets::check_redirects("/app/*  /app/index.html  200").is_err());
    assert!(cloudflare_assets::check_redirects("/assets/:file /index.html 200\n").is_err());
    assert!(cloudflare_assets::check_redirects("/old/* /new/:splat 301\n").is_ok());
    assert!(cloudflare_assets::check_redirects("/posts/:slug /blog/:slug 301\n").is_ok());
    assert!(cloudflare_assets::check_redirects("/blog /posts 200\n").is_ok());
    assert!(cloudflare_assets::check_redirects("# /* /index.html 200\n\n").is_ok());
}

#[test]
fn staging_fails_on_a_bundle_whose_redirects_rewrite_everything_to_the_shell() {
    let dir = std::env::temp_dir().join(format!(
        "rv2-redirects-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("index.html"), "<!doctype html>").unwrap();
    fs::write(dir.join("_redirects"), "/* /index.html 200\n").unwrap();
    let result = cloudflare::write_headers(&dir, cloudflare_assets::Surface::App);
    fs::remove_dir_all(&dir).unwrap();
    assert!(result.is_err());
}
