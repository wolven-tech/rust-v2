//! `rv2-isa`: look up and enforce the `rv2-ui` instruction set from any
//! repository. `rv2-isa help` lists the commands.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rv2_a2ui::catalog::COMPONENTS;
use rv2_isa::index::{self, Mode};
use rv2_isa::library::{self, Library, Search};
use rv2_isa::{a2ui, compose, graph, isa, ratchet, repo, screens};

const USAGE: &str = "\
usage: rv2-isa <command>

  find <words…> [--crate NAME] [--flat] [--all]
                       components for an intent across rv2-ui, rv2-kit,
                       rv2-shadcn and rv2-affect, best first; one answer per
                       equivalents row, with its alternatives
  show <Name|crate::Name|key>
                       a component's crate, import, dependency line, theme,
                       props, example, parts and alternatives; a bare name
                       picks the lowest tier
  related <Name|key>   a component's parts, what it composes, what composes
                       it, and its alternatives, from kit-graph.json
  list                 every intent and its instructions, then each other
                       crate's roots by group
  catalog              what an agent may place through A2UI, and the
                       instruction each entry renders
  check [--root DIR] [--src DIR]…
                       UI7: fail on a raw button, input, select, textarea,
                       h1–h4 or a in DIR/apps/*/src (and each --src)
  compose --check [--root DIR]
                       fail on a routed page that mounts no prebuilt screen
                       or block, holds too much raw markup, or carries a
                       waiver that does not hold
  compose --write-ratchet [--root DIR]
                       record today's failing pages in
                       .rv2/compose-ratchet.toml (pre-gate forks only)
  compose --report <repo> [--rev REF]
                       read-only audit of another repository at REF
                       (default: its default branch): per page the closure,
                       prebuilt and raw counts and three candidates, plus
                       the foundation pieces it lacks
  screens --check [--plan] [--root DIR]
                       docs/design/SCREENS.md: every key resolves, each row
                       carries a prebuilt key or `waived: <kind>`, and (not
                       under --plan) each app row's route exists
  index --write|--check [--root DIR]
                       regenerate docs/design-system/kit-index.{md,json},
                       library-index.json, library/<crate>.md and
                       kit-graph.json
                       (inside an rv2 workspace only)

find, show and list read the kit's source when the current directory is
inside a workspace with crates/rv2-ui, so a fork's own copy is described;
elsewhere, or with --embedded, they use the index built into this binary.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("\nfailed: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> index::Fallible<()> {
    let embedded = args.iter().any(|a| a == "--embedded");
    let args: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|a| *a != "--embedded")
        .collect();
    match args.as_slice() {
        ["find", rest @ ..] if !rest.is_empty() => find(&load(embedded)?, rest),
        ["show", name] => show(&load(embedded)?, name),
        ["related", name] => related(&load(embedded)?, name),
        ["list"] => {
            list(&load(embedded)?);
            Ok(())
        }
        ["catalog"] => {
            catalog();
            Ok(())
        }
        ["check", rest @ ..] => check(rest),
        ["index", rest @ ..] => index_command(rest),
        ["compose", rest @ ..] => compose_command(rest, embedded),
        ["screens", rest @ ..] => screens_command(rest, embedded),
        ["help" | "--help" | "-h"] => {
            println!("{USAGE}");
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

/// The nearest ancestor of the current directory holding the kit's source.
fn workspace_with_kit() -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok()?;
    cwd.ancestors()
        .find(|dir| dir.join(index::KIT_SRC).join("lib.rs").is_file())
        .map(Path::to_path_buf)
}

fn load(embedded: bool) -> index::Fallible<Library> {
    if !embedded && let Some(root) = workspace_with_kit() {
        eprintln!("index: built from {}", root.join("crates").display());
        return Library::build(&root, Mode::Lenient);
    }
    eprintln!("index: embedded in rv2-isa {}", env!("CARGO_PKG_VERSION"));
    rv2_isa::embedded()
}

fn find(library: &Library, args: &[&str]) -> index::Fallible<()> {
    let krate = flag_values(args, "--crate")?.last().copied();
    if let Some(krate) = krate
        && !library.components().any(|c| c.crate_name == krate)
    {
        return Err(format!("no indexed crate is called `{krate}`").into());
    }
    let mut words = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match *arg {
            "--crate" => {
                iter.next();
            }
            "--flat" | "--all" => {}
            word => words.push(word),
        }
    }
    let query = words.join(" ");
    let how = Search {
        krate,
        flat: args.contains(&"--flat"),
        all: args.contains(&"--all"),
    };
    let hits = library.search(&query, how);
    if hits.is_empty() {
        return Err(format!(
            "no component matches \"{query}\"\n         `rv2-isa list` shows every intent"
        )
        .into());
    }
    for hit in hits.iter().take(8) {
        let c = hit.component;
        println!(
            "{:<20} {:<10} {}{}\n{:<20} {:<10} {}",
            c.name,
            c.crate_name,
            if compose::is_prebuilt(c) {
                "prebuilt "
            } else {
                ""
            },
            c.intent.as_deref().unwrap_or("—"),
            "",
            "",
            c.key
        );
        if let Some(slug) = &c.slug {
            println!("{:<31} gallery: /components/{slug}", "");
        }
        if !hit.alternatives.is_empty() {
            let names: Vec<String> = hit
                .alternatives
                .iter()
                .map(|a| {
                    let twins: Vec<&str> = hit
                        .alternatives
                        .iter()
                        .filter(|b| b.name == a.name && b.crate_name == a.crate_name)
                        .map(|b| b.key.as_str())
                        .collect();
                    format!("{} ({})", distinct_suffix(&a.key, &twins), a.crate_name)
                })
                .collect();
            println!("{:<31} or {}", "", names.join(", "));
        }
        println!();
    }
    println!("`rv2-isa show <Name|key>` for props and an example");
    Ok(())
}

/// The fewest trailing segments of `key` that no other key in `twins`
/// ends with: the bare name when `key` is alone, `login_01::login_form::LoginForm`
/// when five blocks share `LoginForm`.
fn distinct_suffix<'a>(key: &'a str, twins: &[&str]) -> &'a str {
    let segments: Vec<&str> = key.split("::").collect();
    for n in 1..segments.len() {
        let suffix = &key[key.len() - segments[segments.len() - n..].join("::").len()..];
        let clashes = twins
            .iter()
            .filter(|t| **t != key && (**t == suffix || t.ends_with(&format!("::{suffix}"))))
            .count();
        if clashes == 0 {
            return suffix;
        }
    }
    key
}

fn show(library: &Library, name: &str) -> index::Fallible<()> {
    if let Some(component) = library.pick(name) {
        print!("{}", index::component_markdown(component, 1));
        println!("{}", library::usage(library, component));
        if component.crate_name == index::KIT_CRATE {
            let used = library.kit.types_used_by(component);
            if !used.is_empty() {
                println!("## Operands and parts it takes\n");
                for ty in used {
                    println!("{}", index::type_markdown(ty, 3));
                }
            }
        }
        return Ok(());
    }
    if let Some(ty) = library.kit.type_doc(name) {
        print!("{}", index::type_markdown(ty, 1));
        return Ok(());
    }
    if let Some(ty) = library
        .types
        .iter()
        .find(|t| t.name.eq_ignore_ascii_case(name))
    {
        print!("{}", index::type_markdown(ty, 1));
        return Ok(());
    }
    let near: Vec<&str> = library
        .search(name, Search::default())
        .iter()
        .take(5)
        .map(|h| h.component.key.as_str())
        .collect();
    Err(format!(
        "no indexed crate has `{name}`{}",
        if near.is_empty() {
            String::new()
        } else {
            format!("; nearest: {}", near.join(", "))
        }
    )
    .into())
}

fn related(library: &Library, name: &str) -> index::Fallible<()> {
    let component = library
        .pick(name)
        .ok_or_else(|| format!("no indexed crate has `{name}`"))?;
    println!("{} ({})\n", component.key, component.crate_name);
    for (kind, keys) in graph::related(library, &component.key) {
        if !keys.is_empty() {
            println!("{kind}:");
            for key in keys {
                println!("  {key}");
            }
        }
    }
    Ok(())
}

fn list(library: &Library) {
    for row in &library.kit.intents {
        println!("{:<34} {}", row.intent, row.instructions.join(", "));
    }
    for krate in library::CRATES {
        let mut groups: std::collections::BTreeMap<String, Vec<&str>> = Default::default();
        for c in library
            .others
            .iter()
            .filter(|c| c.crate_name == krate.name && c.root.is_none())
        {
            groups
                .entry(library::group_of(c))
                .or_default()
                .push(c.name.as_str());
        }
        if groups.is_empty() {
            continue;
        }
        println!("\n{} (tier {})", krate.name, krate.tier);
        for (group, names) in groups {
            println!("  {:<32} {}", group, names.join(", "));
        }
    }
}

fn catalog() {
    println!(
        "{}  (docs/architecture/004-a2ui-surface.md)\n",
        a2ui::CATALOG_ID
    );
    for spec in COMPONENTS {
        let renders = if a2ui::LAYOUT_ONLY.contains(&spec.name) {
            "layout div"
        } else {
            spec.name
        };
        let props: Vec<String> = spec
            .props
            .iter()
            .map(|p| format!("{}{}", p.name, if p.required { "" } else { "?" }))
            .collect();
        println!("{:<12} → {:<12} {}", spec.name, renders, props.join(", "));
    }
    println!("\n`rv2-isa show <Name>` for wire props; ? marks an optional prop");
}

/// `--flag value` pairs, repeated flags kept in order.
fn flag_values<'a>(args: &[&'a str], flag: &str) -> index::Fallible<Vec<&'a str>> {
    let mut values = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if *arg == flag {
            values.push(*iter.next().ok_or(format!("{flag} needs a value"))?);
        }
    }
    Ok(values)
}

fn check(args: &[&str]) -> index::Fallible<()> {
    let root = PathBuf::from(flag_values(args, "--root")?.last().copied().unwrap_or("."));
    let mut dirs = isa::app_sources(&root)?;
    for src in flag_values(args, "--src")? {
        dirs.push(root.join(src));
    }
    if dirs.is_empty() {
        return Err(format!(
            "nothing to scan: {} has no apps/*/src; name directories with --src",
            root.display()
        )
        .into());
    }
    let (findings, files) = isa::scan_dirs(&root, &dirs)?;
    isa::report(&findings, files)
}

