//! `cargo xtask kit-reach`: every kit file a set of mounted components reaches,
//! with what each one does that a strict page must know about.
//!
//! A host that mounts kit components passes their full `use` paths, item
//! included (`rv2_kit::blocks::kanban_task_board::KanbanTaskBoard`). Each path
//! resolves to the file of its longest prefix that names a module, found by
//! following the crate's `mod` declarations from `lib.rs`, so the host never
//! maps a path to a file itself. From those files the report follows every
//! `crate::`, `super::`, `self::`, `rv2_kit::` and `rv2_affect::` path, macro
//! bodies included, to a fixed point, and prints one line per file reached:
//!
//! ```text
//! mount <path> <crate>/src/<file>
//! kit <crate>/src/<file> evals=<n> raw_html=<n> url_sinks=<n> style_vars=<names> sheets=<paths>
//! island <file> evals=<n> url_sinks=<n>
//! ```
//!
//! `--islands <dir>` reads every `*.rs` under `dir`, takes each full
//! `rv2_kit::` and `rv2_affect::` `use` path there as an input, and adds one
//! `island` line per file (paths relative to `dir`). Counting rules:
//! `kit_scan.rs`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};

use crate::kit_scan::{self, Scan};

/// The crates a host may mount from: (path name, directory under the root).
pub const CRATES: [(&str, &str); 2] = [
    ("rv2_kit", "crates/rv2-kit"),
    ("rv2_affect", "crates/rv2-affect"),
];

struct Krate {
    /// Directory name, the first segment of every reported path.
    dir: String,
    root: PathBuf,
    /// Module path → file, relative to the crate root (`src/…`). Inline modules
    /// map to the file that holds them.
    modules: BTreeMap<Vec<String>, String>,
    /// File → the module path it holds (out-of-line modules only).
    file_module: BTreeMap<String, Vec<String>>,
    asset_consts: BTreeSet<String>,
}

impl Krate {
    fn load(root: &Path, dir: &str) -> Result<Self, String> {
        let root = root.join(dir);
        let mut krate = Krate {
            dir: Path::new(dir)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            root,
            modules: BTreeMap::new(),
            file_module: BTreeMap::new(),
            asset_consts: BTreeSet::new(),
        };
        krate.add_file(Vec::new(), "src/lib.rs".to_string(), "src".to_string())?;
        Ok(krate)
    }

    /// Registers the module in `file` and every module it declares. `children`
    /// is the directory its out-of-line child modules live in.
    fn add_file(
        &mut self,
        module: Vec<String>,
        file: String,
        children: String,
    ) -> Result<(), String> {
        let code = std::fs::read_to_string(self.root.join(&file))
            .map_err(|error| format!("{}/{file}: {error}", self.dir))?;
        let parsed =
            syn::parse_file(&code).map_err(|error| format!("{}/{file}: {error}", self.dir))?;
        let scan = kit_scan::scan(&code, &BTreeSet::new())
            .map_err(|error| format!("{}/{file}: {error}", self.dir))?;
        self.asset_consts.extend(scan.asset_consts);
        self.modules.insert(module.clone(), file.clone());
        self.file_module.insert(file.clone(), module.clone());
        self.add_items(&parsed.items, &module, &file, &children)
    }

