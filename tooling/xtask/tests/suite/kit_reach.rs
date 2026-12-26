use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use xtask::kit_reach;
use xtask::kit_scan::scan;

/// A throwaway workspace holding `crates/rv2-kit` and `crates/rv2-affect`.
struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(files: &[(&str, &str)]) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "kit-reach-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        for (path, code) in files {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, code).unwrap();
        }
        Self { root }
    }

    fn report(&self, inputs: &[&str]) -> Result<String, String> {
        let inputs: Vec<String> = inputs.iter().map(|s| s.to_string()).collect();
        kit_reach::report(&self.root, &inputs, None).map_err(|error| error.to_string())
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

const KIT_LIB: &str = "crates/rv2-kit/src/lib.rs";
const AFFECT_LIB: &str = "crates/rv2-affect/src/lib.rs";

fn kit_line<'a>(report: &'a str, file: &str) -> Option<&'a str> {
    report
        .lines()
        .find(|line| line.starts_with(&format!("kit {file} ")))
}

fn field<'a>(line: &'a str, name: &str) -> &'a str {
    line.split_whitespace()
        .find_map(|part| part.strip_prefix(&format!("{name}=")))
        .unwrap_or_else(|| panic!("no {name}= in {line}"))
}

fn evals(code: &str) -> usize {
    scan(code, &BTreeSet::new()).unwrap().evals
}

fn url_sinks(code: &str) -> usize {
    scan(code, &BTreeSet::new()).unwrap().url_sinks
}

#[test]
fn every_eval_form_counts() {
    let code = r#"
        use dioxus::prelude::*;
        fn f() {
            document::eval("a");
            dioxus::document::eval("b");
            document().eval("c");
            let _ = Eval::new(x);
            js_sys::eval("d");
            js_sys::Function::new_no_args("e");
            js_sys::Function::new_with_args("a", "f");
            window.set_timeout_with_str("g");
            window.set_interval_with_str_and_timeout_and_unused_0("h", 5, &arr);
            set_title("t");
        }
    "#;
    assert_eq!(evals(code), 10);
}

#[test]
fn a_bare_eval_counts_when_imported_from_document() {
    let grouped = "use dioxus::document::{eval};\nfn f() { eval(\"x\"); }";
    assert_eq!(evals(grouped), 1);
    let single = "use dioxus::prelude::document::eval;\nfn f() { eval(\"x\"); }";
    assert_eq!(evals(single), 1);
    let renamed = "use dioxus::document::eval as run;\nfn f() { run(\"x\"); }";
    assert_eq!(evals(renamed), 1);
    let glob = "use dioxus::document::*;\nfn f() { eval(\"x\"); }";
    assert_eq!(evals(glob), 1);
    let local = "fn f(eval: Eval) { eval.send(1); }";
    assert_eq!(evals(local), 0);
}

#[test]
fn an_eval_inside_an_rsx_event_handler_counts() {
    let code = r#"
        fn view() -> Element {
            rsx! {
                button {
                    onclick: move |_| {
                        document::eval("document.body.focus()");
                    },
                    "Go"
                }
            }
        }
    "#;
    assert_eq!(evals(code), 1);
}

#[test]
fn an_eval_named_only_in_a_comment_does_not_count() {
    let code = "//! document::eval\n/// Calls document::eval once.\nfn f() {\n    // document::eval(\"x\");\n    /* document::eval(\"y\"); */\n}\n";
    assert_eq!(evals(code), 0);
    assert_eq!(evals("const S: &str = \"document::eval\";"), 0);
}

#[test]
fn the_title_component_counts_and_an_enum_variant_does_not() {
    let counted = r#"fn v() -> Element { rsx! { Title { "Board" } document::Title { "x" } } }"#;
    assert_eq!(evals(counted), 2);
    let variants = r#"
        enum Kind { Title, Body }
        fn f(k: Kind) -> u8 { match k { Kind::Title => 1, Title => 2, _ => 3 } }
    "#;
    assert_eq!(evals(variants), 0);
}

#[test]
fn a_src_bound_through_a_local_variable_counts() {
    let code = r#"fn v(url: String) -> Element { let s = url; rsx! { img { src: s } } }"#;
    assert_eq!(url_sinks(code), 1);
}

