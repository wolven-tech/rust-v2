use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

use rv2_isa::compose::{self, AppPages};
use rv2_isa::library::Library;
use rv2_isa::ratchet::{self, RATCHET};
use rv2_isa::repo::Identity;
use rv2_isa::screens::{self, SCREENS};
use rv2_isa::tree::Fs;

const BLOCK: &str = "rv2-kit::blocks::client_workspace::ClientWorkspace";
const BLOCK_PATH: &str = "rv2_kit::blocks::client_workspace::ClientWorkspace";
const OTHER_BLOCK: &str = "rv2-kit::blocks::chart_answer_chat::ChartAnswerChat";
const COMPONENT: &str = "rv2-kit::components::absence_digest::AbsenceDigest";
const FOUNDATION_V3: &str =
    "[foundation]\ncommit = \"0123456789abcdef0123456789abcdef01234567\"\ncontract_version = 3\n";

fn library() -> &'static Library {
    static LIBRARY: OnceLock<Library> = OnceLock::new();
    LIBRARY.get_or_init(|| rv2_isa::embedded().expect("the embedded index parses"))
}

struct Scratch(PathBuf);

impl Scratch {
    /// apps/web with `/` mounting the block and `/:..segments` waived.
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("rv2-screens-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let s = Self(root);
        s.write("Cargo.toml", "[workspace]\nmembers = [\"apps/*\"]\n")
            .write(
                "apps/web/Cargo.toml",
                "[package]\nname = \"web\"\n\n[dependencies]\ndioxus = \"0.7\"\n",
            )
            .write(
                "apps/web/src/main.rs",
                &format!(
                    "use dioxus::prelude::*;\n#[derive(Clone, Debug, PartialEq, Routable)]\nenum Route {{\n    \
                     #[route(\"/\")]\n    Home {{}},\n    // isa-compose-ok: not-found the fallback\n    \
                     #[route(\"/:..segments\")]\n    NotFound {{ segments: Vec<String> }},\n}}\n\
                     #[component]\nfn Home() -> Element {{ rsx! {{ {BLOCK_PATH} {{}} }} }}\n\
                     #[component]\nfn NotFound(segments: Vec<String>) -> Element {{ rsx! {{ p {{}} }} }}\n\
                     fn main() {{ dioxus::launch(App); }}\n"
                ),
            );
        s
    }

    fn write(&self, path: &str, text: &str) -> &Self {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
        self
    }

    fn screens(&self, rows: &[&str]) -> &Self {
        let mut text = String::from(
            "# Screens\n\n| Surface | Route | Customer job | Index keys | Approved |\n| --- | --- | --- | --- | --- |\n",
        );
        for row in rows {
            text.push_str(row);
            text.push('\n');
        }
        self.write(SCREENS, &text)
    }

    fn apps(&self) -> Vec<AppPages> {
        compose::analyse(&Fs::new(&self.0), library()).unwrap()
    }

    fn rows(&self) -> Vec<screens::Row> {
        screens::rows(&std::fs::read_to_string(self.0.join(SCREENS)).unwrap()).unwrap()
    }

    fn row_findings(&self) -> Vec<String> {
        screens::check_rows(&self.rows(), library(), &["web".to_string()])
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    fn full_findings(&self) -> Vec<String> {
        let rows = self.rows();
        let apps = self.apps();
        let mut out = screens::check_rows(&rows, library(), &["web".to_string()]);
        out.extend(screens::check_routes(&rows, &apps));
        out.extend(screens::check_agreement(
            &rows,
            library(),
            &apps,
            &BTreeMap::new(),
        ));
        out.iter().map(ToString::to_string).collect()
    }

    fn git(&self, args: &[&str]) {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.0)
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

    fn commit_fork(&self) {
        self.write("foundation.toml", FOUNDATION_V3)
            .write(RATCHET, &ratchet::render(&[]));
        self.git(&["init", "-q", "-b", "main"]);
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", "start"]);
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn row(surface: &str, route: &str, keys: &str) -> String {
    format!("| {surface} | `{route}` | a job | {keys} | no |")
}

#[test]
fn rows_are_read_from_the_table_with_an_index_keys_column() {
    let s = Scratch::new("parse");
    s.screens(&[&row("web", "/", &format!("`{BLOCK}`, `{COMPONENT}`"))]);
    let rows = s.rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].surface.as_str(), rows[0].route.as_str()),
        ("web", "/")
    );
    assert_eq!(rows[0].keys, [BLOCK, COMPONENT]);
    assert!(screens::rows("| Surface | Route | Kit components (ISA names) |\n").is_err());
}

#[test]
fn a_row_whose_keys_and_code_agree_passes_every_rule() {
    let s = Scratch::new("agree");
    s.screens(&[
        &row("web", "/", &format!("`{BLOCK}`")),
        &row("web", "/:..segments", "waived: not-found"),
        &row("iOS", "Review", &format!("`{OTHER_BLOCK}`")),
    ]);
    assert!(s.full_findings().is_empty(), "{:?}", s.full_findings());
}

