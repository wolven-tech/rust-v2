use xtask::dockerfile;
use xtask::dockerfile::{build_inputs, copies_context_before_build, reaches_context};

fn repo_file(path: &str) -> String {
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path),
    )
    .unwrap()
}

#[test]
fn the_repository_image_sees_every_member_and_patch_source() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    dockerfile::check(&root).unwrap();
}

#[test]
fn build_inputs_list_members_and_path_patches() {
    let manifest = "[workspace]\nmembers = [\"apps/api\", \"tooling/isa\"]\n\
                    [patch.crates-io]\nbetter-auth = { path = \"vendor/better-auth\" }\n";
    let inputs = build_inputs(manifest).unwrap();
    for expected in [
        "Cargo.lock",
        "apps/api",
        "tooling/isa",
        "vendor/better-auth",
    ] {
        assert!(
            inputs.iter().any(|i| i == expected),
            "{expected} in {inputs:?}"
        );
    }
}

#[test]
fn an_allowlist_without_a_members_directory_excludes_that_member() {
    let ignore = "*\n!apps/\n!Cargo.toml\n";
    assert!(reaches_context(ignore, "apps/api"));
    assert!(reaches_context(ignore, "Cargo.toml"));
    assert!(!reaches_context(ignore, "services/worker"));
}

#[test]
fn a_later_exclusion_wins_over_an_earlier_reinclusion() {
    let ignore = "*\n!vendor/\nvendor/better-auth\n";
    assert!(!reaches_context(ignore, "vendor/better-auth"));
    assert!(reaches_context(
        "*\n!crates/\n**/target/\n",
        "crates/rv2-ui"
    ));
}

#[test]
fn the_context_must_be_copied_before_the_build() {
    assert!(copies_context_before_build(
        "FROM x\nCOPY . .\nRUN cargo build --release\n"
    ));
    assert!(!copies_context_before_build(
        "FROM x\nCOPY Cargo.toml ./\nRUN cargo build --release\nCOPY . .\n"
    ));
    assert!(copies_context_before_build(
        "FROM x\n# before the `cargo build`\nCOPY . .\nRUN --mount=type=cache,target=/t \\\n    cargo build --release\n"
    ));
    assert!(!copies_context_before_build(
        "FROM x\nRUN --mount=type=cache,target=/t \\\n    cargo build --release\nCOPY . .\n"
    ));
}

#[test]
fn the_dockerfile_keeps_no_hand_kept_manifest_list() {
    let dockerfile = repo_file("Dockerfile");
    assert!(
        !dockerfile
            .lines()
            .any(|line| line.starts_with("COPY") && line.contains("/Cargo.toml")),
        "a per-member manifest list drifts from the workspace"
    );
}
