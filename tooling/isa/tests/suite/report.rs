use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

use rv2_isa::library::Library;
use rv2_isa::report;

const BLOCK_PATH: &str = "rv2_kit::blocks::client_workspace::ClientWorkspace";

fn library() -> &'static Library {
    static LIBRARY: OnceLock<Library> = OnceLock::new();
    LIBRARY.get_or_init(|| rv2_isa::embedded().expect("the embedded index parses"))
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("rv2-report-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, text: &str) -> &Self {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
        self
    }

    fn git(&self, args: &[&str]) -> String {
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
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// A bet whose `/` mounts the block, committed on `main`, plus an
    /// `apps/admin` with no router.
    fn bet(name: &str) -> Self {
        let s = Self::new(name);
        s.write("Cargo.toml", "[workspace]\nmembers = [\"apps/*\"]\n")
            .write(
                "apps/web/Cargo.toml",
                "[package]\nname = \"web\"\n\n[dependencies]\ndioxus = \"0.7\"\n",
            )
            .write("apps/web/src/main.rs", &main(&format!("{BLOCK_PATH} {{}}")))
            .write(
                "apps/admin/Cargo.toml",
                "[package]\nname = \"admin\"\n\n[dependencies]\ndioxus = \"0.7\"\n",
            )
            .write("apps/admin/src/main.rs", "fn main() {}\n")
            .write(
                "crates/rv2-kit/Cargo.toml",
                "[package]\nname = \"rv2-kit\"\n",
            )
            .write(".husky/pre-push", "cargo xtask compose\n");
        s.git(&["init", "-q", "-b", "main"]);
        s.git(&["add", "-A"]);
        s.git(&["commit", "-q", "-m", "start"]);
        s
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn main(body: &str) -> String {
    format!(
        "use dioxus::prelude::*;\n#[derive(Clone, Debug, PartialEq, Routable)]\nenum Route {{\n    \
         #[route(\"/\")]\n    Home {{}},\n}}\n#[component]\nfn Home() -> Element {{ rsx! {{ {body} }} }}\n\
         fn main() {{ dioxus::launch(App); }}\n"
    )
}

#[test]
fn the_report_reads_the_commit_not_the_dirty_working_tree() {
    let s = Scratch::bet("dirty");
    let sha = s.git(&["rev-parse", "HEAD"]);
    s.write("apps/web/src/main.rs", &main(&"div {} ".repeat(3)));
    let audit = report::audit(&s.0, Some("main"), library()).unwrap();
    assert_eq!(audit.sha, sha);
    let home = audit
        .apps
        .iter()
        .flat_map(|a| &a.pages)
        .find(|p| p.app == "web")
        .unwrap();
    assert_eq!(home.mounted.len(), 1, "the committed page mounts the block");
    assert!(home.raw.is_empty(), "the working tree's markup is not read");
    let lines = audit.lines(library());
    let row = lines.iter().find(|l| l.contains("apps/web /")).unwrap();
    assert!(
        row.starts_with(&format!("main@{sha} apps/web / (Home) prebuilt 1 raw 0")),
        "{row}"
    );
}

#[test]
fn the_report_lists_no_router_apps_and_the_foundation_pieces_missing() {
    let s = Scratch::bet("pieces");
    let audit = report::audit(&s.0, None, library()).unwrap();
    assert_eq!(
        audit.rev, "refs/heads/main",
        "the default ref, as --check resolves it"
    );
    assert_eq!(
        audit.missing,
        ["rv2-affect", "rv2-shadcn", "tooling/isa", "compose checks"]
    );
    let lines = audit.lines(library());
    assert!(
        lines.iter().any(|l| l.ends_with("apps/admin no router")),
        "{lines:?}"
    );
}

#[test]
fn the_report_module_has_no_write_path() {
    let source = include_str!("../../src/report.rs");
    for banned in ["fs::write", "File::create", "OpenOptions"] {
        assert!(!source.contains(banned), "report.rs names {banned}");
    }
}

#[test]
fn a_path_that_is_not_a_repository_exits_non_zero_naming_it() {
    let s = Scratch::new("not-a-repo");
    let out = Command::new(env!("CARGO_BIN_EXE_rv2-isa"))
        .args(["compose", "--report"])
        .arg(&s.0)
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    let canonical = s.0.canonicalize().unwrap();
    assert!(
        stderr.contains(&format!("{}: not a git repository", canonical.display())),
        "{stderr}"
    );
}

#[test]
fn a_repository_with_no_product_sources_is_refused_by_name() {
    let s = Scratch::new("empty");
    s.write("Cargo.toml", "[workspace]\nmembers = []\n");
    s.git(&["init", "-q", "-b", "main"]);
    s.git(&["add", "-A"]);
    s.git(&["commit", "-q", "-m", "start"]);
    let error = report::audit(&s.0, None, library())
        .unwrap_err()
        .to_string();
    assert!(error.contains("no product sources"), "{error}");
}

#[test]
fn the_cli_prints_one_row_per_page_with_the_ref_and_sha() {
    let s = Scratch::bet("cli");
    let sha = s.git(&["rev-parse", "HEAD"]);
    let out = Command::new(env!("CARGO_BIN_EXE_rv2-isa"))
        .args(["compose", "--report"])
        .arg(&s.0)
        .args(["--rev", "main"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}");
    assert!(
        stdout.contains(&format!("main@{sha} apps/web / (Home) prebuilt 1")),
        "{stdout}"
    );
}
