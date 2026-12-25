//! The `sh:` token rule and the allow-list (ADR 006, the scan).

use xtask::shadcn_gates::{has_sh_token, sh_allowed, sh_literals};

#[test]
fn a_prefixed_class_is_a_token() {
    for text in [
        "sh:bg-primary",
        "flex sh:h-9",
        "sh:[&_svg]:size-4",
        "sh:-mt-2",
        "a\tsh:data-[state=open]:flex",
    ] {
        assert!(has_sh_token(text), "{text:?}");
    }
}

#[test]
fn words_ending_in_sh_are_not_tokens() {
    for text in [
        "cash:",
        "hash:abc",
        "flash:x",
        "backslash:y",
        "sh:",
        "sh:Upper",
        "push:now",
    ] {
        assert!(!has_sh_token(text), "{text:?}");
    }
}

#[test]
fn class_attributes_and_cn_calls_are_scanned() {
    let code = r#"
        fn view() -> Element {
            rsx! {
                div { class: "sh:flex gap-2" }
                span { class: "flex" }
            }
        }
        fn more() -> String { cn("sh:h-9", None) }
        fn list() -> String { class_list("p-2 sh:w-full", &x) }
    "#;
    let found = sh_literals(code).unwrap();
    assert_eq!(found, vec!["sh:flex gap-2", "sh:h-9", "p-2 sh:w-full"]);
}

#[test]
fn any_string_literal_holding_a_token_is_found_not_only_a_class_value() {
    let code = r#"
        fn view(x: &str, c: bool) -> Element {
            rsx! {
                div { class: format!("sh:p-2 {x}") }
                span { class: if c { "sh:flex" } else { "" } }
            }
        }
        const NOTE: &str = "sh:h-9";
        fn f() -> String { merge("sh:w-full", &c) }
    "#;
    let found = sh_literals(code).unwrap();
    assert_eq!(found, vec!["sh:p-2 {x}", "sh:flex", "sh:h-9", "sh:w-full"]);
}

#[test]
fn literals_without_a_token_are_not_found() {
    let code = r#"
        const NOTE: &str = "cash: 4";
        fn f() { println!("hash:abc flash:x backslash:y"); let t = "push:now"; }
        fn g() -> Element { rsx! { div { class: "flex gap-2" } } }
    "#;
    assert!(sh_literals(code).unwrap().is_empty());
}

#[test]
fn the_crate_the_index_and_the_scanner_are_allowed() {
    assert!(sh_allowed("crates/rv2-shadcn/src/components/button.rs"));
    assert!(sh_allowed("crates/rv2-shadcn/tests/suite/class.rs"));
    assert!(sh_allowed("tooling/isa/src/index.rs"));
    assert!(sh_allowed("tooling/xtask/src/shadcn_gates.rs"));
    assert!(sh_allowed("tooling/xtask/tests/suite/shadcn_gates.rs"));
    assert!(!sh_allowed("tooling/xtask/src/gates.rs"));
    assert!(!sh_allowed("apps/web/src/main.rs"));
    assert!(!sh_allowed("crates/rv2-gallery/src/shadcn/mod.rs"));
}

#[test]
fn raw_html_in_rv2_shadcn_fails_the_scan() {
    let root = std::env::temp_dir().join(format!("xtask-raw-html-{}", std::process::id()));
    let src = root.join("crates/rv2-shadcn/src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("ok.rs"), "fn view() { let x = 1; }\n").unwrap();
    xtask::shadcn_gates::check_no_raw_html(&root).unwrap();
    std::fs::write(
        src.join("bad.rs"),
        "fn view() -> Element { rsx! { div { dangerous_inner_html: \"<b>x</b>\" } } }\n",
    )
    .unwrap();
    let error = xtask::shadcn_gates::check_no_raw_html(&root)
        .unwrap_err()
        .to_string();
    assert!(error.contains("bad.rs"), "{error}");
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn rv2_shadcn_is_held_to_zero_evals_and_the_wasm_boundary() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert!(xtask::kit_eval::CRATES.contains(&"crates/rv2-shadcn"));
    let ratchet = std::fs::read_to_string(root.join(xtask::kit_eval::RATCHET)).unwrap();
    assert!(
        !ratchet.contains("rv2-shadcn"),
        "rv2-shadcn has no ratchet line"
    );
    let counts = xtask::kit_eval::counts(&root).unwrap();
    assert!(
        counts
            .keys()
            .all(|file| !file.starts_with("crates/rv2-shadcn/")),
        "{counts:?}"
    );
    assert!(xtask::gates::WASM_SAFE.contains(&"rv2-shadcn"));
}

#[test]
fn the_repository_holds_no_sh_token_outside_the_allow_list() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    xtask::shadcn_gates::check_sh_tokens(&root).unwrap();
}
