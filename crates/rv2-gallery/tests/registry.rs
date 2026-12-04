//! The registry is the site's catalogue, so it must not drift from the kit.
//!
//! Every rv2-kit module has exactly one entry, and every spec in
//! `docs/specs/rv2-kit/` is either a module or listed in `pending-specs.txt`.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use rv2_gallery::affect::slug_of;
use rv2_gallery::registry::{ENTRIES, Source};

const KIT_DIRS: [&str; 6] = [
    "agents",
    "blocks",
    "components",
    "illustrations",
    "motion",
    "screens",
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `(stem, path)` for every `.rs` module in one kit folder, `mod.rs` excluded.
fn kit_modules(dir: &str) -> Vec<(String, PathBuf)> {
    let folder = repo_root().join("crates/rv2-kit/src").join(dir);
    let mut modules: Vec<(String, PathBuf)> = fs::read_dir(&folder)
        .unwrap_or_else(|err| panic!("reading {}: {err}", folder.display()))
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .map(|path| {
            let stem = path
                .file_stem()
                .expect("module file has a stem")
                .to_string_lossy()
                .into_owned();
            (stem, path)
        })
        .collect();
    modules.sort();
    modules
}

fn spec_files(dir: &str) -> Vec<String> {
    let folder = repo_root().join("docs/specs/rv2-kit").join(dir);
    let mut specs: Vec<String> = fs::read_dir(&folder)
        .unwrap_or_else(|err| panic!("reading {}: {err}", folder.display()))
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .map(|path| {
            path.file_name()
                .expect("spec has a name")
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    specs.sort();
    specs
}

fn pending_specs() -> BTreeSet<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("pending-specs.txt");
    fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("reading {}: {err}", path.display()))
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect()
}

#[test]
fn slugs_are_unique() {
    let mut seen = BTreeSet::new();
    for entry in ENTRIES {
        assert!(seen.insert(entry.slug), "duplicate slug {}", entry.slug);
    }
}

#[test]
fn every_kit_module_has_exactly_one_entry() {
    for dir in KIT_DIRS {
        for (stem, _) in kit_modules(dir) {
            let module_path = format!("rv2_kit::{dir}::{stem}");
            let count = ENTRIES
                .iter()
                .filter(|entry| entry.source == Source::Kit && entry.module_path == module_path)
                .count();
            assert_eq!(
                count, 1,
                "{module_path} has {count} registry entries; add one line to registry.rs"
            );
        }
    }
}

#[test]
fn every_kit_entry_names_an_existing_module_and_spec() {
    for entry in ENTRIES.iter().filter(|entry| entry.source == Source::Kit) {
        let module = entry
            .module_path
            .strip_prefix("rv2_kit::")
            .expect("kit entries live under rv2_kit")
            .replace("::", "/");
        let file = repo_root()
            .join("crates/rv2-kit/src")
            .join(format!("{module}.rs"));
        assert!(file.is_file(), "{} is not a file", file.display());

        let spec = entry
            .spec
            .unwrap_or_else(|| panic!("kit entry {} has no spec", entry.slug));
        assert!(
            repo_root().join(spec).is_file(),
            "{}: spec {spec} does not exist",
            entry.slug
        );
    }
}

#[test]
fn every_spec_is_a_module_or_pending() {
    let pending = pending_specs();
    let mut unmatched = Vec::new();
    for dir in KIT_DIRS {
        let modules: BTreeSet<String> =
            kit_modules(dir).into_iter().map(|(stem, _)| stem).collect();
        for spec in spec_files(dir) {
            let stem = spec.trim_end_matches(".md").replace('-', "_");
            let key = format!("{dir}/{spec}");
            let built = modules.contains(&stem);
            if !built && !pending.contains(&key) {
                unmatched.push(key);
            }
        }
    }
    assert!(
        unmatched.is_empty(),
        "specs with no kit module and no line in crates/rv2-gallery/pending-specs.txt: {unmatched:#?}"
    );
}

#[test]
fn pending_specs_still_lack_a_module() {
    for key in pending_specs() {
        let (dir, spec) = key
            .split_once('/')
            .unwrap_or_else(|| panic!("pending entry {key} has no folder"));
        assert!(
            spec_files(dir).iter().any(|file| file == spec),
            "pending entry {key} is not a spec file"
        );
        let stem = spec.trim_end_matches(".md").replace('-', "_");
        let built = kit_modules(dir).iter().any(|(name, _)| *name == stem);
        assert!(
            !built,
            "{key} now has a kit module; remove it from pending-specs.txt"
        );
    }
}

#[test]
fn affect_slugs_follow_their_item_names() {
    for entry in ENTRIES
        .iter()
        .filter(|entry| entry.source == Source::Affect)
    {
        assert_eq!(
            slug_of(entry.name),
            entry.slug,
            "affect entry {} must use its name's slug",
            entry.name
        );
    }
}
