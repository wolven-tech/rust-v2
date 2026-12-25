use std::path::{Path, PathBuf};

use rv2_isa::equivalents::Equivalents;
use rv2_isa::index::{self, Component, Mode};
use rv2_isa::library::{self, Library, Search};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn library() -> Library {
    Library::build(&workspace(), Mode::Strict).expect("the library indexes cleanly")
}

/// A scratch workspace removed on drop, so a failed assertion leaves nothing.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("rv2-isa-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const KNOB: &str =
    "/// A local button.\n#[component]\npub fn Knob(label: String) -> Element { todo!() }\n";

#[test]
fn a_component_re_exported_from_a_private_module_is_keyed_at_the_re_exporting_module() {
    let library = library();
    for (key, path) in [
        (
            "rv2-kit::components::token_readiness_net::TokenReadinessNet",
            "rv2_kit::components::token_readiness_net::TokenReadinessNet",
        ),
        (
            "rv2-kit::agents::transit_route_map::TransitRouteMap",
            "rv2_kit::agents::transit_route_map::TransitRouteMap",
        ),
        (
            "rv2-kit::agents::step_loop_row::StepLoopRow",
            "rv2_kit::agents::step_loop_row::StepLoopRow",
        ),
    ] {
        let component = library
            .component(key)
            .unwrap_or_else(|| panic!("{key} is not indexed"));
        assert_eq!(component.path, path);
        assert_eq!(component.crate_name, "rv2-kit");
        assert_eq!(component.tier, 2);
        assert!(component.root.is_none(), "{key} is its module's root");
    }
}

#[test]
fn parts_brought_in_by_a_private_use_are_not_indexed() {
    let library = library();
    for part in [
        "AnswerGroup",
        "SideItem",
        "StepsPanel",
        "StreamedReply",
        "TeamNode",
    ] {
        let hits: Vec<&str> = library
            .others
            .iter()
            .filter(|c| c.name == part && c.module.contains("delegated_run_chat"))
            .map(|c| c.key.as_str())
            .collect();
        assert!(hits.is_empty(), "{part} reaches no public path: {hits:?}");
    }
    assert!(
        library
            .component("rv2-kit::screens::delegated_run_chat::DelegatedRunChat")
            .is_some()
    );
}

#[test]
fn every_indexed_key_is_unique_and_names_its_crate() {
    let library = library();
    let mut keys: Vec<&str> = library.components().map(|c| c.key.as_str()).collect();
    let all = keys.len();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), all, "a key repeats");
    for c in library.components() {
        assert!(
            c.key.starts_with(&format!("{}::", c.crate_name)),
            "{}",
            c.key
        );
        assert!(
            c.path.starts_with(&c.crate_name.replace('-', "_")),
            "{}",
            c.path
        );
    }
    assert!(library.others.iter().all(|c| !c.in_isa));
    assert!(library.others.iter().any(|c| c.crate_name == "rv2-affect"));
}

#[test]
fn a_part_points_at_its_module_root_and_carries_the_root_gallery_entry() {
    let library = library();
    let dialog = library.component("rv2-affect::dialog::Dialog").unwrap();
    assert!(dialog.root.is_none());
    assert_eq!(dialog.slug.as_deref(), Some("dialog"));
    let alert = library
        .component("rv2-affect::dialog::AlertDialog")
        .unwrap();
    assert_eq!(alert.root.as_deref(), Some("rv2-affect::dialog::Dialog"));
    assert_eq!(
        alert.slug.as_deref(),
        Some("alert-dialog"),
        "its own entry wins"
    );
    let net = library
        .component("rv2-kit::components::token_readiness_net::TokenReadinessNet")
        .unwrap();
    assert!(
        net.spec
            .as_deref()
            .is_some_and(|s| s.starts_with("docs/specs/rv2-kit/"))
    );
    assert!(net.group.is_some() && net.slug.is_some());
}

