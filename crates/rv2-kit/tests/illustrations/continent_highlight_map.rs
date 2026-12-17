use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::illustrations::continent_highlight_map::{
    BandStyle, ContinentHighlightMap, LandPiece, MapRegion, RegionStep, polygons_path,
    region_for_land, region_land, step_region_index,
};

#[test]
fn phone_region_list_opens_as_a_bottom_sheet_only_when_drawn() {
    let css = include_str!("../../assets/continent-highlight-map.css");
    let phone = &css[css.find("(max-width: 640px)").expect("phone block")..];
    assert!(phone.contains("position: fixed;"));
    assert!(phone.contains("bottom: 0;"));
    assert!(css.contains(".kit-map__list {\n  position: absolute;"));
}

fn square(x: f64, y: f64) -> Vec<(f64, f64)> {
    vec![(x, y), (x + 10.0, y), (x + 10.0, y + 10.0), (x, y + 10.0)]
}

fn map_regions() -> Vec<MapRegion> {
    vec![
        MapRegion {
            id: "europe".to_string(),
            label: "Europe".to_string(),
            geometry_ref: "europe".to_string(),
        },
        MapRegion {
            id: "americas".to_string(),
            label: "Americas".to_string(),
            geometry_ref: "americas".to_string(),
        },
    ]
}

fn map_land() -> Vec<LandPiece> {
    vec![
        LandPiece {
            geometry_ref: "americas".to_string(),
            polygons: vec![square(100.0, 100.0), square(200.0, 100.0)],
        },
        LandPiece {
            geometry_ref: "europe".to_string(),
            polygons: vec![square(500.0, 80.0)],
        },
    ]
}

#[test]
fn region_names_its_land_piece_and_paths_close() {
    let regions = map_regions();
    let land = map_land();
    assert_eq!(
        region_land(&regions, &land, "americas").map(|p| p.polygons.len()),
        Some(2)
    );
    assert!(region_land(&regions, &land, "missing").is_none());
    assert_eq!(
        region_for_land(&regions, "europe").map(|r| r.id.as_str()),
        Some("europe")
    );
    let d = polygons_path(&[square(0.0, 0.0)]);
    assert_eq!(d, "M0.0 0.0 L10.0 0.0 L10.0 10.0 L0.0 10.0 Z");
}

#[test]
fn region_switch_steps_clamp_at_both_ends() {
    assert_eq!(step_region_index(6, 0, RegionStep::Previous), 0);
    assert_eq!(step_region_index(6, 5, RegionStep::Next), 5);
    assert_eq!(step_region_index(6, 2, RegionStep::Last), 5);
    assert_eq!(step_region_index(6, 4, RegionStep::First), 0);
}

fn map_app() -> Element {
    rsx! {
        ContinentHighlightMap {
            regions: map_regions(),
            land: map_land(),
            default_region_id: "europe",
            band_style: BandStyle::Coastal,
        }
    }
}

#[test]
fn map_is_named_by_its_selected_region_and_marks_one_highlight() {
    let html = render(map_app);
    assert!(html.contains("aria-label=\"World map, Europe highlighted\""));
    assert!(html.contains("aria-haspopup=\"listbox\""));
    assert!(html.contains("aria-expanded=\"false\""));
    assert_eq!(html.matches("data-selected=\"true\"").count(), 2);
    assert!(html.contains("Highlighted: Europe"));
    assert!(!html.contains("role=\"listbox\""));
}
