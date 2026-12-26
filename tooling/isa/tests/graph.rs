use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use rv2_isa::graph;
use rv2_isa::index::Mode;
use rv2_isa::library::Library;

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn library() -> Library {
    Library::build(&workspace(), Mode::Strict).expect("the library indexes cleanly")
}

fn has(library: &Library, kind: &str, from: &str, to: &str) -> bool {
    library
        .graph
        .edges
        .iter()
        .any(|e| e.kind == kind && e.from == from && e.to == to)
}

/// The UI crates `krate` depends on, read from its manifest.
fn ui_dependencies(krate: &str) -> BTreeSet<String> {
    let manifest =
        std::fs::read_to_string(workspace().join("crates").join(krate).join("Cargo.toml")).unwrap();
    ["rv2-ui", "rv2-kit", "rv2-shadcn", "rv2-affect"]
        .into_iter()
        .filter(|dep| {
            manifest
                .lines()
                .any(|l| l.starts_with(&format!("{dep} ")) || l.starts_with(&format!("{dep}.")))
        })
        .map(str::to_string)
        .collect()
}

/// The names ADR 006 counts: carried by more than one component of
/// rv2-ui, rv2-kit and rv2-affect, twelve across crates plus `Kbd`, which
/// rv2-affect defines twice. Each is a bare name the resolver must not guess.
#[test]
fn thirteen_names_are_carried_by_more_than_one_component() {
    let library = library();
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for c in library
        .components()
        .filter(|c| c.crate_name != "rv2-shadcn")
    {
        *count.entry(c.name.as_str()).or_default() += 1;
    }
    let repeated: Vec<&str> = count
        .iter()
        .filter(|(_, n)| **n > 1)
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(repeated.len(), 13, "{repeated:?}");
}

#[test]
fn composes_never_crosses_into_a_crate_its_source_does_not_depend_on() {
    let library = library();
    let crate_of: BTreeMap<&str, &str> = library
        .components()
        .map(|c| (c.key.as_str(), c.crate_name.as_str()))
        .collect();
    let mut names: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for c in library.components() {
        names
            .entry(c.name.as_str())
            .or_default()
            .insert(c.crate_name.as_str());
    }
    let mut checked = 0;
    for edge in library.graph.edges.iter().filter(|e| e.kind == "composes") {
        let from = crate_of[edge.from.as_str()];
        let to = crate_of[edge.to.as_str()];
        if from != to {
            assert!(
                ui_dependencies(from).contains(to),
                "{} → {}: {from} does not depend on {to}",
                edge.from,
                edge.to
            );
        }
        let name = edge.to.rsplit("::").next().unwrap();
        if names[name].len() > 1 {
            checked += 1;
        }
    }
    assert!(checked > 0, "no composes edge reaches a colliding name");
}

#[test]
fn a_name_resolves_through_the_files_use_items_first() {
    let library = library();
    let net = "rv2-kit::components::token_readiness_net::TokenReadinessNet";
    assert!(has(&library, "composes", net, "rv2-affect::button::Button"));
    assert!(has(
        &library,
        "composes",
        net,
        "rv2-affect::popover::Popover"
    ));
    assert!(!has(
        &library,
        "composes",
        net,
        "rv2-ui::primitives::Button"
    ));
}

#[test]
fn a_bare_name_two_modules_share_is_dropped_unless_imported() {
    let fork = std::env::temp_dir().join(format!("rv2-isa-graph-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&fork);
    let write = |path: &str, text: &str| {
        let path = fork.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    let widget = "#[component]\npub fn Widget() -> Element { todo!() }\n";
    write("crates/rv2-ui/src/lib.rs", "pub mod knob;\n");
    write(
        "crates/rv2-ui/src/knob.rs",
        "#[component]\npub fn Knob() -> Element { todo!() }\n",
    );
    write(
        "crates/rv2-kit/src/lib.rs",
        "pub mod a;\npub mod b;\npub mod bare;\npub mod imported;\n",
    );
    write("crates/rv2-kit/src/a.rs", widget);
    write("crates/rv2-kit/src/b.rs", widget);
    write(
        "crates/rv2-kit/src/bare.rs",
        "#[component]\npub fn Bare() -> Element { rsx! { Widget {} Knob {} } }\n",
    );
    write(
        "crates/rv2-kit/src/imported.rs",
        "use crate::b::Widget;\n#[component]\npub fn Imported() -> Element { rsx! { Widget {} } }\n",
    );
    let library = Library::build(&fork, Mode::Lenient).unwrap();
    let _ = std::fs::remove_dir_all(&fork);
    let composes: Vec<(&str, &str)> = library
        .graph
        .edges
        .iter()
        .filter(|e| e.kind == "composes")
        .map(|e| (e.from.as_str(), e.to.as_str()))
        .collect();
    assert_eq!(
        composes,
        [("rv2-kit::imported::Imported", "rv2-kit::b::Widget")],
        "Bare's Widget is ambiguous and its Knob is not imported"
    );
}

#[test]
fn a_part_points_at_its_root_and_a_shared_row_links_alternatives() {
    let library = library();
    assert!(has(
        &library,
        "part_of",
        "rv2-affect::dialog::AlertDialog",
        "rv2-affect::dialog::Dialog"
    ));
    let (a, b) = ("rv2-affect::dialog::Dialog", "rv2-ui::overlay::Dialog");
    assert!(has(&library, "alternative_to", a, b) || has(&library, "alternative_to", b, a));
    assert!(has(&library, "implements", b, "intent:Ask before acting"));
    assert!(has(&library, "in_crate", a, "crate:rv2-affect"));
    let net = "rv2-kit::components::token_readiness_net::TokenReadinessNet";
    assert!(
        library
            .graph
            .edges
            .iter()
            .any(|e| e.kind == "specified_by" && e.from == net)
    );
    let related = graph::related(&library, "rv2-affect::dialog::Dialog");
    let parts = &related.iter().find(|(k, _)| *k == "parts").unwrap().1;
    assert!(
        parts.contains(&"rv2-affect::dialog::AlertDialog"),
        "{parts:?}"
    );
}

#[test]
fn every_edge_joins_two_nodes() {
    let library = library();
    let ids: BTreeSet<&str> = library.graph.nodes.iter().map(|n| n.id.as_str()).collect();
    for e in &library.graph.edges {
        assert!(
            ids.contains(e.from.as_str()) && ids.contains(e.to.as_str()),
            "{e:?}"
        );
    }
}

#[test]
fn related_reads_the_embedded_graph_outside_a_workspace() {
    let elsewhere = std::env::temp_dir().join(format!("rv2-isa-related-{}", std::process::id()));
    std::fs::create_dir_all(&elsewhere).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_rv2-isa"))
        .args(["related", "TokenReadinessNet"])
        .current_dir(&elsewhere)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&elsewhere);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(stderr.contains("embedded"), "{stderr}");
    assert!(stdout.contains("composes:"), "{stdout}");
    assert!(stdout.contains("rv2-affect::button::Button"), "{stdout}");
}