    fn add_items(
        &mut self,
        items: &[syn::Item],
        module: &[String],
        file: &str,
        children: &str,
    ) -> Result<(), String> {
        for item in items {
            let syn::Item::Mod(declared) = item else {
                continue;
            };
            let name = declared.ident.to_string();
            let mut child = module.to_vec();
            child.push(name.clone());
            if let Some((_, inner)) = &declared.content {
                self.modules.insert(child.clone(), file.to_string());
                self.add_items(inner, &child, file, &format!("{children}/{name}"))?;
                continue;
            }
            let explicit = declared.attrs.iter().find_map(|attr| {
                let syn::Meta::NameValue(pair) = &attr.meta else {
                    return None;
                };
                if !pair.path.is_ident("path") {
                    return None;
                }
                match &pair.value {
                    syn::Expr::Lit(syn::ExprLit {
                        lit: syn::Lit::Str(s),
                        ..
                    }) => Some(s.value()),
                    _ => None,
                }
            });
            let (path, grandchildren) = match explicit {
                Some(path) => {
                    let base = Path::new(file)
                        .parent()
                        .map(|p| p.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    let full = format!("{base}/{path}");
                    let below = full.trim_end_matches(".rs").to_string();
                    (full, below)
                }
                None => {
                    let flat = format!("{children}/{name}.rs");
                    if self.root.join(&flat).is_file() {
                        (flat, format!("{children}/{name}"))
                    } else {
                        (
                            format!("{children}/{name}/mod.rs"),
                            format!("{children}/{name}"),
                        )
                    }
                }
            };
            self.add_file(child, path, grandchildren)?;
        }
        Ok(())
    }

    /// The file of the longest prefix of `segments` that names a module, and
    /// that prefix's length.
    fn resolve(&self, segments: &[String]) -> (String, usize) {
        for len in (0..=segments.len()).rev() {
            if let Some(file) = self.modules.get(&segments[..len]) {
                return (file.clone(), len);
            }
        }
        ("src/lib.rs".to_string(), 0)
    }
}

struct Workspace {
    crates: BTreeMap<String, Krate>,
}

impl Workspace {
    fn load(root: &Path) -> Result<Self, String> {
        let mut crates = BTreeMap::new();
        for (name, dir) in CRATES {
            crates.insert(name.to_string(), Krate::load(root, dir)?);
        }
        Ok(Self { crates })
    }

    /// Resolves a host's full `use` path to its module file.
    fn mount(&self, path: &str) -> Result<(String, String), String> {
        let segments: Vec<String> = path.split("::").map(str::to_string).collect();
        let Some(krate) = segments.first().and_then(|name| self.crates.get(name)) else {
            return Err(format!("{path}: not an rv2_kit:: or rv2_affect:: path"));
        };
        let rest = &segments[1..];
        let (file, len) = krate.resolve(rest);
        if len == 0 {
            return Err(format!("{path}: names no module file"));
        }
        if len == rest.len() {
            return Err(format!("{path}: is a module; name the item it mounts"));
        }
        Ok((segments[0].clone(), file))
    }

    /// The (crate, file) a reach path from `file` in `krate` leads to.
    fn follow(&self, krate: &str, file: &str, reach: &kit_scan::Reach) -> Option<(String, String)> {
        let own = self.crates.get(krate)?;
        let mut module = own.file_module.get(file)?.clone();
        module.extend(reach.inline.iter().cloned());
        let mut segments = reach.path.iter().peekable();
        let target_crate = match segments.peek().map(|s| s.as_str()) {
            Some("crate") => {
                segments.next();
                module.clear();
                krate.to_string()
            }
            Some("self") => {
                segments.next();
                krate.to_string()
            }
            Some("super") => {
                while segments.peek().map(|s| s.as_str()) == Some("super") {
                    segments.next();
                    module.pop();
                }
                krate.to_string()
            }
            Some(name) if self.crates.contains_key(name) => {
                let name = name.to_string();
                segments.next();
                module.clear();
                name
            }
            _ => return None,
        };
        module.extend(segments.cloned());
        let (target, _) = self.crates.get(&target_crate)?.resolve(&module);
        Some((target_crate, target))
    }
}

fn kit_path(krate: &Krate, file: &str) -> String {
    format!("{}/{file}", krate.dir)
}

fn names(set: impl IntoIterator<Item = String>) -> String {
    let joined: Vec<String> = set.into_iter().collect();
    if joined.is_empty() {
        "-".to_string()
    } else {
        joined.join(",")
    }
}

fn rust_files(dir: &Path, into: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        if path.is_dir() {
            rust_files(&path, into)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            into.push(path);
        }
    }
    Ok(())
}

