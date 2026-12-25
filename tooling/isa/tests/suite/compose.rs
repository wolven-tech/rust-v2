use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

use rv2_isa::compose::{self, Finding, Outcome};
use rv2_isa::library::Library;
use rv2_isa::product::raw_elements;
use rv2_isa::ratchet::{self, RATCHET};
use rv2_isa::repo::{self, Identity};
use rv2_isa::routes;
use rv2_isa::tree::Fs;

const BLOCK: &str = "rv2-kit::blocks::client_workspace::ClientWorkspace";
const BLOCK_PATH: &str = "rv2_kit::blocks::client_workspace::ClientWorkspace";
const PART_PATH: &str = "rv2_kit::blocks::metric_overview_board::ListPicker";
const COMPONENT_PATH: &str = "rv2_kit::components::absence_digest::AbsenceDigest";
const FOUNDATION_V3: &str = "[foundation]\nrepository = \"https://github.com/wolven-tech/rust-v2\"\n\
     commit = \"0123456789abcdef0123456789abcdef01234567\"\ncontract_version = 3\n";

fn library() -> &'static Library {
    static LIBRARY: OnceLock<Library> = OnceLock::new();
    LIBRARY.get_or_init(|| rv2_isa::embedded().expect("the embedded index parses"))
}

/// A scratch workspace removed on drop, so a failed assertion leaves nothing.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("rv2-compose-{name}-{}", std::process::id()));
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

    fn remove(&self, path: &str) {
        std::fs::remove_file(self.0.join(path)).unwrap();
    }

    /// A workspace whose only member is `apps/web`, a dioxus app with `main`.
    fn web(name: &str, main: &str) -> Self {
        let s = Self::new(name);
        s.write("Cargo.toml", "[workspace]\nmembers = [\n  \"apps/*\",\n]\n")
            .write(
                "apps/web/Cargo.toml",
                "[package]\nname = \"web\"\n\n[dependencies]\ndioxus = { workspace = true }\n",
            )
            .write("apps/web/src/main.rs", main)
            .write(
                "docs/design/SCREENS.md",
                &format!(
                    "| Surface | Route | Index keys |\n| --- | --- | --- |\n\
                     | web | `/` | `{BLOCK}` |\n| web | `/billing` | `{BLOCK}` |\n"
                ),
            );
        s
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
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    fn commit(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", message]);
    }

    /// A fork at contract 3 with an empty ratchet, committed on `main`.
    fn committed_fork(&self) -> &Self {
        self.write("foundation.toml", FOUNDATION_V3)
            .write(RATCHET, &ratchet::render(&[]));
        self.git(&["init", "-q", "-b", "main"]);
        self.commit("start");
        self
    }

    fn check(&self, identity: Identity) -> Outcome {
        compose::check(&self.0, library(), identity).expect("the check runs")
    }

    fn pages(&self) -> Vec<compose::Page> {
        compose::analyse(&Fs::new(&self.0), library())
            .unwrap()
            .into_iter()
            .flat_map(|a| a.pages)
            .collect()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn router(variants: &str, components: &str) -> String {
    format!(
        "use dioxus::prelude::*;\n\n#[derive(Clone, Debug, PartialEq, Routable)]\n\
         enum Route {{\n{variants}\n}}\n\n{components}\n\nfn main() {{ dioxus::launch(App); }}\n"
    )
}

fn page(name: &str, body: &str) -> String {
    format!("#[component]\nfn {name}() -> Element {{\n    rsx! {{ {body} }}\n}}\n")
}

fn conditions(outcome: &Outcome) -> Vec<String> {
    outcome.findings.iter().map(ToString::to_string).collect()
}

fn findings_for<'a>(outcome: &'a Outcome, route: &str) -> Vec<&'a Finding> {
    outcome
        .findings
        .iter()
        .filter(|f| f.route == route)
        .collect()
}