fn index_command(args: &[&str]) -> index::Fallible<()> {
    let root = match flag_values(args, "--root")?.last() {
        Some(root) => PathBuf::from(root),
        None => workspace_with_kit().ok_or("not inside a workspace with crates/rv2-ui")?,
    };
    if args.contains(&"--write") {
        if repo::identity(&root) == repo::Identity::Fork {
            return Err(
                "index --write refuses in a fork: the index is built from rust-v2, and a fork's \
                 gate reads the one embedded in the rv2-isa its foundation.toml commit installs"
                    .into(),
            );
        }
        let written = index::sync(&root, true)?;
        if written.is_empty() {
            println!("component index already current");
        } else {
            println!("wrote {}", written.join(", "));
        }
        Ok(())
    } else if args.contains(&"--check") {
        index::check(&root)
    } else {
        Err("index needs --write or --check".into())
    }
}

/// The Library the gate judges against: the working tree in rust-v2, the
/// embedded index in a fork, so a fork's vendored kit cannot define what is
/// prebuilt.
fn gate_library(root: &Path, identity: repo::Identity, embedded: bool) -> index::Fallible<Library> {
    if identity == repo::Identity::RustV2 && !embedded {
        eprintln!("index: built from {}", root.join("crates").display());
        return Library::build(root, Mode::Strict);
    }
    eprintln!("index: embedded in rv2-isa {}", env!("CARGO_PKG_VERSION"));
    rv2_isa::embedded()
}