#[test]
fn an_interpolated_and_a_quoted_attribute_count_and_a_plain_literal_does_not() {
    let code = r#"fn v() -> Element { rsx! { img { src: "{x}" } a { "href": link } img { src: "/logo.png" } } }"#;
    assert_eq!(url_sinks(code), 2);
}

#[test]
fn shorthand_and_plain_attributes_count_and_component_props_do_not() {
    let code = r#"
        fn v() -> Element {
            rsx! {
                img { src }
                a { href: x, "Open" }
                PanelAction { action }
                CardHeader { action: rsx! {} }
                form { class: "f", action: target }
            }
        }
    "#;
    assert_eq!(url_sinks(code), 3);
}

#[test]
fn every_web_sys_sink_counts() {
    let code = r#"
        fn f(el: Element, img: HtmlImageElement, name: &str) {
            el.set_inner_html("a");
            let _ = el.inner_html();
            el.set_outer_html("b");
            el.insert_adjacent_html("beforeend", "c");
            range.create_contextual_fragment("d");
            let p = DomParser::new();
            p.parse_from_string("e", t);
            img.set_src("a");
            link.set_href("b");
            img.set_srcset("c");
            form.set_action("d");
            button.set_form_action("e");
            el.set_attribute("href", "f");
            el.set_attribute(name, "g");
            el.set_attribute("class", "h");
        }
        fn v() -> Element { rsx! { div { dangerous_inner_html: "{x}" } } }
    "#;
    let found = scan(code, &BTreeSet::new()).unwrap();
    assert_eq!(found.raw_html, 8);
    assert_eq!(found.url_sinks, 7);
}

#[test]
fn a_wasm_bindgen_inline_js_or_module_attribute_counts_as_an_eval() {
    let inline = r#"
        #[wasm_bindgen(inline_js = "export function f() { return 1; }")]
        extern "C" { fn f() -> u32; }
    "#;
    assert_eq!(evals(inline), 1);
    let module = r#"#[wasm_bindgen(module = "/js/helper.js")] extern "C" { fn g(); }"#;
    assert_eq!(evals(module), 1);
    let gated =
        r#"#[cfg_attr(target_arch = "wasm32", wasm_bindgen(inline_js = "x"))] extern "C" {}"#;
    assert_eq!(evals(gated), 1);
    let plain = r#"
        #[wasm_bindgen]
        extern "C" {
            #[wasm_bindgen(method, js_name = animate)]
            fn animate(this: &Element);
        }
    "#;
    assert_eq!(evals(plain), 0, "a binding to a browser API runs no script");
}

#[test]
fn a_script_with_inline_contents_counts_as_an_eval() {
    let bare = r#"fn v() -> Element { rsx! { Script { "console.log(1)" } } }"#;
    assert_eq!(evals(bare), 1);
    let pathed = r#"fn v(code: String) -> Element { rsx! { document::Script { r#type: "module", {code} } } }"#;
    assert_eq!(evals(pathed), 1);
    let sourced = r#"fn v() -> Element { rsx! { document::Script { src: JS } } }"#;
    assert_eq!(
        evals(sourced),
        0,
        "a script loaded by URL is a sink, not inline"
    );
}

#[test]
fn a_json_ld_script_is_a_data_block_not_an_eval() {
    let json_ld = r#"fn v(schema: String) -> Element { rsx! { document::Script { r#type: "application/ld+json", "{schema}" } } }"#;
    assert_eq!(evals(json_ld), 0);
    let computed = r#"fn v(kind: String) -> Element { rsx! { Script { r#type: kind, "go()" } } }"#;
    assert_eq!(evals(computed), 1, "a computed type may be JavaScript");
    let javascript =
        r#"fn v() -> Element { rsx! { Script { r#type: "text/javascript", "go()" } } }"#;
    assert_eq!(evals(javascript), 1);
}