#[test]
fn a_routable_enum_yields_every_page_with_nest_layout_child_and_redirect_handled() {
    let s = Scratch::web(
        "routes",
        &router(
            "    #[layout(Shell)]\n    #[route(\"/\")]\n    Home {},\n    #[route(\"/team\", TeamPage)]\n    \
             Team {},\n    #[end_layout]\n    #[nest(\"/blog\")]\n    #[route(\"/:id\")]\n    Post { id: u32 },\n    \
             #[end_nest]\n    #[redirect(\"/old\", || Route::Home {})]\n    #[child(\"/admin\")]\n    \
             Admin { child: AdminRoute },\n    #[route(\"/:..segments\")]\n    NotFound { segments: Vec<String> },",
            &format!(
                "#[derive(Clone, Debug, PartialEq, Routable)]\nenum AdminRoute {{\n    #[route(\"/users\")]\n    Users {{}},\n}}\n\n{}{}{}{}{}{}{}",
                page("Shell", "Outlet::<Route> {}"),
                page("Home", ""),
                page("TeamPage", ""),
                "#[component]\nfn Post(id: u32) -> Element { rsx! {} }\n",
                page("Users", ""),
                "#[component]\nfn NotFound(segments: Vec<String>) -> Element { rsx! {} }\n",
                page("App", "Router::<Route> {}"),
            ),
        ),
    );
    let pages = s.pages();
    let got: Vec<(&str, &str)> = pages
        .iter()
        .map(|p| (p.route.path.as_str(), p.route.component.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("/", "Home"),
            ("/team", "TeamPage"),
            ("/blog/:id", "Post"),
            ("/admin/users", "Users"),
            ("/:..segments", "NotFound"),
        ]
    );
    assert!(
        pages.iter().all(|p| p.route.fid.is_some()),
        "every page resolves"
    );
    assert!(pages[4].route.catch_all());
}

#[test]
fn an_app_with_no_router_has_one_page_the_component_it_launches() {
    let s = Scratch::web(
        "launch",
        &format!(
            "use dioxus::prelude::*;\n{}\nfn main() {{ dioxus::launch(Home); }}\n",
            page("Home", "")
        ),
    );
    let pages = s.pages();
    assert_eq!(pages.len(), 1);
    assert_eq!(
        (
            pages[0].route.path.as_str(),
            pages[0].route.component.as_str()
        ),
        ("/", "Home")
    );
}

#[test]
fn an_app_with_neither_router_nor_launch_is_reported_as_no_router() {
    let s = Scratch::web("no-router", "fn main() {}\n");
    s.committed_fork();
    let outcome = s.check(Identity::Fork);
    assert!(
        conditions(&outcome).iter().any(|c| c.contains("no router")),
        "{outcome:?}"
    );
}

#[test]
fn only_members_under_apps_that_depend_on_dioxus_are_apps() {
    let s = Scratch::web(
        "apps",
        &format!(
            "use dioxus::prelude::*;\n{}\nfn main() {{ dioxus::launch(Home); }}\n",
            page("Home", "")
        ),
    );
    s.write(
        "apps/api/Cargo.toml",
        "[package]\nname = \"api\"\n\n[dependencies]\naxum = \"0.8\"\n",
    )
    .write(
        "apps/api/src/main.rs",
        "fn main() { serve(Home); }\nfn Home() {}\n",
    );
    let apps = compose::analyse(&Fs::new(&s.0), library()).unwrap();
    let dirs: Vec<&str> = apps.iter().map(|a| a.dir.as_str()).collect();
    assert_eq!(dirs, ["web"]);
}

#[test]
fn a_page_closure_follows_pub_crate_use_and_pub_use_re_exports() {
    let s = Scratch::web(
        "reexports",
        &router(
            "    #[route(\"/\")]\n    Home {},",
            "mod pages;\nmod blocks;\nuse crate::pages::Home;\n",
        ),
    );
    s.write(
        "apps/web/src/pages/mod.rs",
        "mod home;\npub(crate) use home::Home;\n",
    )
    .write(
        "apps/web/src/pages/home.rs",
        &format!(
            "use dioxus::prelude::*;\nuse crate::blocks::Hero;\n{}",
            page("Home", "Hero {}")
        ),
    )
    .write(
        "apps/web/src/blocks/mod.rs",
        "mod hero;\npub use hero::Hero;\n",
    )
    .write(
        "apps/web/src/blocks/hero.rs",
        &format!(
            "use dioxus::prelude::*;\nuse {BLOCK_PATH};\n{}",
            page("Hero", "ClientWorkspace {}")
        ),
    );
    let pages = s.pages();
    assert_eq!(pages[0].closure.len(), 2, "Home and Hero");
    assert_eq!(pages[0].mounted, [BLOCK]);
}

