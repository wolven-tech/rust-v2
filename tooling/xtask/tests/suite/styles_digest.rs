//! The Tailwind binary is verified by digest before it runs (ADR 006, S3).

use xtask::styles::{expected_digest, verify_digest};

fn scratch(name: &str, content: &[u8]) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("xtask-digest-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("tailwindcss");
    std::fs::write(&path, content).unwrap();
    path
}

#[test]
fn every_supported_platform_has_a_pinned_digest() {
    for platform in ["macos-arm64", "macos-x64", "linux-arm64", "linux-x64"] {
        let digest =
            expected_digest(platform).unwrap_or_else(|| panic!("{platform} has no digest"));
        assert_eq!(digest.len(), 64, "{platform}");
        assert!(digest.bytes().all(|b| b.is_ascii_hexdigit()), "{platform}");
    }
    assert_eq!(expected_digest("windows-x64"), None);
}

#[test]
fn a_matching_binary_is_kept() {
    // SHA-256 of "abc".
    let path = scratch("match", b"abc");
    verify_digest(
        &path,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    )
    .unwrap();
    assert!(path.is_file());
}

#[test]
fn a_binary_with_the_wrong_digest_is_deleted_and_both_digests_are_named() {
    let path = scratch("mismatch", b"abc");
    let wrong = "0".repeat(64);
    let error = verify_digest(&path, &wrong).unwrap_err().to_string();
    assert!(!path.exists(), "deleted on mismatch");
    assert!(error.contains(&wrong), "{error}");
    assert!(
        error.contains("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        "{error}"
    );
}