/// The full report for `inputs`, plus the island sources under `islands`.
pub fn report(root: &Path, inputs: &[String], islands: Option<&Path>) -> Result<String, String> {
    let workspace = Workspace::load(root)?;
    let mut inputs: Vec<String> = inputs.to_vec();
    let mut island_lines = Vec::new();

    if let Some(dir) = islands {
        let mut files = Vec::new();
        rust_files(dir, &mut files)?;
        files.sort();
        let mut found = BTreeSet::new();
        let mut scanned = Vec::new();
        let mut consts = BTreeSet::new();
        for file in &files {
            let code = std::fs::read_to_string(file)
                .map_err(|error| format!("{}: {error}", file.display()))?;
            let first = kit_scan::scan(&code, &BTreeSet::new())
                .map_err(|error| format!("{}: {error}", file.display()))?;
            consts.extend(first.asset_consts.iter().cloned());
            scanned.push((file, code, first));
        }
        for (file, code, first) in scanned {
            let scan = kit_scan::scan(&code, &consts)
                .map_err(|error| format!("{}: {error}", file.display()))?;
            for path in &first.uses {
                if path
                    .first()
                    .is_some_and(|root| workspace.crates.contains_key(root))
                {
                    found.insert(path.join("::"));
                }
            }
            let rel = file
                .strip_prefix(dir)
                .unwrap_or(file)
                .to_string_lossy()
                .replace('\\', "/");
            island_lines.push(format!(
                "island {rel} evals={} url_sinks={}",
                scan.evals, scan.url_sinks
            ));
        }
        for path in found {
            if !inputs.contains(&path) {
                inputs.push(path);
            }
        }
    }
    if inputs.is_empty() {
        return Err("kit-reach: no paths given".to_string());
    }

    let mut out = String::new();
    let mut queue = VecDeque::new();
    for input in &inputs {
        let (krate, file) = workspace.mount(input)?;
        out.push_str(&format!(
            "mount {input} {}\n",
            kit_path(&workspace.crates[&krate], &file)
        ));
        queue.push_back((krate, file));
    }

    let mut reached: BTreeMap<String, Scan> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    while let Some((krate_name, file)) = queue.pop_front() {
        if !seen.insert((krate_name.clone(), file.clone())) {
            continue;
        }
        let krate = &workspace.crates[&krate_name];
        let code = std::fs::read_to_string(krate.root.join(&file))
            .map_err(|error| format!("{}: {error}", kit_path(krate, &file)))?;
        let scan = kit_scan::scan(&code, &krate.asset_consts)
            .map_err(|error| format!("{}: {error}", kit_path(krate, &file)))?;
        for reach in &scan.reach {
            if let Some(next) = workspace.follow(&krate_name, &file, reach)
                && !seen.contains(&next)
            {
                queue.push_back(next);
            }
        }
        reached.insert(kit_path(krate, &file), scan);
    }

    for (path, scan) in &reached {
        out.push_str(&format!(
            "kit {path} evals={} raw_html={} url_sinks={} style_vars={} sheets={}\n",
            scan.evals,
            scan.raw_html,
            scan.url_sinks,
            names(scan.style_vars.iter().cloned()),
            names(scan.sheets.iter().cloned()),
        ));
    }
    for line in island_lines {
        out.push_str(&line);
        out.push('\n');
    }
    Ok(out)
}

/// `cargo xtask kit-reach [--islands <dir>] <path>…`
pub fn run(root: &Path, args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut inputs = Vec::new();
    let mut islands = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if arg == "--islands" {
            islands = Some(PathBuf::from(
                args.next().ok_or("--islands needs a directory")?,
            ));
        } else {
            inputs.push(arg.clone());
        }
    }
    print!("{}", report(root, &inputs, islands.as_deref())?);
    Ok(())
}
