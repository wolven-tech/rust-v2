//! Every library sets `doctest = false`, so a doctest written in a doc comment
//! would never run and would read as a passing example. This scan refuses one:
//! put the example in `tests/` or fence it as `text`.

use std::path::{Path, PathBuf};

use xtask::walk;

/// The info-string words rustdoc reads as attributes of a Rust block. A fence
/// whose every word is one of these, or that has no words, is a doctest.
const RUSTDOC_WORDS: &[&str] = &[
    "rust",
    "ignore",
    "no_run",
    "should_panic",
    "compile_fail",
    "test_harness",
    "standalone_crate",
    "edition2015",
    "edition2018",
    "edition2021",
    "edition2024",
];

fn is_doctest(info: &str) -> bool {
    info.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|word| !word.is_empty())
        .all(|word| RUSTDOC_WORDS.contains(&word))
}

/// `(line, info string)` of each doc-comment code fence that opens a doctest.
fn doctests(source: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    let mut open = false;
    for (number, line) in source.lines().enumerate() {
        let trimmed = line.trim_start();
        let Some(doc) = trimmed
            .strip_prefix("///")
            .or_else(|| trimmed.strip_prefix("//!"))
        else {
            continue;
        };
        let Some(info) = doc.trim_start().strip_prefix("```") else {
            continue;
        };
        if !open && is_doctest(info) {
            found.push((number + 1, info.trim().to_string()));
        }
        open = !open;
    }
    found
}

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn no_library_source_carries_a_doctest() {
    let root = workspace();
    let mut offenders = Vec::new();
    for group in ["apps", "crates", "tooling"] {
        for member in std::fs::read_dir(root.join(group)).unwrap() {
            let src = member.unwrap().path().join("src");
            if !src.is_dir() {
                continue;
            }
            for file in walk::files(&src, Some("rs")).unwrap() {
                let source = std::fs::read_to_string(&file).unwrap();
                for (line, info) in doctests(&source) {
                    offenders.push(format!("{}:{line} ```{info}", file.display()));
                }
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "doctests never run here:\n{}",
        offenders.join("\n")
    );
}

#[test]
fn a_bare_or_rust_fence_is_a_doctest_and_a_text_fence_is_not() {
    let source = "/// ```\n/// let x = 1;\n/// ```\n//! ```text\n//! x\n//! ```\n/// ```rust,no_run\n/// ```\n";
    let lines: Vec<usize> = doctests(source).into_iter().map(|(line, _)| line).collect();
    assert_eq!(lines, [1, 7]);
}