#[test]
fn a_component_most_pages_share_is_chrome_and_cannot_pass_them_all() {
    let shell = format!(
        "{}{}",
        page("Frame", &format!("{BLOCK_PATH} {{}} div {{}}")),
        ""
    );
    let s = Scratch::web(
        "chrome",
        &router(
            "    #[route(\"/\")]\n    A {},\n    #[route(\"/b\")]\n    B {},\n    #[route(\"/c\")]\n    C {},",
            &format!(
                "{shell}{}{}{}",
                page("A", "Frame {}"),
                page("B", "Frame {}"),
                page("C", "Frame {}")
            ),
        ),
    );
    for p in s.pages() {
        assert!(
            p.mounted.is_empty(),
            "{} mounts through chrome: {:?}",
            p.route.path,
            p.mounted
        );
        assert!(p.raw.is_empty(), "chrome's markup is not the page's");
    }
}

#[test]
fn a_prebuilt_root_counts_only_within_one_component_of_the_page() {
    let s = Scratch::web(
        "depth",
        &router(
            "    #[route(\"/near\")]\n    Near {},\n    #[route(\"/far\")]\n    Far {},",
            &format!(
                "{}{}{}{}{}",
                page("Near", "NearSection {}"),
                page("NearSection", &format!("{BLOCK_PATH} {{}}")),
                page("Far", "FarSection {}"),
                page("FarSection", "FarHelper {}"),
                page("FarHelper", &format!("{BLOCK_PATH} {{}}")),
            ),
        ),
    );
    let pages = s.pages();
    assert_eq!(pages[0].mounted, [BLOCK], "depth 1 counts");
    assert!(pages[1].mounted.is_empty(), "depth 2 does not");
}

#[test]
fn a_part_or_a_plain_component_never_counts_as_prebuilt() {
    let s = Scratch::web(
        "parts",
        &router(
            "    #[route(\"/\")]\n    Home {},",
            &page("Home", &format!("{PART_PATH} {{}} {COMPONENT_PATH} {{}}")),
        ),
    );
    let pages = s.pages();
    assert!(pages[0].mounted.is_empty(), "{:?}", pages[0].mounted);
    assert_eq!(pages[0].library.len(), 2, "both resolve to Library keys");
}

#[test]
fn raw_elements_are_lowercase_names_before_a_brace_inside_rsx_only() {
    let body: proc_macro2::TokenStream = r#"
        let div = 1; // div { } in a comment
        let s = "span { }";
        rsx! {
            div { class: "x",
                if open { p { "a" } } else { em {} }
                for item in items { li { key: "{item}" } }
                match state { State::A => rsx! { b {} }, _ => rsx! {} }
                Card { section {} }
                onclick: move |_| { spawn(async move { go().await }) },
                "div {{ }}"
            }
        }
    "#
    .parse()
    .unwrap();
    let mut found = Vec::new();
    raw_elements(body, false, &mut found);
    found.sort();
    assert_eq!(found, ["b", "div", "em", "li", "p", "section"]);
}

#[test]
fn a_hand_rolled_page_fails_naming_app_route_page_condition_and_three_candidates() {
    let s = Scratch::web(
        "finding",
        &router(
            "    #[route(\"/billing\")]\n    Billing {},",
            &format!(
                "/// Show the client's invoices and plan.\n{}",
                page("Billing", &"div {} ".repeat(41))
            ),
        ),
    );
    s.committed_fork();
    let outcome = s.check(Identity::Fork);
    let found = findings_for(&outcome, "/billing");
    assert_eq!(found.len(), 2, "{outcome:?}");
    assert!(found[0].condition.contains("mounts no prebuilt"));
    assert!(
        found[1]
            .condition
            .contains("41 raw elements, over its limit of 40")
    );
    let shown = found[0].to_string();
    assert!(
        shown.starts_with("apps/web /billing (Billing): "),
        "{shown}"
    );
    assert_eq!(found[0].candidates.len(), 3, "{shown}");
    for key in &found[0].candidates {
        assert!(
            compose::is_prebuilt(library().component(key).unwrap()),
            "{key}"
        );
    }
}