fn compose_command(args: &[&str], embedded: bool) -> index::Fallible<()> {
    if let Some(repo_path) = flag_values(args, "--report")?.last() {
        let library = rv2_isa::embedded()?;
        let rev = flag_values(args, "--rev")?.last().copied();
        let audit = rv2_isa::report::audit(Path::new(repo_path), rev, &library)?;
        for line in audit.lines(&library) {
            println!("{line}");
        }
        return Ok(());
    }
    let root = PathBuf::from(flag_values(args, "--root")?.last().copied().unwrap_or("."));
    let identity = repo::identity(&root);
    let library = gate_library(&root, identity, embedded)?;
    if args.contains(&"--write-ratchet") {
        let entries = compose::write_ratchet(&root, &library, identity)?;
        println!("wrote {} with {} entries", ratchet::RATCHET, entries.len());
        for e in entries {
            println!("  {} {} raw {}", e.app, e.route, e.raw);
        }
        return Ok(());
    }
    if !args.contains(&"--check") {
        return Err("compose needs --check or --write-ratchet".into());
    }
    let outcome = compose::check(&root, &library, identity)?;
    for note in &outcome.notes {
        println!("{note}");
    }
    if outcome.findings.is_empty() {
        println!("compose: {} routed pages pass", outcome.pages);
        return Ok(());
    }
    for finding in &outcome.findings {
        println!("{finding}");
    }
    Err(format!(
        "{} composition finding(s) over {} routed pages",
        outcome.findings.len(),
        outcome.pages
    )
    .into())
}

fn screens_command(args: &[&str], embedded: bool) -> index::Fallible<()> {
    if !args.contains(&"--check") {
        return Err("screens needs --check".into());
    }
    let root = PathBuf::from(flag_values(args, "--root")?.last().copied().unwrap_or("."));
    let library = gate_library(&root, repo::identity(&root), embedded)?;
    let text = std::fs::read_to_string(root.join(screens::SCREENS))
        .map_err(|e| format!("{}: {e}", screens::SCREENS))?;
    let rows = screens::rows(&text)?;
    let apps = compose::analyse(&rv2_isa::tree::Fs::new(&root), &library)?;
    let dirs: Vec<String> = apps.iter().map(|a| a.dir.clone()).collect();
    let mut findings = screens::check_rows(&rows, &library, &dirs);
    if !args.contains(&"--plan") {
        findings.extend(screens::check_routes(&rows, &apps));
    }
    if findings.is_empty() {
        println!("screens: {} rows pass", rows.len());
        return Ok(());
    }
    for finding in &findings {
        println!("{finding}");
    }
    Err(format!("{} SCREENS.md finding(s)", findings.len()).into())
}
