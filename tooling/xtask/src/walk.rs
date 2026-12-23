//! Recursive directory listing shared by the staging, bundle and kit scans.

use std::fs;
use std::path::{Path, PathBuf};

/// What an [`Entry`] is, read without following symlinks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Dir,
    File,
    Symlink,
    /// A socket, FIFO or device.
    Other,
}

#[derive(Debug)]
pub struct Entry {
    /// Relative to the walked root.
    pub relative: PathBuf,
    pub kind: Kind,
}

/// Every entry under `root`, hidden ones included, relative to it and sorted,
/// so a directory always precedes its contents. Directories are descended;
/// symlinks are reported, never followed.
pub fn entries(root: &Path) -> std::io::Result<Vec<Entry>> {
    let mut found = Vec::new();
    collect(root, Path::new(""), &mut found)?;
    found.sort_by(|left, right| left.relative.cmp(&right.relative));
    Ok(found)
}

/// Every non-directory under `root` whose extension is `extension` (every one
/// when `None`), as a path under `root`, sorted. A symlink counts as a file.
pub fn files(root: &Path, extension: Option<&str>) -> std::io::Result<Vec<PathBuf>> {
    Ok(entries(root)?
        .into_iter()
        .filter(|entry| entry.kind != Kind::Dir)
        .filter(|entry| {
            extension
                .is_none_or(|wanted| entry.relative.extension().is_some_and(|ext| ext == wanted))
        })
        .map(|entry| root.join(entry.relative))
        .collect())
}

fn collect(root: &Path, relative: &Path, into: &mut Vec<Entry>) -> std::io::Result<()> {
    for entry in fs::read_dir(root.join(relative))? {
        let entry = entry?;
        let relative = relative.join(entry.file_name());
        let ty = entry.file_type()?;
        let kind = if ty.is_symlink() {
            Kind::Symlink
        } else if ty.is_dir() {
            Kind::Dir
        } else if ty.is_file() {
            Kind::File
        } else {
            Kind::Other
        };
        if kind == Kind::Dir {
            collect(root, &relative, into)?;
        }
        into.push(Entry { relative, kind });
    }
    Ok(())
}
