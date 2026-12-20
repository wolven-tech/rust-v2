#![expect(dead_code)]
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
type Fallible = Result<(), Box<dyn std::error::Error>>;
mod discovery {
    pub const DX_OUTPUT: &str = "target/dx/web/release/web/public";
    pub fn stage_cloudflare() -> crate::Fallible {
        Err("not used in this test".into())
    }
}
mod styles {
    pub fn workspace_root() -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
        Err("not used in this test".into())
    }
}
#[path = "../src/cloudflare.rs"]
mod cloudflare;
#[path = "../src/cloudflare_receipt.rs"]
mod cloudflare_receipt;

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
    let config = include_str!("../../../deploy/cloudflare/wrangler.toml.example");
    assert!(config.contains("workers_dev = false"));
    assert!(config.contains("html_handling = \"drop-trailing-slash\""));
    assert!(config.contains("not_found_handling = \"404-page\""));
    assert!(config.contains("../../.cloudflare-artifacts/web"));
    assert!(!config.contains("single-page-application"));
    assert!(cloudflare::validate_static_config(config).is_err());
    let configured = config
        .replace("replace-with-worker-name", "example-static-worker")
        .replace("replace-with-account-id", &"a".repeat(32));
    assert!(
        cloudflare::validate_static_config(&configured.replace(&"a".repeat(32), "bad-account"))
            .is_err()
    );
    assert!(
        cloudflare::validate_static_config(&configured.replace("2025-03-11", "2025-99-11"))
            .is_err()
    );
    assert_eq!(
        cloudflare::validate_static_config(&configured).unwrap(),
        "../../.cloudflare-artifacts/web"
    );
    assert!(
        cloudflare::validate_static_config(
            &configured.replace("workers_dev = false", "workers_dev = true")
        )
        .is_err()
    );
    assert!(
        cloudflare::validate_static_config(&configured.replace(
            "not_found_handling = \"404-page\"",
            "not_found_handling = \"single-page-application\""
        ))
        .is_err()
    );
    assert!(
        cloudflare::validate_static_config(&format!("main = \"index.js\"\n{configured}")).is_err()
    );
    assert!(
        cloudflare::validate_static_config(&format!("routes = [\"example.com/*\"]\n{configured}"))
            .is_err()
    );
    assert!(cloudflare::validate_static_config("").is_err());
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
