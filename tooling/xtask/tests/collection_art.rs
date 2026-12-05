#[path = "../src/collection_art.rs"]
mod art;
#[test]
fn reviewed_images_cover_the_catalog_and_empty_release_is_refused() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert_eq!(
        art::reviewed(&root).unwrap().len(),
        2 * rv2_a2ui::catalog::COMPONENTS.len()
    );
    use std::fs;
    let output = std::env::temp_dir().join(format!("rv2-crops-{}", std::process::id()));
    fs::create_dir(&output).unwrap();
    let assets = output.join("assets");
    fs::create_dir(&assets).unwrap();
    assert!(art::stage(&root, &output).is_err());
    for file in fs::read_dir(root.join("apps/web/assets/a2ui")).unwrap() {
        let file = file.unwrap();
        fs::copy(file.path(), assets.join(file.file_name())).unwrap();
    }
    art::stage(&root, &output).unwrap();
    let button = assets.join("button-144.webp");
    let duplicate = assets.join("button-144-dxh123.webp");
    fs::copy(&button, &duplicate).unwrap();
    assert!(art::stage(&root, &output).is_err());
    let meter = assets.join("meter-144.webp");
    fs::copy(&meter, &button).unwrap();
    fs::rename(&duplicate, &meter).unwrap();
    assert!(art::stage(&root, &output).is_err());
    fs::remove_dir_all(output).unwrap();
}