#[test]
fn a_document_component_url_counts_unless_it_is_an_asset_or_plain_literal() {
    let code = r#"
        const KIT_CSS: Asset = asset!("/assets/kit.css");
        fn v(x: String) -> Element {
            rsx! {
                Link { href: "{x}" }
                document::Script { src: x }
                Link { href: "data:text/css,body{}" }
                document::Link { rel: "stylesheet", href: KIT_CSS }
                Stylesheet { href: "/assets/plain.css" }
                other::Link { href: x }
                Link { to: x }
            }
        }
    "#;
    let assets: BTreeSet<String> = ["KIT_CSS".to_string()].into();
    assert_eq!(scan(code, &assets).unwrap().url_sinks, 3);
}

#[test]
fn create_element_for_a_script_or_a_computed_tag_counts_as_an_eval() {
    let code = r#"
        fn f(doc: Document, tag: &str) {
            let _ = doc.create_element("script");
            let _ = doc.create_element(tag);
            let _ = doc.create_element_ns(Some(SVG), "SCRIPT");
            let _ = doc.create_element_ns(Some(SVG), tag);
            let _ = doc.create_element("div");
            let _ = doc.create_element_ns(Some(SVG), "path");
        }
    "#;
    assert_eq!(evals(code), 4);
}

#[test]
fn kit_style_names_are_found_in_literals_and_format_strings() {
    let code = r#"
        /// Sets --kit-doc: in a comment.
        fn v(i: usize, hue: u16) -> Element {
            let hue_style = format!("--kit-srsc-hue: {hue};");
            rsx! { li { style: "--kit-i: {i};" } div { style: "{hue_style}" } }
        }
    "#;
    let found = scan(code, &BTreeSet::new()).unwrap();
    let names: Vec<&str> = found.style_vars.iter().map(String::as_str).collect();
    assert_eq!(names, ["--kit-i", "--kit-srsc-hue"]);
}

#[test]
fn import_forms_are_all_followed() {
    let fixture = Fixture::new(&[
        (KIT_LIB, "mod internal;\npub mod blocks;\npub mod parts;\n"),
        (
            "crates/rv2-kit/src/internal.rs",
            "pub(crate) fn helper() {}\n",
        ),
        (
            "crates/rv2-kit/src/blocks.rs",
            "pub mod board;\npub mod side;\n",
        ),
        (
            "crates/rv2-kit/src/blocks/board.rs",
            "use crate::internal::helper;\nuse super::side::Side;\nuse crate::{\n    parts::one::One,\n    parts::two::{Two, TwoMore},\n};\nuse crate::parts::three::*;\nmod inner {\n    use self::deep::X;\n    mod deep { pub struct X; }\n}\npub fn Board() {}\n",
        ),
        ("crates/rv2-kit/src/blocks/side.rs", "pub struct Side;\n"),
        (
            "crates/rv2-kit/src/parts.rs",
            "pub mod one;\npub mod two;\npub mod three;\n",
        ),
        ("crates/rv2-kit/src/parts/one.rs", "pub struct One;\n"),
        (
            "crates/rv2-kit/src/parts/two.rs",
            "pub struct Two;\npub struct TwoMore;\n",
        ),
        ("crates/rv2-kit/src/parts/three.rs", "pub struct Three;\n"),
        (AFFECT_LIB, ""),
    ]);
    let report = fixture.report(&["rv2_kit::blocks::board::Board"]).unwrap();
    for file in [
        "rv2-kit/src/blocks/board.rs",
        "rv2-kit/src/internal.rs",
        "rv2-kit/src/blocks/side.rs",
        "rv2-kit/src/parts/one.rs",
        "rv2-kit/src/parts/two.rs",
        "rv2-kit/src/parts/three.rs",
    ] {
        assert!(
            kit_line(&report, file).is_some(),
            "{file} missing:\n{report}"
        );
    }
    assert!(
        kit_line(&report, "rv2-kit/src/lib.rs").is_none(),
        "{report}"
    );
}

