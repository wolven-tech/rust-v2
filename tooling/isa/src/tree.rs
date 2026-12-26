//! Where source text comes from: the working tree, or one commit of a
//! repository (006, "Retrofit": the audit reads `git show <ref>:<path>`, so a
//! dirty checkout cannot skew it).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// A read-only view of a repository's files, addressed by paths relative to
/// its root.
pub trait Tree {
    /// The file's text, or `None` when there is no such file.
    fn read(&self, path: &Path) -> Option<String>;
    /// The names of the directories directly under `dir`, sorted.
    fn dirs(&self, dir: &Path) -> Vec<String>;
    fn is_file(&self, path: &Path) -> bool {
        self.read(path).is_some()
    }
}

/// The working tree under `root`.
pub struct Fs {
    pub root: PathBuf,
}

impl Fs {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }
}

impl Tree for Fs {
    fn read(&self, path: &Path) -> Option<String> {
        std::fs::read_to_string(self.root.join(path)).ok()
    }

    fn dirs(&self, dir: &Path) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(self.root.join(dir)) else {
            return Vec::new();
        };
        let names: BTreeSet<String> = entries
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .filter_map(|e| e.file_name().to_str().map(str::to_string))
            .collect();
        names.into_iter().collect()
    }

    fn is_file(&self, path: &Path) -> bool {
        self.root.join(path).is_file()
    }
}