#[test]
fn every_component_outside_rv2_ui_has_an_intent() {
    let library = library();
    let missing: Vec<&str> = library
        .others
        .iter()
        .filter(|c| c.root.is_none() && c.intent.is_none() && c.slug.is_some())
        .map(|c| c.key.as_str())
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn the_undocumented_ratchet_equals_the_measured_counts() {
    let library = library();
    let problems = library::ratchet_problems(&workspace(), &library);
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn a_ratchet_fails_both_a_rise_and_an_unrecorded_fall() {
    let ratchet = library::parse_ratchet("# comment\nrv2-kit 3\nrv2-affect 2 # trailing\n");
    let counts = |kit: usize, affect: usize| {
        [
            ("rv2-kit".to_string(), kit),
            ("rv2-affect".to_string(), affect),
        ]
        .into_iter()
        .collect()
    };
    assert!(library::judge("x", "f", &counts(3, 2), &ratchet).is_empty());
    assert_eq!(library::judge("x", "f", &counts(4, 2), &ratchet).len(), 1);
    assert_eq!(library::judge("x", "f", &counts(3, 1), &ratchet).len(), 1);
}

fn git(root: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
}

/// A fork whose rv2-kit holds `names`, each without a doc comment.
fn undocumented_kit(fork: &Scratch, names: &[&str]) {
    fork.write("crates/rv2-ui/src/lib.rs", "pub mod widgets;\n");
    fork.write("crates/rv2-ui/src/widgets.rs", KNOB);
    let mods: String = names
        .iter()
        .map(|n| format!("pub mod {};\n", n.to_lowercase()))
        .collect();
    fork.write("crates/rv2-kit/src/lib.rs", &mods);
    for n in names {
        fork.write(
            &format!("crates/rv2-kit/src/{}.rs", n.to_lowercase()),
            &format!("#[component]\npub fn {n}() -> Element {{ todo!() }}\n"),
        );
    }
}

/// Write both ratchet files at today's measured counts.
fn ratchets_at_measured(fork: &Scratch) -> Library {
    let library = Library::build(&fork.0, Mode::Lenient).unwrap();
    let render = |counts: std::collections::BTreeMap<String, usize>| -> String {
        counts.iter().map(|(k, v)| format!("{k} {v}\n")).collect()
    };
    fork.write(
        library::UNDOCUMENTED_RATCHET,
        &render(library.undocumented()),
    );
    fork.write(
        rv2_isa::equivalents::UNMAPPED_RATCHET,
        &render(
            library
                .unmapped()
                .into_iter()
                .map(|(k, v)| (k, v.len()))
                .collect(),
        ),
    );
    library
}

#[test]
fn a_library_ratchet_raised_together_with_its_count_fails_against_the_merge_base() {
    let fork = Scratch::new("ratchet-base");
    undocumented_kit(&fork, &["Alpha"]);
    ratchets_at_measured(&fork);
    git(&fork.0, &["init", "-q", "-b", "main"]);
    git(&fork.0, &["add", "-A"]);
    git(&fork.0, &["commit", "-q", "-m", "start"]);
    git(&fork.0, &["checkout", "-q", "-b", "more"]);
    undocumented_kit(&fork, &["Alpha", "Beta"]);
    let library = ratchets_at_measured(&fork);
    let problems = library::ratchet_problems(&fork.0, &library);
    assert!(
        problems
            .iter()
            .any(|p| p.contains("without a doc comment") && p.contains("merge-base")),
        "{problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|p| p.contains("no equivalents row") && p.contains("merge-base")),
        "{problems:?}"
    );
}

#[test]
fn with_no_base_copy_the_working_tree_ratchet_is_the_limit() {
    let fork = Scratch::new("ratchet-first");
    undocumented_kit(&fork, &["Alpha"]);
    git(&fork.0, &["init", "-q", "-b", "main"]);
    git(&fork.0, &["add", "-A"]);
    git(&fork.0, &["commit", "-q", "-m", "start"]);
    undocumented_kit(&fork, &["Alpha", "Beta"]);
    let library = ratchets_at_measured(&fork);
    let problems = library::ratchet_problems(&fork.0, &library);
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn the_library_json_round_trips() {
    let library = library();
    let again = Library::from_json(
        &library.kit.to_json(),
        &library.to_json(),
        &library.graph.to_json(),
    )
    .unwrap();
    assert_eq!(again, library);
}

#[test]
fn a_lenient_fork_without_the_other_crates_builds() {
    let fork = Scratch::new("lenient");
    fork.write("crates/rv2-ui/src/lib.rs", "pub mod widgets;\n");
    fork.write("crates/rv2-ui/src/widgets.rs", KNOB);
    let library = Library::build(&fork.0, Mode::Lenient).unwrap();
    assert_eq!(library.kit.components.len(), 1);
    assert!(library.others.is_empty());
    assert!(Library::build(&fork.0, Mode::Strict).is_err());
}

#[test]
fn a_fork_with_a_partial_crate_indexes_what_it_has() {
    let fork = Scratch::new("partial");
    fork.write("crates/rv2-ui/src/lib.rs", "pub mod widgets;\n");
    fork.write("crates/rv2-ui/src/widgets.rs", KNOB);
    fork.write(
        "crates/rv2-shadcn/src/lib.rs",
        "pub mod components;\nmod private;\npub use private::Hidden;\n",
    );
    fork.write("crates/rv2-shadcn/src/components.rs", "pub mod button;\n");
    fork.write(
        "crates/rv2-shadcn/src/components/button.rs",
        "mod view;\npub use view::*;\nmod parts;\nuse parts::Inner;\n",
    );
    fork.write(
        "crates/rv2-shadcn/src/components/button/view.rs",
        "/// Press to act. More text.\n#[component]\npub fn Button() -> Element { todo!() }\n\
         #[component]\npub fn ButtonIcon() -> Element { todo!() }\n",
    );
    fork.write(
        "crates/rv2-shadcn/src/components/button/parts.rs",
        "#[component]\npub fn Inner() -> Element { todo!() }\n",
    );
    fork.write(
        "crates/rv2-shadcn/src/private.rs",
        "#[component]\npub fn Hidden() -> Element { todo!() }\n",
    );
    let library = Library::build(&fork.0, Mode::Lenient).unwrap();
    let keys: Vec<&str> = library.others.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "rv2-shadcn::Hidden",
            "rv2-shadcn::components::button::Button",
            "rv2-shadcn::components::button::ButtonIcon",
        ]
    );
    let button = library
        .component("rv2-shadcn::components::button::Button")
        .unwrap();
    assert_eq!(button.intent.as_deref(), Some("Press to act."));
    assert_eq!(button.tier, 3);
    let icon = library
        .component("rv2-shadcn::components::button::ButtonIcon")
        .unwrap();
    assert_eq!(
        icon.root.as_deref(),
        Some("rv2-shadcn::components::button::Button")
    );
}

#[test]
fn sync_refuses_a_root_that_is_not_an_rv2_workspace() {
    let elsewhere = Scratch::new("not-a-workspace");
    elsewhere.write("README.md", "nothing here\n");
    let error = library::sync(&elsewhere.0, true).unwrap_err().to_string();
    assert!(error.contains("crates/rv2-ui/src/lib.rs"), "{error}");
    assert!(!elsewhere.0.join("docs").exists(), "nothing was written");
    assert!(index::sync(&elsewhere.0, false).is_err());
}

#[test]
fn the_committed_library_files_are_what_the_sources_generate() {
    assert_eq!(
        library::sync(&workspace(), false).unwrap(),
        Vec::<String>::new(),
        "run `cargo run -p rv2-isa -- index --write`"
    );
}

fn first_key(library: &Library, query: &str) -> Option<String> {
    library
        .search(query, Search::default())
        .first()
        .map(|h| h.component.key.clone())
}

#[test]
fn the_sparkline_query_still_ranks_rv2_ui_sparkline_first() {
    let library = library();
    assert_eq!(
        first_key(&library, "show a trend").as_deref(),
        Some("rv2-ui::sparkline::Sparkline")
    );
}

fn first_names(library: &Library, query: &str, n: usize) -> Vec<String> {
    library
        .search(query, Search::default())
        .iter()
        .take(n)
        .map(|h| h.component.name.clone())
        .collect()
}

#[test]
fn a_query_that_is_a_root_name_answers_that_root_first() {
    let library = library();
    for (query, name) in [("button", "Button"), ("dialog", "Dialog")] {
        let first = first_names(&library, query, 1);
        assert_eq!(first, [name], "find {query}");
    }
}

#[test]
fn sign_in_finds_a_login_block_in_the_first_three() {
    let library = library();
    let names = first_names(&library, "sign in", 3);
    assert!(names.iter().any(|n| n.starts_with("Login")), "{names:?}");
}

#[test]
fn a_slide_over_query_finds_the_sheet() {
    let library = library();
    let names = first_names(&library, "slide-over panel from the edge", 8);
    assert!(names.iter().any(|n| n == "Sheet"), "{names:?}");
}

#[test]
fn a_row_collapses_into_one_answer_led_by_its_lowest_tier() {
    let library = library();
    let hits = library.search("ask before acting", Search::default());
    let first = &hits[0];
    assert_eq!(
        first.component.crate_name, "rv2-ui",
        "{}",
        first.component.key
    );
    let alternatives: Vec<&str> = first.alternatives.iter().map(|a| a.key.as_str()).collect();
    assert!(
        alternatives.contains(&"rv2-affect::dialog::Dialog"),
        "{alternatives:?}"
    );
    let tiers: Vec<u8> = first.alternatives.iter().map(|a| a.tier).collect();
    assert!(tiers.windows(2).all(|w| w[0] <= w[1]), "{tiers:?}");
    assert!(
        hits.iter()
            .all(|h| h.component.key != "rv2-affect::dialog::Dialog"),
        "a grouped member is not answered again on its own"
    );
    let flat = library.search(
        "ask before acting",
        Search {
            flat: true,
            ..Search::default()
        },
    );
    assert!(flat.iter().all(|h| h.alternatives.is_empty()));
    let row = ["rv2-ui::overlay::Dialog", "rv2-ui::overlay::ConfirmDialog"];
    let leads = |hits: &[library::Hit<'_>]| {
        hits.iter()
            .filter(|h| row.contains(&h.component.key.as_str()))
            .count()
    };
    assert_eq!(leads(&hits), 1, "one answer for the row");
    assert_eq!(leads(&flat), 2, "--flat answers each member");
}

#[test]
fn a_crate_filter_answers_from_that_crate_only() {
    let library = library();
    let hits = library.search(
        "button",
        Search {
            krate: Some("rv2-affect"),
            ..Search::default()
        },
    );
    assert!(!hits.is_empty());
    assert!(hits.iter().all(|h| h.component.crate_name == "rv2-affect"));
    assert!(
        hits.iter()
            .flat_map(|h| &h.alternatives)
            .all(|a| a.crate_name == "rv2-affect")
    );
}

#[test]
fn equal_scores_rank_the_lower_tier_first() {
    let fork = Scratch::new("ties");
    fork.write("crates/rv2-ui/src/lib.rs", "pub mod widgets;\n");
    fork.write("crates/rv2-ui/src/widgets.rs", KNOB);
    let dial = "/// Turn to set a volume.\n#[component]\npub fn Dial() -> Element { todo!() }\n";
    fork.write("crates/rv2-affect/src/lib.rs", "pub mod dial;\n");
    fork.write("crates/rv2-affect/src/dial.rs", dial);
    fork.write("crates/rv2-kit/src/lib.rs", "pub mod dial;\n");
    fork.write("crates/rv2-kit/src/dial.rs", dial);
    let library = Library::build(&fork.0, Mode::Lenient).unwrap();
    let keys: Vec<&str> = library
        .search("volume", Search::default())
        .iter()
        .map(|h| h.component.key.as_str())
        .collect();
    assert_eq!(keys, ["rv2-kit::dial::Dial", "rv2-affect::dial::Dial"]);
}

#[test]
fn show_picks_the_lowest_tier_or_the_named_crate() {
    let library = library();
    assert_eq!(library.pick("Button").unwrap().crate_name, "rv2-ui");
    assert_eq!(
        library.pick("rv2-affect::Button").unwrap().key,
        "rv2-affect::button::Button"
    );
    assert_eq!(
        library
            .pick("rv2-affect::dialog::AlertDialog")
            .unwrap()
            .name,
        "AlertDialog"
    );
    assert!(library.pick("rv2-kit::Button").is_none());
    let usage = library::usage(&library, library.pick("rv2-affect::Button").unwrap());
    assert!(usage.contains("rv2_affect::Rv2Theme"), "{usage}");
    assert!(usage.contains("package = \"rv2-affect\""), "{usage}");
    assert!(usage.contains("/components/button"), "{usage}");
    assert!(
        usage.contains("alternatives: `rv2-ui::primitives::Button`"),
        "{usage}"
    );
    let ui = library::usage(&library, library.pick("Button").unwrap());
    assert!(ui.contains("no theme component"), "{ui}");
    assert!(library::class_rule("rv2-shadcn").is_some());
    assert!(library::theme_for("rv2-shadcn").is_some_and(|t| t.ends_with("ShadcnTheme")));
}

#[test]
fn a_row_that_fills_rv2_ui_uses_the_003_intent() {
    let library = library();
    for row in &library.equivalents {
        if !row.cells[0].is_empty() {
            assert!(
                library.kit.intents.iter().any(|i| i.intent == row.intent),
                "\"{}\" is not a 003 intent",
                row.intent
            );
        }
    }
    assert!(library.equivalents.iter().any(|r| !r.cells[1].is_empty()));
    assert!(library.equivalents.iter().any(|r| !r.cells[3].is_empty()));
}

#[test]
fn the_equivalents_table_refuses_unknown_parts_and_foreign_intents_in_strict() {
    let library = library();
    let all: Vec<&Component> = library.components().collect();
    let table = |row: &str| {
        format!(
            "| intent | rv2-ui | rv2-kit | rv2-shadcn | rv2-affect |\n|---|---|---|---|---|\n{row}\n"
        )
    };
    let parse = |row: &str, mode| Equivalents::parse(&table(row), &all, &library.kit.intents, mode);

    let ok = parse(
        "| Do something | Button | — | — | Button, IconButton |",
        Mode::Strict,
    )
    .unwrap();
    assert_eq!(
        ok[0].cells[3],
        [
            "rv2-affect::button::Button",
            "rv2-affect::icon_button::IconButton"
        ]
    );
    for (row, why) in [
        (
            "| Do something | Buttonx | — | — | — |",
            "no such component",
        ),
        ("| Ask | — | — | — | AlertDialog |", "a part of"),
        ("| Report | — | — | — | Skeleton |", "ambiguous"),
        ("| Press things | Button | — | — | — |", "003"),
    ] {
        let error = parse(row, Mode::Strict).unwrap_err().to_string();
        assert!(error.contains(why), "{row}: {error}");
    }
    let lenient = parse(
        "| Do something | Buttonx, Button | — | — | — |",
        Mode::Lenient,
    )
    .unwrap();
    assert_eq!(lenient[0].cells[0], ["rv2-ui::primitives::Button"]);
}

#[test]
fn every_row_member_lists_the_rest_of_its_row_as_alternatives() {
    let library = library();
    let affect = library.component("rv2-affect::dialog::Dialog").unwrap();
    assert!(
        affect
            .alternatives
            .contains(&"rv2-ui::overlay::Dialog".to_string())
    );
    assert!(!affect.alternatives.contains(&affect.key));
    let unmapped = library.unmapped();
    assert!(
        unmapped["rv2-affect"]
            .iter()
            .all(|c| c.alternatives.is_empty())
    );
}

#[test]
fn find_prints_the_gallery_url_of_each_hit_that_has_one() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_rv2-isa"))
        .args(["find", "login", "screen"])
        .current_dir(workspace())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains("Login01"), "{stdout}");
    assert!(
        stdout.contains("gallery: /components/shadcn-login-01"),
        "{stdout}"
    );
}