#[test]
fn a_kit_file_reaches_across_into_affect() {
    let fixture = Fixture::new(&[
        (KIT_LIB, "pub mod board;\n"),
        (
            "crates/rv2-kit/src/board.rs",
            "use rv2_affect::badge::Badge;\npub fn Board() {}\n",
        ),
        (AFFECT_LIB, "mod internal;\npub mod badge;\n"),
        (
            "crates/rv2-affect/src/badge.rs",
            "use crate::internal::sleep;\npub fn Badge() {}\n",
        ),
        (
            "crates/rv2-affect/src/internal.rs",
            "pub async fn sleep() { dioxus::document::eval(\"x\"); }\n",
        ),
    ]);
    let report = fixture.report(&["rv2_kit::board::Board"]).unwrap();
    assert!(
        kit_line(&report, "rv2-affect/src/badge.rs").is_some(),
        "{report}"
    );
    let internal = kit_line(&report, "rv2-affect/src/internal.rs").unwrap();
    assert_eq!(field(internal, "evals"), "1");
}

#[test]
fn a_nested_module_path_reaches_the_submodule_file() {
    let fixture = Fixture::new(&[
        (KIT_LIB, ""),
        (AFFECT_LIB, "pub mod motion;\n"),
        (
            "crates/rv2-affect/src/motion.rs",
            "pub mod number_ticker;\nfn bad() { document::eval(\"x\"); }\n",
        ),
        (
            "crates/rv2-affect/src/motion/number_ticker.rs",
            "pub fn NumberTicker() {}\n",
        ),
    ]);
    let report = fixture
        .report(&["rv2_affect::motion::number_ticker::NumberTicker"])
        .unwrap();
    assert!(
        report.lines().any(|line| line
            == "mount rv2_affect::motion::number_ticker::NumberTicker rv2-affect/src/motion/number_ticker.rs"),
        "{report}"
    );
    assert!(kit_line(&report, "rv2-affect/src/motion/number_ticker.rs").is_some());
    assert!(
        kit_line(&report, "rv2-affect/src/motion.rs").is_none(),
        "{report}"
    );
}

#[test]
fn a_path_that_is_a_module_or_names_none_fails() {
    let fixture = Fixture::new(&[
        (KIT_LIB, ""),
        (AFFECT_LIB, "pub mod motion;\n"),
        (
            "crates/rv2-affect/src/motion.rs",
            "pub mod number_ticker;\n",
        ),
        (
            "crates/rv2-affect/src/motion/number_ticker.rs",
            "pub fn NumberTicker() {}\n",
        ),
    ]);
    assert!(
        fixture
            .report(&["rv2_affect::motion::number_ticker"])
            .is_err()
    );
    assert!(fixture.report(&["rv2_affect::NumberTicker"]).is_err());
    assert!(fixture.report(&["rv2_other::thing::Thing"]).is_err());
}

#[test]
fn a_crate_path_inside_rsx_is_followed() {
    let fixture = Fixture::new(&[
        (KIT_LIB, "pub mod chat;\npub mod parts;\n"),
        (
            "crates/rv2-kit/src/chat.rs",
            "pub fn Chat() -> Element { rsx! { crate::parts::Bubble { text: \"hi\" } } }\n",
        ),
        ("crates/rv2-kit/src/parts.rs", "pub fn Bubble() {}\n"),
        (AFFECT_LIB, ""),
    ]);
    let report = fixture.report(&["rv2_kit::chat::Chat"]).unwrap();
    assert!(
        kit_line(&report, "rv2-kit/src/parts.rs").is_some(),
        "{report}"
    );
}

#[test]
fn an_href_naming_an_asset_const_from_another_file_is_skipped() {
    let fixture = Fixture::new(&[
        (KIT_LIB, "mod internal;\npub mod page;\n"),
        (
            "crates/rv2-kit/src/internal.rs",
            "pub(crate) const KIT_CSS: Asset = asset!(\"/assets/kit.css\");\npub(crate) const PLAIN: &str = \"/x\";\n",
        ),
        (
            "crates/rv2-kit/src/page.rs",
            "use crate::internal::{KIT_CSS, PLAIN};\nconst CSS: Asset = asset!(\"/assets/page.css\");\nconst LOGO: Asset = asset!(\"/assets/logo.svg\");\npub fn Page() -> Element { rsx! { link { href: KIT_CSS } link { href: PLAIN } } }\n",
        ),
        (AFFECT_LIB, ""),
    ]);
    let report = fixture.report(&["rv2_kit::page::Page"]).unwrap();
    let page = kit_line(&report, "rv2-kit/src/page.rs").unwrap();
    assert_eq!(field(page, "url_sinks"), "1");
    assert_eq!(field(page, "sheets"), "/assets/page.css");
    assert_eq!(field(page, "style_vars"), "-");
    let internal = kit_line(&report, "rv2-kit/src/internal.rs").unwrap();
    assert_eq!(field(internal, "sheets"), "/assets/kit.css");
}

