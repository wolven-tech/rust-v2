use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use xtask::discovery::{
    broken_internal_links, indexnow_key, parse_public_asset_url, parse_public_origin,
    prune_unreferenced_assets, route_for_html, validate_date,
};
use xtask::release_html::{
    externalize_runtime, reject_template_placeholders, replace_title, strip_runtime,
};
use xtask::ssg_render::ssr_template;

const STATIC_HTML: &str = r#"<html><head><link rel="preload" as="script" href="/./assets/web-dxhf02a44a94c26288f.js" crossorigin><link rel="modulepreload" href="/assets/main.js"><link rel="preload" as="style" href="/assets/tailwind.css"><link rel="stylesheet" href="/assets/tailwind.css"/><script type="application/ld+json">{}</script></head><body><main>Copy</main><script>window.__hydrate = true;</script><script type="module">import init from '/assets/main.js'; init();</script></body></html>"#;

#[test]
fn static_release_removes_runtime_but_keeps_structured_data() {
    let output = strip_runtime(STATIC_HTML).expect("static HTML should stage");
    assert!(output.contains("application/ld+json"));
    assert!(!output.contains("window.__hydrate"));
    assert!(!output.contains("type=\"module\""));
}

#[test]
fn static_release_removes_preloads_of_the_dropped_runtime_but_keeps_styles() {
    let output = strip_runtime(STATIC_HTML).expect("static HTML should stage");
    assert!(!output.contains("web-dxhf02a44a94c26288f.js"));
    assert!(!output.contains("modulepreload"));
    assert!(output.contains(r#"<link rel="preload" as="style" href="/assets/tailwind.css">"#));
    assert!(output.contains(r#"<link rel="stylesheet" href="/assets/tailwind.css"/>"#));
}

#[test]
fn static_release_rejects_client_handlers() {
    let html = r#"<button data-node-hydration="0,click:1">Buy</button>"#;
    assert!(strip_runtime(html).is_err());
}

#[test]
fn hydrated_release_externalizes_bootstrap_scripts() {
    let mut assets = BTreeMap::new();
    let output = externalize_runtime(STATIC_HTML, &mut assets);
    assert_eq!(assets.len(), 1);
    assert!(output.contains("src=\"/assets/runtime-inline-"));
    assert!(output.contains("type=\"module\""));
    assert!(!output.contains("<script>"));
}

#[test]
fn indexnow_key_is_stable_site_specific_hex() {
    let first = indexnow_key("https://first.example.com");
    assert_eq!(first, indexnow_key("https://first.example.com"));
    assert_ne!(first, indexnow_key("https://second.example.com"));
    assert_eq!(first.len(), 32);
    assert!(first.bytes().all(|byte| byte.is_ascii_hexdigit()));
}

#[test]
fn nested_index_becomes_clean_route() {
    let root = Path::new("/tmp/public");
    assert_eq!(
        route_for_html(root, Path::new("/tmp/public/about/index.html")).unwrap(),
        "/about"
    );
    assert_eq!(
        route_for_html(root, Path::new("/tmp/public/index.html")).unwrap(),
        "/"
    );
}

#[test]
fn public_origin_normalizes_one_trailing_slash_and_rejects_placeholders() {
    assert_eq!(
        parse_public_origin("URL", "https://product.test.com/").unwrap(),
        "https://product.test.com"
    );
    for value in [
        "https://",
        "https:////",
        "http://product.test.com",
        "https://localhost:4401",
        "https://product.example",
        "https://product.test.com/path",
    ] {
        assert!(parse_public_origin("URL", value).is_err(), "{value}");
    }
}

#[test]
fn social_image_must_be_same_origin_public_asset() {
    let origin = "https://product.test.com";
    assert_eq!(
        parse_public_asset_url("IMAGE", origin, "https://product.test.com/og.png").unwrap(),
        "https://product.test.com/og.png"
    );
    for value in [
        "https://elsewhere.test.com/og.png",
        "https://product.test.com/",
        "https://product.test.com/og.png?version=1",
    ] {
        assert!(
            parse_public_asset_url("IMAGE", origin, value).is_err(),
            "{value}"
        );
    }
}

#[test]
fn last_modified_must_be_a_real_calendar_date() {
    validate_date("2028-02-29").unwrap();
    for value in [
        "2026-02-31",
        "2026-04-31",
        "2027-02-29",
        "2026-13-01",
        "2026-1-01",
    ] {
        assert!(validate_date(value).is_err(), "{value}");
    }
}

#[test]
fn app_title_replacement_escapes_product_name() {
    assert_eq!(
        replace_title("<title>old</title>", "A & B").unwrap(),
        "<title>A &amp; B</title>"
    );
}

#[test]
fn template_placeholder_in_comment_is_not_rendered_leak() {
    let html = "<!-- `{script}` is unsupported --><main>Ready</main>";
    reject_template_placeholders(Path::new("index.html"), html).unwrap();
    assert!(
        reject_template_placeholders(Path::new("index.html"), "<main>{script}</main>").is_err()
    );
}

#[test]
fn an_unclosed_comment_fails_the_placeholder_scan_instead_of_hiding_the_rest() {
    let html = "<main>Ready</main><!-- never closed {script}";
    assert!(reject_template_placeholders(Path::new("index.html"), html).is_err());
}

#[test]
fn asset_pruning_keeps_only_transitively_reachable_generation() {
    let root =
        std::env::temp_dir().join(format!("rust-v2-asset-prune-test-{}", std::process::id()));
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    fs::create_dir_all(root.join("assets")).unwrap();
    fs::write(
        root.join("index.html"),
        r#"<script type="module" src="/assets/current.js"></script>"#,
    )
    .unwrap();
    fs::write(
        root.join("assets/current.js"),
        r#"fetch("/assets/current.wasm")"#,
    )
    .unwrap();
    fs::write(root.join("assets/current.wasm"), b"wasm").unwrap();
    fs::write(root.join("assets/stale.js"), b"stale").unwrap();
    fs::write(root.join("assets/stale.wasm"), b"stale").unwrap();

    prune_unreferenced_assets(&root).unwrap();

    assert!(root.join("assets/current.js").is_file());
    assert!(root.join("assets/current.wasm").is_file());
    assert!(!root.join("assets/stale.js").exists());
    assert!(!root.join("assets/stale.wasm").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_internal_link_to_no_staged_route_or_file_is_reported() {
    let root = std::env::temp_dir().join(format!("rust-v2-link-check-test-{}", std::process::id()));
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    fs::create_dir_all(root.join("about")).unwrap();
    fs::create_dir_all(root.join("assets")).unwrap();
    fs::write(root.join("assets/site.css"), "").unwrap();
    fs::write(
        root.join("index.html"),
        r#"<a href="/">home</a><a href="/about/">about</a><a href="/about#team">team</a><link href="/assets/site.css"><a href="https://elsewhere.test/x">out</a><a href="/missing">gone</a><!-- <a href="/commented"> -->"#,
    )
    .unwrap();
    fs::write(
        root.join("about/index.html"),
        r#"<a href="/sitemap.xml?x">map</a>"#,
    )
    .unwrap();

    let broken = broken_internal_links(&root, &["/".to_string(), "/about".to_string()]).unwrap();

    assert_eq!(
        broken,
        ["about/index.html: /sitemap.xml?x", "index.html: /missing"]
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_page_with_an_unclosed_comment_fails_the_link_check_instead_of_hiding_its_links() {
    let root = std::env::temp_dir().join(format!(
        "rust-v2-link-check-unclosed-test-{}",
        std::process::id()
    ));
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("index.html"),
        r#"<a href="/">home</a><!-- unclosed <a href="/missing">gone</a>"#,
    )
    .unwrap();

    let result = broken_internal_links(&root, &["/".to_string()]);

    fs::remove_dir_all(root).unwrap();
    assert!(result.is_err());
}

/// The shape `dx build --ssg` leaves at `public/index.html`: the template with
/// the home page's head tags after the marker and its body inside `#main`.
const RENDERED_HOME: &str = concat!(
    "<!DOCTYPE html><html><head><meta charset=\"UTF-8\" /><title>Home</title>",
    "<link rel=\"preload\" href=\"/assets/web.js\">\n    <!-- page head -->\n  ",
    "<link rel=\"canonical\" href=\"https://example.test/\"/></head>\n  <body>\n    ",
    "<div id=\"main\"><script>window.hydrate_queue=[];</script><header>Home</header>",
    "<script>window.initial_dioxus_hydration_data=\"AA==\";</script></div>\n  ",
    "<script type=\"module\" async src=\"/assets/web.js\"></script>\n  </body>\n</html>\n",
);

#[test]
fn the_fallback_template_drops_the_home_pages_head_tags_and_body() {
    let template = ssr_template(RENDERED_HOME).unwrap();

    assert!(!template.contains("canonical"));
    assert!(!template.contains("<header>"));
    assert!(!template.contains("initial_dioxus_hydration_data"));
    assert!(template.contains("<!-- page head --></head>"));
    assert!(template.contains("<div id=\"main\"></div>"));
    assert!(template.contains("<script type=\"module\" async src=\"/assets/web.js\"></script>"));
    assert!(template.starts_with("<!DOCTYPE html>"));
}

#[test]
fn an_unrendered_template_is_its_own_fallback_template() {
    let template = "<html><head></head><body><div id=\"main\"></div></body></html>";
    assert_eq!(ssr_template(template).unwrap(), template);
}

#[test]
fn a_rendered_page_without_the_head_marker_is_refused() {
    let rendered = RENDERED_HOME.replace("<!-- page head -->", "");
    assert!(ssr_template(&rendered).is_err());
}