#[test]
fn find_names_alternatives_that_share_a_name_by_their_shortest_distinct_key_suffix() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_rv2-isa"))
        .args(["find", "login", "screen"])
        .current_dir(workspace())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.contains("login_01::login_form::LoginForm (rv2-shadcn)"),
        "{stdout}"
    );
    assert!(
        !stdout.contains(", LoginForm (rv2-shadcn)"),
        "a repeated bare name is ambiguous: {stdout}"
    );
    assert!(
        stdout.contains("Login02 (rv2-shadcn)"),
        "a unique name stays bare: {stdout}"
    );
}

fn rv2_isa(args: &[&str]) -> String {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_rv2-isa"))
        .args(args)
        .current_dir(workspace())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn find_tags_a_prebuilt_hit_after_its_crate_and_only_that() {
    let stdout = rv2_isa(&["find", "--flat", "login", "card"]);
    let line = |name: &str| {
        stdout
            .lines()
            .find(|l| l.split_whitespace().next() == Some(name))
            .unwrap_or_else(|| panic!("no {name} line: {stdout}"))
            .to_string()
    };
    assert!(line("Login01").contains("rv2-shadcn prebuilt "), "{stdout}");
    assert!(!line("LoginForm").contains("prebuilt"), "{stdout}");
}

#[test]
fn show_says_whether_a_component_is_prebuilt() {
    assert!(rv2_isa(&["show", "rv2-shadcn::Login01"]).contains("- prebuilt: yes"));
    assert!(
        rv2_isa(&[
            "show",
            "rv2-shadcn::blocks::login_01::login_form::LoginForm"
        ])
        .contains("- prebuilt: no")
    );
}

#[test]
fn a_crate_page_marks_its_prebuilt_entries() {
    let page = library().crate_markdown("rv2-shadcn");
    let meta = |key: &str| {
        page.lines()
            .find(|l| l.starts_with(&format!("`{key}`")))
            .unwrap_or_else(|| panic!("no entry for {key}"))
            .to_string()
    };
    assert!(
        meta("rv2_shadcn::blocks::login_01::Login01").ends_with(" · prebuilt"),
        "{page}"
    );
    assert!(!meta("rv2_shadcn::blocks::login_01::login_form::LoginForm").contains("prebuilt"));
}
