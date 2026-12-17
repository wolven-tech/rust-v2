use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn MapDemo() -> Element {
    use rv2_kit::illustrations::continent_highlight_map::{ContinentHighlightMap, MapRegion};
    let mut chosen = use_signal(|| "europe".to_string());
    let regions = vec![
        MapRegion {
            id: "europe".into(),
            label: "Europe".into(),
            geometry_ref: "europe".into(),
        },
        MapRegion {
            id: "africa".into(),
            label: "Africa".into(),
            geometry_ref: "africa".into(),
        },
        MapRegion {
            id: "asia".into(),
            label: "Asia".into(),
            geometry_ref: "asia".into(),
        },
        MapRegion {
            id: "north-america".into(),
            label: "North America".into(),
            geometry_ref: "north-america".into(),
        },
        MapRegion {
            id: "south-america".into(),
            label: "South America".into(),
            geometry_ref: "south-america".into(),
        },
        MapRegion {
            id: "oceania".into(),
            label: "Oceania".into(),
            geometry_ref: "oceania".into(),
        },
    ];
    let land = sample_land();
    rsx! {
        Item { slug: "continent-highlight-map", name: "ContinentHighlightMap",
            ContinentHighlightMap {
                regions: regions.clone(),
                land: land.clone(),
                selected_region_id: chosen(),
                on_region_change: move |id: String| chosen.set(id),
                show_legend: true,
            }
            div { class: "gl-out", "data-out": "continent-highlight-map", {chosen()} }
        }
    }
}

/// Simplified original outlines, as (longitude, latitude) in degrees; drawn to the map's 1000 x 500 space.
fn sample_land() -> Vec<rv2_kit::illustrations::continent_highlight_map::LandPiece> {
    use rv2_kit::illustrations::continent_highlight_map::LandPiece;
    let geo = |points: &[(f64, f64)]| -> Vec<(f64, f64)> {
        points
            .iter()
            .map(|(lon, lat)| ((lon + 180.0) / 360.0 * 1000.0, (90.0 - lat) / 180.0 * 500.0))
            .collect()
    };
    let north_america = geo(&[
        (-168.0, 66.0),
        (-141.0, 70.0),
        (-120.0, 72.0),
        (-95.0, 73.0),
        (-82.0, 69.0),
        (-72.0, 62.0),
        (-62.0, 58.0),
        (-56.0, 52.0),
        (-65.0, 44.0),
        (-70.0, 42.0),
        (-76.0, 35.0),
        (-81.0, 31.0),
        (-80.0, 25.0),
        (-83.0, 29.0),
        (-89.0, 30.0),
        (-97.0, 27.0),
        (-97.0, 19.0),
        (-92.0, 18.0),
        (-88.0, 21.0),
        (-84.0, 15.0),
        (-80.0, 9.0),
        (-86.0, 13.0),
        (-95.0, 16.0),
        (-105.0, 20.0),
        (-110.0, 24.0),
        (-114.0, 31.0),
        (-118.0, 34.0),
        (-124.0, 40.0),
        (-124.0, 48.0),
        (-130.0, 55.0),
        (-141.0, 60.0),
        (-152.0, 59.0),
        (-165.0, 61.0),
    ]);
    let greenland = geo(&[
        (-73.0, 78.0),
        (-60.0, 82.0),
        (-30.0, 83.0),
        (-20.0, 75.0),
        (-22.0, 70.0),
        (-40.0, 64.0),
        (-50.0, 62.0),
        (-55.0, 70.0),
        (-68.0, 76.0),
    ]);
    let south_america = geo(&[
        (-80.0, 9.0),
        (-72.0, 12.0),
        (-62.0, 11.0),
        (-50.0, 0.0),
        (-35.0, -5.0),
        (-39.0, -14.0),
        (-41.0, -22.0),
        (-48.0, -26.0),
        (-58.0, -35.0),
        (-65.0, -42.0),
        (-68.0, -52.0),
        (-72.0, -54.0),
        (-75.0, -47.0),
        (-73.0, -38.0),
        (-71.0, -27.0),
        (-70.0, -18.0),
        (-76.0, -14.0),
        (-81.0, -5.0),
    ]);
    let europe = geo(&[
        (-9.0, 43.0),
        (-9.0, 37.0),
        (-2.0, 36.0),
        (3.0, 42.0),
        (8.0, 44.0),
        (12.0, 44.0),
        (16.0, 38.0),
        (18.0, 40.0),
        (14.0, 46.0),
        (23.0, 36.0),
        (26.0, 41.0),
        (29.0, 45.0),
        (33.0, 46.0),
        (40.0, 47.0),
        (38.0, 50.0),
        (30.0, 56.0),
        (28.0, 60.0),
        (22.0, 60.0),
        (18.0, 59.0),
        (12.0, 56.0),
        (9.0, 58.0),
        (5.0, 60.0),
        (14.0, 67.0),
        (25.0, 71.0),
        (40.0, 67.0),
        (40.0, 62.0),
        (30.0, 60.0),
    ]);
    let africa = geo(&[
        (-17.0, 21.0),
        (-13.0, 28.0),
        (-6.0, 36.0),
        (10.0, 37.0),
        (20.0, 32.0),
        (32.0, 31.0),
        (35.0, 28.0),
        (43.0, 12.0),
        (51.0, 12.0),
        (40.0, -3.0),
        (40.0, -15.0),
        (35.0, -24.0),
        (27.0, -34.0),
        (18.0, -35.0),
        (12.0, -18.0),
        (13.0, -5.0),
        (9.0, 4.0),
        (-8.0, 4.0),
        (-17.0, 14.0),
    ]);
    let asia = geo(&[
        (26.0, 41.0),
        (29.0, 45.0),
        (40.0, 47.0),
        (60.0, 70.0),
        (100.0, 78.0),
        (140.0, 72.0),
        (176.0, 66.0),
        (170.0, 60.0),
        (155.0, 56.0),
        (140.0, 48.0),
        (130.0, 42.0),
        (122.0, 40.0),
        (122.0, 30.0),
        (108.0, 21.0),
        (100.0, 13.0),
        (103.0, 2.0),
        (98.0, 8.0),
        (92.0, 22.0),
        (80.0, 8.0),
        (72.0, 20.0),
        (58.0, 25.0),
        (52.0, 26.0),
        (45.0, 40.0),
        (36.0, 36.0),
        (30.0, 36.0),
        (26.0, 39.0),
    ]);
    let oceania = geo(&[
        (114.0, -22.0),
        (122.0, -18.0),
        (131.0, -12.0),
        (137.0, -12.0),
        (142.0, -11.0),
        (146.0, -19.0),
        (153.0, -26.0),
        (150.0, -37.0),
        (141.0, -38.0),
        (131.0, -31.0),
        (115.0, -34.0),
    ]);
    vec![
        LandPiece {
            geometry_ref: "south-america".into(),
            polygons: vec![south_america],
        },
        LandPiece {
            geometry_ref: "north-america".into(),
            polygons: vec![north_america, greenland],
        },
        LandPiece {
            geometry_ref: "europe".into(),
            polygons: vec![europe],
        },
        LandPiece {
            geometry_ref: "africa".into(),
            polygons: vec![africa],
        },
        LandPiece {
            geometry_ref: "asia".into(),
            polygons: vec![asia],
        },
        LandPiece {
            geometry_ref: "oceania".into(),
            polygons: vec![oceania],
        },
    ]
}
