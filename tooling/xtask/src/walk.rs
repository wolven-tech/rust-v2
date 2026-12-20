//! Recursive file listing shared by the staging and kit scans.

use std::fs;
use std::path::{Path, PathBuf};

/// Every file under `root` whose extension is `extension` (every file when
/// `None`), sorted. Directories are followed; nothing else is filtered.
pub fn files(root: &Path, extension: Option<&str>) -> std::io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    collect(root, extension, &mut found)?;
    found.sort();
    Ok(found)
}

fn collect(dir: &Path, extension: Option<&str>, into: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            collect(&path, extension, into)?;
        } else if extension.is_none_or(|wanted| path.extension().is_some_and(|ext| ext == wanted)) {
            into.push(path);
        }
    }
    Ok(())
}
