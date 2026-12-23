use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use xtask::walk::{self, Kind};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "rv2-walk-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(path.join("b/empty")).unwrap();
        fs::write(path.join("b/page.html"), "").unwrap();
        fs::write(path.join(".hidden"), "").unwrap();
        fs::write(path.join("a.js"), "").unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn entries_are_relative_sorted_and_list_each_directory_before_its_contents() {
    let scratch = Scratch::new();
    let listed: Vec<(PathBuf, Kind)> = walk::entries(&scratch.0)
        .unwrap()
        .into_iter()
        .map(|entry| (entry.relative, entry.kind))
        .collect();
    assert_eq!(
        listed,
        [
            (PathBuf::from(".hidden"), Kind::File),
            (PathBuf::from("a.js"), Kind::File),
            (PathBuf::from("b"), Kind::Dir),
            (PathBuf::from("b/empty"), Kind::Dir),
            (PathBuf::from("b/page.html"), Kind::File),
        ]
    );
}

#[cfg(unix)]
#[test]
fn a_symlink_is_reported_and_not_followed() {
    let scratch = Scratch::new();
    std::os::unix::fs::symlink(scratch.0.join("b"), scratch.0.join("link")).unwrap();
    let entries = walk::entries(&scratch.0).unwrap();
    let link: Vec<_> = entries
        .iter()
        .filter(|entry| entry.relative.starts_with("link"))
        .collect();
    assert_eq!(link.len(), 1);
    assert_eq!(link[0].kind, Kind::Symlink);
}

#[test]
fn files_filters_by_extension_and_keeps_paths_under_the_root() {
    let scratch = Scratch::new();
    assert_eq!(
        walk::files(&scratch.0, Some("html")).unwrap(),
        [scratch.0.join("b/page.html")]
    );
    let all = walk::files(&scratch.0, None).unwrap();
    assert_eq!(all.len(), 3);
    assert!(
        all.iter()
            .all(|path| path.starts_with(Path::new(&scratch.0)))
    );
}