#[test]
fn a_composed_page_passes() {
    let s = Scratch::web(
        "pass",
        &router(
            "    #[route(\"/\")]\n    Home {},",
            &page("Home", &format!("{BLOCK_PATH} {{}}")),
        ),
    );
    s.committed_fork();
    let outcome = s.check(Identity::Fork);
    assert!(outcome.findings.is_empty(), "{outcome:?}");
    assert_eq!(outcome.pages, 1);
}

fn waived(name: &str, path: &str, kind: &str, body: &str) -> Scratch {
    let s = Scratch::web(
        name,
        &router(
            &format!(
                "    // isa-compose-ok: {kind} because\n    #[route(\"{path}\")]\n    Waived {{}},"
            ),
            &page("Waived", body),
        ),
    );
    s.committed_fork();
    s
}

#[test]
fn each_waiver_kind_passes_only_when_its_condition_holds() {
    let passes = [
        ("nf", "/:..segments", "not-found", "div {}", Identity::Fork),
        (
            "cb",
            "/auth/callback",
            "auth-callback",
            "div {}",
            Identity::Fork,
        ),
        (
            "legal",
            "/terms",
            "legal",
            "article { p {} }",
            Identity::Fork,
        ),
        ("gallery", "/kit", "gallery", "div {}", Identity::RustV2),
    ];
    for (name, path, kind, body, identity) in passes {
        let outcome = waived(name, path, kind, body).check(identity);
        assert!(
            findings_for(&outcome, path).is_empty(),
            "{kind}: {outcome:?}"
        );
    }
    let fails = [
        (
            "nf2",
            "/missing",
            "not-found",
            "div {}",
            Identity::Fork,
            "catch-all",
        ),
        (
            "cb2",
            "/auth/start",
            "auth-callback",
            "div {}",
            Identity::Fork,
            "last static segment",
        ),
        (
            "cb3",
            "/auth/verify",
            "auth-callback",
            &"div {} ".repeat(11),
            Identity::Fork,
            "more than 10",
        ),
        (
            "legal2",
            "/pricing",
            "legal",
            "p {}",
            Identity::Fork,
            "not /terms",
        ),
        (
            "legal3",
            "/privacy",
            "legal",
            "form { button {} }",
            Identity::Fork,
            "mounts form, button",
        ),
        (
            "legal4",
            "/cookies",
            "legal",
            "rv2_shadcn::components::button::Button {}",
            Identity::Fork,
            "mounts Button",
        ),
        (
            "gallery2",
            "/kit",
            "gallery",
            "div {}",
            Identity::Fork,
            "only rust-v2",
        ),
        (
            "unknown",
            "/x",
            "marketing",
            "div {}",
            Identity::Fork,
            "unknown waiver kind `marketing`",
        ),
    ];
    for (name, path, kind, body, identity, why) in fails {
        let outcome = waived(name, path, kind, body).check(identity);
        let found = findings_for(&outcome, path);
        assert_eq!(found.len(), 1, "{kind} {path}: {outcome:?}");
        assert!(
            found[0].condition.contains(why),
            "{kind} {path}: {}",
            found[0]
        );
    }
}

#[test]
fn the_waiver_may_sit_on_the_route_line_itself() {
    let line = "#[route(\"/:..rest\")] // isa-compose-ok: not-found the fallback";
    assert_eq!(routes::parse_waiver(line).unwrap().kind, "not-found");
}

fn hand_rolled(name: &str) -> Scratch {
    Scratch::web(
        name,
        &router(
            "    #[route(\"/\")]\n    Home {},",
            &page("Home", &"div {} ".repeat(5)),
        ),
    )
}

fn listed(raw: usize) -> String {
    ratchet::render(&[ratchet::Entry {
        app: "web".into(),
        route: "/".into(),
        raw,
    }])
}

