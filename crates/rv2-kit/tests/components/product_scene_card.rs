use crate::common::{count, render, rule_body};
use dioxus::prelude::*;
use rv2_kit::components::product_scene_card::{
    Availability, CardLink, HeadingLevel, ProductSceneCard, ProductSceneGrid, SceneArt,
    sprite_style,
};

#[test]
fn a_sprite_tile_is_scaled_to_the_grid_and_offset_to_its_cell() {
    let art = SceneArt::tile("/scenes.webp", 4, 4, 2, 1);
    assert_eq!(
        sprite_style(&art),
        "width: 400%; height: 400%; left: -200%; top: -100%;"
    );
}

#[test]
fn a_tile_outside_the_grid_is_clamped_to_the_last_cell() {
    let art = SceneArt::tile("/scenes.webp", 4, 4, 9, 7);
    assert_eq!(
        sprite_style(&art),
        "width: 400%; height: 400%; left: -300%; top: -300%;"
    );
    let single = SceneArt::single("/one.png");
    assert_eq!(
        sprite_style(&single),
        "width: 100%; height: 100%; left: -0%; top: -0%;"
    );
}

fn labelled_app() -> Element {
    rsx! {
        ProductSceneGrid { label: "Products",
            ProductSceneCard {
                name: "Viewing Ledger",
                promise: "Record and compare property viewings.",
                scene: SceneArt::tile("/scenes.webp", 4, 4, 1, 0),
                scene_label: "A house above a checklist".to_string(),
                audience: "Home buyers".to_string(),
                status: (Availability::Live, "Live".to_string()),
                primary: CardLink { label: "Open product".into(), href: "https://viewingledger.com".into(), external: true },
                secondary: vec![CardLink { label: "Guide".into(), href: "/guide".into(), external: false }],
                footnote: "Made by Wolven Tech".to_string(),
            }
        }
    }
}

#[test]
fn a_labelled_card_renders_every_part_in_reading_order() {
    let html = render(labelled_app);
    assert!(html.contains(r#"aria-label="Products""#));
    assert!(html.contains(r#"role="img""#));
    assert!(html.contains(r#"aria-label="A house above a checklist""#));
    // Only the two link arrows are hidden; the labelled scene is not.
    assert_eq!(count(&html, r#"aria-hidden="true""#), 2);
    assert!(html.contains(r#"data-availability="live""#));
    let order = [
        "kit-psc__scene",
        "Home buyers",
        "<h3",
        "Record and compare",
        "Open product",
        "Guide",
        "Made by Wolven Tech",
    ];
    let positions: Vec<usize> = order
        .iter()
        .map(|part| html.find(part).unwrap_or_else(|| panic!("missing {part}")))
        .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{html}");
}

#[test]
fn only_external_links_open_a_new_tab_without_an_opener() {
    let html = render(labelled_app);
    assert_eq!(count(&html, r#"target="_blank""#), 1);
    assert_eq!(count(&html, r#"rel="noopener noreferrer""#), 1);
    assert!(html.contains(r#"href="/guide""#));
}

fn bare_app() -> Element {
    rsx! {
        ProductSceneCard {
            name: "Offer Evidence",
            promise: "Keep listing terms and evidence together.",
            scene: SceneArt::single("/offer.png"),
            heading: HeadingLevel::H2,
        }
    }
}

#[test]
fn an_unlabelled_scene_is_decorative_and_the_heading_level_follows_the_prop() {
    let html = render(bare_app);
    assert!(html.contains(r#"aria-hidden="true""#));
    assert!(!html.contains(r#"role="img""#));
    assert!(html.contains("<h2"));
    assert!(!html.contains("<h3"));
    assert!(!html.contains("kit-psc__links"));
}

#[test]
fn the_lean_and_lift_run_only_without_a_reduced_motion_preference() {
    let css = include_str!("../../assets/product-scene-card.css");
    let (base, motion) = css
        .split_once("@media (prefers-reduced-motion: no-preference)")
        .expect("motion is opt-in");
    assert!(!base.contains("rotateX(6deg)"));
    assert!(!base.contains("translateY(-4px)"));
    assert!(motion.contains("rotateX(6deg)"));
    assert!(rule_body(css, ".kit-psc__art {").contains("max-width: none"));
}

#[test]
fn the_grid_stacks_by_its_own_width_and_never_exceeds_two_columns() {
    let css = include_str!("../../assets/product-scene-card.css");
    let grid = rule_body(css, ".kit-psc-grid {");
    assert!(grid.contains("auto-fit"));
    assert!(grid.contains("(100% - var(--kit-space-5)) / 2"));
    assert!(!css.contains("@media (max-width"));
}
