use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, error::Error, fmt::Write, fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Pair = [(&'static str, &'static str); 2];

macro_rules! art {
    ($($name:ident ($x:literal,$y:literal) $small:literal $h:literal $large:literal $k:literal;)+) => {
        const CROPS: &[(&str,u32,u32,Pair)] = &[
            $((stringify!($name),$x,$y,[($small,$h),($large,$k)]),)+
        ];
    }
}
include!("../../../apps/web/src/collection/art.rs");

fn digest(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        write!(hex, "{byte:02x}").unwrap();
    }
    hex
}

pub fn reviewed(root: &Path) -> Result<BTreeSet<String>> {
    let sheet = fs::read(root.join("docs/plans/a2ui-art/study.png"))?;
    if digest(&sheet) != "8fcb75d862591db9f5a3ce51f29b591617919774b7528f980b6e6f96d2f12d30" {
        return Err("A2UI source sheet changed".into());
    }
    let mut names: BTreeSet<_> = rv2_a2ui::catalog::COMPONENTS
        .iter()
        .map(|s| s.name)
        .collect();
    let mut hashes = BTreeSet::new();
    for &(name, x, y, pair) in CROPS {
        if !names.remove(name) || x > 1254 - 298 || y > 1254 - 298 {
            return Err(format!("invalid crop for {name}").into());
        }
        for ((file, expected), size) in pair.into_iter().zip([144_u16, 288]) {
            if file != format!("/assets/a2ui/{}-{size}.webp", name.to_ascii_lowercase()) {
                return Err(format!("unexpected artwork path for {name}").into());
            }
            let bytes = fs::read(root.join(format!("apps/web{file}")))?;
            let hash = digest(&bytes);
            if bytes.len() < 30
                || bytes.len() > 24 * 1024
                || &bytes[..4] != b"RIFF"
                || &bytes[8..16] != b"WEBPVP8 "
                || bytes[26..28] != size.to_le_bytes()
                || bytes[28..30] != size.to_le_bytes()
                || hash != expected
                || !hashes.insert(hash)
            {
                return Err(format!("invalid artwork {file}").into());
            }
        }
    }
    if !names.is_empty() {
        return Err(format!("missing artwork for {names:?}").into());
    }
    Ok(hashes)
}

/// Dioxus 0.7 re-encodes WebP as lossless. Only known encodings can be
/// replaced, and only inside the staging tree after unreachable files are pruned.
pub fn stage(root: &Path, output: &Path) -> Result<()> {
    reviewed(root)?;
    let mut expected = std::collections::BTreeMap::new();
    for &(_, _, _, pair) in CROPS {
        for (file, hash) in pair {
            expected.insert(Path::new(file).file_stem().unwrap().to_str().unwrap(), hash);
        }
    }
    let mut seen = BTreeSet::new();
    for entry in fs::read_dir(output.join("assets"))? {
        let file = entry?.path();
        if file.extension().is_some_and(|x| x == "webp") {
            let stem = file
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or("invalid asset name")?;
            let name = stem.split_once("-dxh").map_or(stem, |(base, _)| base);
            let Some(hash) = expected.get(name) else {
                continue;
            };
            if !seen.insert(name.to_owned()) || !fs::symlink_metadata(&file)?.is_file() {
                return Err(format!("unexpected or duplicate release artwork for {name}").into());
            }
            let actual = digest(&fs::read(&file)?);
            if actual != *hash {
                let entry = format!("{actual}  {name}");
                if !include_str!("collection-dx.sha256")
                    .lines()
                    .any(|line| line == entry)
                {
                    return Err(format!("unexpected encoding for {name}").into());
                }
                fs::copy(
                    root.join(format!("apps/web/assets/a2ui/{name}.webp")),
                    &file,
                )?;
                if digest(&fs::read(&file)?) != *hash {
                    return Err(format!("staged artwork mismatch for {name}").into());
                }
            }
        }
    }
    if seen.len() != expected.len() {
        return Err(format!(
            "{} reviewed WebPs absent from release",
            expected.len() - seen.len()
        )
        .into());
    }
    Ok(())
}