#[test]
fn a_page_listed_in_the_base_ratchet_may_fail_up_to_its_count() {
    let s = hand_rolled("listed");
    s.write("foundation.toml", FOUNDATION_V3)
        .write(RATCHET, &listed(5));
    s.git(&["init", "-q", "-b", "main"]);
    s.commit("start");
    assert!(s.check(Identity::Fork).findings.is_empty());
    s.write(RATCHET, &listed(4));
    let lowered = s.check(Identity::Fork);
    assert_eq!(
        conditions(&lowered).len(),
        1,
        "lowering is allowed, and binds"
    );
    assert!(conditions(&lowered)[0].contains("over its limit of 4 in the ratchet"));
}

#[test]
fn adding_raising_or_deleting_a_ratchet_entry_is_refused() {
    let s = hand_rolled("refused");
    s.write("foundation.toml", FOUNDATION_V3)
        .write(RATCHET, &listed(5));
    s.git(&["init", "-q", "-b", "main"]);
    s.commit("start");
    s.write(RATCHET, &listed(9));
    let raised = conditions(&s.check(Identity::Fork));
    assert!(
        raised.iter().any(|c| c.contains("raised from 5 to 9")),
        "{raised:?}"
    );

    s.remove(RATCHET);
    let deleted = conditions(&s.check(Identity::Fork));
    assert!(
        deleted.iter().any(|c| c.contains("was deleted")),
        "{deleted:?}"
    );

    let other = hand_rolled("added");
    other.committed_fork();
    other.write(RATCHET, &listed(5));
    let added = conditions(&other.check(Identity::Fork));
    assert!(added.iter().any(|c| c.contains("was added")), "{added:?}");
    assert!(
        added.iter().any(|c| c.contains("mounts no prebuilt")),
        "the base limit applies"
    );
}

#[test]
fn with_no_default_branch_the_check_fails_closed_naming_what_it_looked_for() {
    let s = hand_rolled("no-default");
    s.write("foundation.toml", FOUNDATION_V3)
        .write(RATCHET, &ratchet::render(&[]));
    s.git(&["init", "-q", "-b", "trunk"]);
    s.commit("start");
    let all = conditions(&s.check(Identity::Fork));
    assert!(
        all.iter()
            .any(|c| c.contains("refs/remotes/origin/HEAD, origin/main and main")),
        "{all:?}"
    );
}

#[test]
fn the_default_branch_prefers_origin_head_then_origin_main_then_main() {
    let s = Scratch::new("default-ref");
    s.git(&["init", "-q", "-b", "main"]);
    s.commit("start");
    assert_eq!(repo::default_ref(&s.0).unwrap(), "refs/heads/main");
    s.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    assert_eq!(repo::default_ref(&s.0).unwrap(), "refs/remotes/origin/main");
    s.git(&["update-ref", "refs/remotes/origin/trunk", "HEAD"]);
    s.git(&[
        "symbolic-ref",
        "refs/remotes/origin/HEAD",
        "refs/remotes/origin/trunk",
    ]);
    assert_eq!(
        repo::default_ref(&s.0).unwrap(),
        "refs/remotes/origin/trunk"
    );
}

fn pre_gate(name: &str, base_foundation: Option<&str>) -> Scratch {
    let s = hand_rolled(name);
    if let Some(text) = base_foundation {
        s.write("foundation.toml", text);
    }
    s.git(&["init", "-q", "-b", "main"]);
    s.commit("start");
    s.git(&["checkout", "-q", "-b", "adopt"]);
    s.write("foundation.toml", FOUNDATION_V3);
    s
}

