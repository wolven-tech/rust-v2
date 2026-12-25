use std::path::{Path, PathBuf};

use rv2_isa::surface::Surface;

/// A scratch crate removed on drop, so a failed assertion leaves nothing.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("rv2-isa-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The file the module at `segments` was read from, relative to `src`.
fn file_of(surface: &Surface, src: &Path, segments: &[&str]) -> PathBuf {
    let segments: Vec<String> = segments.iter().map(|s| s.to_string()).collect();
    let at = surface
        .module_at(&segments)
        .unwrap_or_else(|| panic!("no module {segments:?}"));
    surface.modules[at]
        .file
        .strip_prefix(src)
        .unwrap()
        .to_path_buf()
}

#[test]
fn a_path_attribute_in_a_non_mod_rs_file_resolves_beside_that_file() {
    let scratch = Scratch::new("surface-path-flat");
    scratch.write("src/lib.rs", "pub mod migration;\n");
    scratch.write("src/migration.rs", "pub mod model;\n");
    scratch.write(
        "src/migration/model.rs",
        "#[path = \"browser_conflicts.rs\"]\nmod browser_conflicts;\npub use browser_conflicts::*;\n",
    );
    scratch.write(
        "src/migration/browser_conflicts.rs",
        "pub struct Review;\n#[cfg(test)]\n#[path = \"browser_conflict_tests.rs\"]\nmod tests;\n",
    );
    scratch.write("src/migration/browser_conflict_tests.rs", "");
    let src = scratch.0.join("src");
    let surface = Surface::read(&src).expect("the crate reads");
    assert_eq!(
        file_of(&surface, &src, &["migration", "model", "browser_conflicts"]),
        Path::new("migration/browser_conflicts.rs")
    );
}

#[test]
fn a_path_attribute_in_a_mod_rs_file_resolves_in_its_directory() {
    let scratch = Scratch::new("surface-path-mod-rs");
    scratch.write("src/lib.rs", "pub mod shell;\n");
    scratch.write(
        "src/shell/mod.rs",
        "#[path = \"frame_view.rs\"]\npub mod frame;\n",
    );
    scratch.write("src/shell/frame_view.rs", "pub mod part;\n");
    scratch.write("src/shell/part.rs", "pub struct Part;\n");
    let src = scratch.0.join("src");
    let surface = Surface::read(&src).expect("the crate reads");
    assert_eq!(
        file_of(&surface, &src, &["shell", "frame"]),
        Path::new("shell/frame_view.rs")
    );
    assert_eq!(
        file_of(&surface, &src, &["shell", "frame", "part"]),
        Path::new("shell/part.rs"),
        "a file loaded through #[path] owns its directory, like mod.rs"
    );
}

#[test]
fn a_path_attribute_inside_an_inline_module_resolves_under_the_inline_module() {
    let scratch = Scratch::new("surface-path-inline");
    scratch.write("src/lib.rs", "pub mod views;\n");
    scratch.write(
        "src/views.rs",
        "pub mod inner {\n    #[path = \"other.rs\"]\n    pub mod leaf;\n}\n",
    );
    scratch.write("src/views/inner/other.rs", "pub struct Leaf;\n");
    let src = scratch.0.join("src");
    let surface = Surface::read(&src).expect("the crate reads");
    assert_eq!(
        file_of(&surface, &src, &["views", "inner", "leaf"]),
        Path::new("views/inner/other.rs")
    );
}