#[test]
fn every_key_must_resolve_and_a_bare_name_resolves_too() {
    let s = Scratch::new("resolve");
    s.screens(&[&row(
        "web",
        "/",
        &format!("`ClientWorkspace`, `{BLOCK}`, `NoSuchThing`"),
    )]);
    let found = s.row_findings();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("`NoSuchThing` resolves to no Library component"));
}

#[test]
fn a_row_needs_a_prebuilt_key_or_exactly_a_known_waiver() {
    let s = Scratch::new("prebuilt");
    s.screens(&[
        &row("web", "/", &format!("`{COMPONENT}`")),
        &row("web", "/:..segments", "waived: marketing"),
        &row("web", "/x", "waived: not-found, `ClientWorkspace`"),
    ]);
    let found = s.row_findings();
    assert!(found[0].contains("carries no prebuilt"), "{found:?}");
    assert!(
        found[1].contains("unknown waiver kind `marketing`"),
        "{found:?}"
    );
    assert!(
        found
            .iter()
            .any(|f| f.contains("waived: not-found") && f.contains("resolves to no")),
        "{found:?}"
    );
}

#[test]
fn the_surface_is_an_app_directory_or_ios_or_android() {
    let s = Scratch::new("surface");
    s.screens(&[
        &row("Android", "Home", &format!("`{BLOCK}`")),
        &row("marketing", "/", &format!("`{BLOCK}`")),
    ]);
    let found = s.row_findings();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("surface `marketing` is neither"),
        "{found:?}"
    );
}

#[test]
fn plan_mode_skips_route_existence_and_the_full_check_does_not() {
    let s = Scratch::new("plan");
    s.screens(&[
        &row("web", "/", &format!("`{BLOCK}`")),
        &row("web", "/pricing", &format!("`{OTHER_BLOCK}`")),
    ]);
    assert!(s.row_findings().is_empty(), "plan: {:?}", s.row_findings());
    let full = s.full_findings();
    assert!(
        full.iter().any(|f| f.contains("has no route `/pricing`")),
        "{full:?}"
    );
}

#[test]
fn every_page_that_is_not_waived_needs_a_row() {
    let s = Scratch::new("coverage");
    s.screens(&[&row("web", "/:..segments", "waived: not-found")]);
    let full = s.full_findings();
    assert_eq!(full.len(), 1, "{full:?}");
    assert!(
        full[0].starts_with("apps/web / (Home): has no row in docs/design/SCREENS.md"),
        "{full:?}"
    );
}

#[test]
fn a_row_naming_a_root_the_page_does_not_mount_is_a_disagreement() {
    let s = Scratch::new("disagree");
    s.screens(&[
        &row("web", "/", &format!("`{OTHER_BLOCK}`")),
        &row("web", "/:..segments", &format!("`{BLOCK}`")),
    ]);
    let full = s.full_findings();
    assert!(
        full.iter().any(|f| f.contains(&format!(
            "names `{OTHER_BLOCK}`, which Home does not mount (it mounts {BLOCK})"
        ))),
        "{full:?}"
    );
    assert!(
        full.iter()
            .any(|f| f.contains("the route is waived as `not-found`")),
        "{full:?}"
    );
}

#[test]
fn compose_check_fails_when_screens_md_is_absent_and_passes_with_it() {
    let s = Scratch::new("absent");
    s.commit_fork();
    let missing: Vec<String> = compose::check(&s.0, library(), Identity::Fork)
        .unwrap()
        .findings
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(
        missing
            .iter()
            .any(|f| f.contains("docs/design/SCREENS.md is missing")),
        "{missing:?}"
    );
    s.screens(&[&row("web", "/", &format!("`{BLOCK}`"))]);
    let outcome = compose::check(&s.0, library(), Identity::Fork).unwrap();
    assert!(outcome.findings.is_empty(), "{outcome:?}");
    s.screens(&[&row("web", "/", &format!("`{OTHER_BLOCK}`"))]);
    let disagree = compose::check(&s.0, library(), Identity::Fork).unwrap();
    assert_eq!(disagree.findings.len(), 1, "{disagree:?}");
}

#[test]
fn the_screens_cli_runs_plan_and_full_checks() {
    let s = Scratch::new("cli");
    s.commit_fork();
    s.screens(&[
        &row("web", "/", &format!("`{BLOCK}`")),
        &row("web", "/later", &format!("`{OTHER_BLOCK}`")),
    ]);
    let run = |extra: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_rv2-isa"))
            .args(["screens", "--check", "--root"])
            .arg(&s.0)
            .args(extra)
            .output()
            .unwrap()
    };
    let plan = run(&["--plan"]);
    assert!(
        plan.status.success(),
        "{}",
        String::from_utf8_lossy(&plan.stdout)
    );
    let full = run(&[]);
    assert!(!full.status.success());
    assert!(String::from_utf8_lossy(&full.stdout).contains("has no route `/later`"));
}