#[test]
fn write_ratchet_bootstraps_only_a_fork_that_predates_the_gate_contract() {
    let v2 = FOUNDATION_V3.replace("contract_version = 3", "contract_version = 2");
    let allowed = pre_gate("boot-v2", Some(&v2));
    let entries = compose::write_ratchet(&allowed.0, library(), Identity::Fork).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(
        (
            entries[0].app.as_str(),
            entries[0].route.as_str(),
            entries[0].raw
        ),
        ("web", "/", 5)
    );
    let outcome = allowed.check(Identity::Fork);
    assert!(outcome.findings.is_empty(), "{outcome:?}");
    assert!(
        outcome.notes[0].starts_with("bootstrap ratchet"),
        "{:?}",
        outcome.notes
    );

    let absent = pre_gate("boot-absent", None);
    assert!(compose::write_ratchet(&absent.0, library(), Identity::Fork).is_ok());

    let v3 = pre_gate("boot-v3", Some(FOUNDATION_V3));
    let refused = compose::write_ratchet(&v3.0, library(), Identity::Fork).unwrap_err();
    assert!(
        refused.to_string().contains("contract_version 3"),
        "{refused}"
    );
    assert!(!v3.0.join(RATCHET).exists());

    let rust_v2 = pre_gate("boot-rust-v2", None);
    assert!(compose::write_ratchet(&rust_v2.0, library(), Identity::RustV2).is_err());
}

#[test]
fn write_ratchet_refuses_once_the_file_has_ever_existed() {
    let s = pre_gate("boot-history", None);
    s.write(RATCHET, &ratchet::render(&[]));
    s.commit("ratchet");
    s.remove(RATCHET);
    s.commit("gone");
    let refused = compose::write_ratchet(&s.0, library(), Identity::Fork).unwrap_err();
    assert!(refused.to_string().contains("history"), "{refused}");
}

#[test]
fn a_hand_written_ratchet_the_base_lacks_sets_no_limit_where_bootstrap_is_refused() {
    let rust_v2 = hand_rolled("hand-rust-v2");
    rust_v2.git(&["init", "-q", "-b", "main"]);
    rust_v2.commit("start");
    rust_v2.write(RATCHET, &listed(999));
    let all = conditions(&rust_v2.check(Identity::RustV2));
    assert!(all.iter().any(|c| c.contains("was added")), "{all:?}");
    assert!(
        all.iter().any(|c| c.contains("mounts no prebuilt")),
        "the entry sets no limit: {all:?}"
    );

    let fork = hand_rolled("hand-fork");
    fork.write("foundation.toml", FOUNDATION_V3);
    fork.git(&["init", "-q", "-b", "main"]);
    fork.commit("start");
    fork.write(RATCHET, &listed(999));
    let all = conditions(&fork.check(Identity::Fork));
    assert!(all.iter().any(|c| c.contains("was added")), "{all:?}");
}

#[test]
fn an_adoption_pr_keeps_its_committed_bootstrap_ratchet() {
    let v2 = FOUNDATION_V3.replace("contract_version = 3", "contract_version = 2");
    let s = pre_gate("adopt-committed", Some(&v2));
    compose::write_ratchet(&s.0, library(), Identity::Fork).unwrap();
    s.commit("adopt the gate");
    let outcome = s.check(Identity::Fork);
    assert!(outcome.findings.is_empty(), "{outcome:?}");
    assert!(
        outcome.notes[0].starts_with("bootstrap ratchet"),
        "{:?}",
        outcome.notes
    );
}

#[test]
fn a_routed_repo_with_no_ratchet_is_told_how_to_get_one() {
    let restore = hand_rolled("restore");
    restore.write("foundation.toml", FOUNDATION_V3);
    restore.git(&["init", "-q", "-b", "main"]);
    restore.commit("start");
    let all = conditions(&restore.check(Identity::Fork));
    assert!(
        all.iter()
            .any(|c| c.contains("restore the template's empty file")),
        "{all:?}"
    );

    let bootstrap = pre_gate("bootstrap-hint", None);
    let all = conditions(&bootstrap.check(Identity::Fork));
    assert!(all.iter().any(|c| c.contains("--write-ratchet")), "{all:?}");
}

#[test]
fn a_fork_without_a_parsable_foundation_toml_is_a_finding() {
    let s = Scratch::web(
        "foundation",
        &router(
            "    #[route(\"/\")]\n    Home {},",
            &page("Home", &format!("{BLOCK_PATH} {{}}")),
        ),
    );
    s.committed_fork();
    assert!(s.check(Identity::Fork).findings.is_empty());
    s.write("foundation.toml", "[foundation]\ncommit = \"main\"\n");
    let bad = conditions(&s.check(Identity::Fork));
    assert!(
        bad.iter().any(|c| c.contains("not a 40-character hex SHA")),
        "{bad:?}"
    );
    s.remove("foundation.toml");
    let missing = conditions(&s.check(Identity::Fork));
    assert!(
        missing
            .iter()
            .any(|c| c.contains("foundation.toml is missing")),
        "{missing:?}"
    );
    assert!(
        s.check(Identity::RustV2).findings.is_empty(),
        "rust-v2 carries none"
    );
}