#[test]
fn islands_supply_their_own_paths_and_lines() {
    let fixture = Fixture::new(&[
        (KIT_LIB, "pub mod board;\n"),
        ("crates/rv2-kit/src/board.rs", "pub fn Board() {}\n"),
        (AFFECT_LIB, "pub mod card;\n"),
        ("crates/rv2-affect/src/card.rs", "pub fn Card() {}\n"),
        (
            "islands/src/main.rs",
            "use rv2_kit::board::Board;\nuse rv2_affect::{card::Card};\nfn main() { document::eval(\"x\"); }\n",
        ),
        (
            "islands/src/bin/pages.rs",
            "fn v() -> Element { rsx! { img { src: \"{u}\" } } }\n",
        ),
    ]);
    let report = kit_reach::report(&fixture.root, &[], Some(&fixture.path("islands/src"))).unwrap();
    assert!(
        report.contains("mount rv2_kit::board::Board rv2-kit/src/board.rs"),
        "{report}"
    );
    assert!(
        report.contains("mount rv2_affect::card::Card rv2-affect/src/card.rs"),
        "{report}"
    );
    assert!(
        report.contains("island main.rs evals=1 url_sinks=0"),
        "{report}"
    );
    assert!(
        report.contains("island bin/pages.rs evals=0 url_sinks=1"),
        "{report}"
    );
}

#[test]
fn the_real_kit_reports_the_board() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let inputs = vec!["rv2_kit::blocks::kanban_task_board::KanbanTaskBoard".to_string()];
    let report = kit_reach::report(&root, &inputs, None).unwrap();
    assert!(report.starts_with(
        "mount rv2_kit::blocks::kanban_task_board::KanbanTaskBoard rv2-kit/src/blocks/kanban_task_board.rs\n"
    ));
    assert!(kit_line(&report, "rv2-kit/src/internal.rs").is_some());
    assert!(
        kit_line(&report, "rv2-affect/src/badge.rs").is_some(),
        "{report}"
    );
    let board = kit_line(&report, "rv2-kit/src/blocks/kanban_task_board.rs").unwrap();
    assert!(field(board, "style_vars").contains("--kit-i"), "{board}");
}

/// The components that render read-only on a strict page reach no eval, and
/// write a URL only through the image fields named here.
#[test]
fn the_read_only_components_reach_no_eval() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let inputs: Vec<String> = [
        "rv2_kit::blocks::kanban_task_board::KanbanTaskBoard",
        "rv2_kit::screens::automation_canvas::AutomationCanvas",
        "rv2_kit::components::automation_flow_editor::AutomationFlowEditor",
        "rv2_kit::screens::agent_task_board::AgentTaskBoard",
        "rv2_kit::screens::agent_roster::AgentRoster",
        "rv2_kit::agents::single_run_status_card::SingleRunStatusCard",
    ]
    .map(str::to_string)
    .to_vec();
    let report = kit_reach::report(&root, &inputs, None).unwrap();
    for line in report.lines().filter(|line| line.starts_with("kit ")) {
        assert_eq!(field(line, "evals"), "0", "{line}");
        assert_eq!(field(line, "raw_html"), "0", "{line}");
        let file = line.split_whitespace().nth(1).unwrap();
        let sinks = match file {
            "rv2-kit/src/agents/single_run_status_card.rs" => "2",
            "rv2-kit/src/agents/step_progress_list.rs" => "1",
            _ => "0",
        };
        assert_eq!(field(line, "url_sinks"), sinks, "{line}");
    }
    assert!(
        kit_line(&report, "rv2-kit/src/components/agent_context_map.rs").is_none(),
        "{report}"
    );
}