#[test]
fn identity_is_decided_by_the_normalised_origin_url() {
    for url in [
        "git@github.com:wolven-tech/rust-v2.git",
        "https://github.com/wolven-tech/rust-v2",
        "https://github.com/Wolven-Tech/rust-v2.git/",
        "ssh://git@github.com/wolven-tech/rust-v2.git",
    ] {
        assert_eq!(repo::normalise_origin(url), repo::RUST_V2, "{url}");
    }
    assert_ne!(
        repo::normalise_origin("git@github.com:wolven-tech/rust-v2-fork.git"),
        repo::RUST_V2
    );
    let s = Scratch::new("identity");
    s.git(&["init", "-q"]);
    assert_eq!(repo::identity(&s.0), Identity::Fork, "no origin is a fork");
    s.git(&[
        "remote",
        "add",
        "origin",
        "git@github.com:wolven-tech/rust-v2.git",
    ]);
    assert_eq!(repo::identity(&s.0), Identity::RustV2);
}

#[test]
fn a_fork_judges_against_the_embedded_index_not_its_vendored_kit() {
    let s = Scratch::web(
        "vendored",
        &router(
            "    #[route(\"/\")]\n    Home {},",
            &page("Home", "rv2_kit::blocks::fork_block::ForkBlock {}"),
        ),
    );
    s.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"apps/*\", \"crates/rv2-kit\"]\n",
    )
    .write(
        "crates/rv2-kit/Cargo.toml",
        "[package]\nname = \"rv2-kit\"\n",
    )
    .write("crates/rv2-kit/src/lib.rs", "pub mod blocks;\n")
    .write("crates/rv2-kit/src/blocks/mod.rs", "pub mod fork_block;\n")
    .write(
        "crates/rv2-kit/src/blocks/fork_block.rs",
        "/// A block the fork added.\n#[component]\npub fn ForkBlock() -> Element { rsx! {} }\n",
    );
    s.committed_fork();
    let out = Command::new(env!("CARGO_BIN_EXE_rv2-isa"))
        .args(["compose", "--check", "--root"])
        .arg(&s.0)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stdout}");
    assert!(stderr.contains("index: embedded"), "{stderr}");
    assert!(
        stdout.contains("apps/web / (Home): mounts no prebuilt"),
        "{stdout}"
    );
}

#[test]
fn the_ratchet_round_trips_through_render_and_parse() {
    let entries = vec![ratchet::Entry {
        app: "app".into(),
        route: "/posts/:id".into(),
        raw: 12,
    }];
    assert_eq!(ratchet::parse(&ratchet::render(&entries)).unwrap(), entries);
    assert!(
        ratchet::parse("[[page]]\napp = \"web\"\n").is_err(),
        "an incomplete entry"
    );
    assert!(ratchet::parse(&ratchet::render(&[])).unwrap().is_empty());
}

#[test]
fn foundation_commit_must_be_forty_hex_digits() {
    assert!(repo::parse_foundation(FOUNDATION_V3).is_ok());
    let short = FOUNDATION_V3.replace("0123456789abcdef0123456789abcdef01234567", "abc123");
    assert!(repo::parse_foundation(&short).is_err());
    assert_eq!(
        repo::parse_foundation(FOUNDATION_V3)
            .unwrap()
            .contract_version,
        Some(3)
    );
}

#[test]
fn index_write_refuses_in_a_fork() {
    let s = Scratch::new("index-fork");
    s.git(&["init", "-q"]);
    let out = Command::new(env!("CARGO_BIN_EXE_rv2-isa"))
        .args(["index", "--write", "--root"])
        .arg(&s.0)
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("index --write refuses in a fork"),
        "{stderr}"
    );
}
