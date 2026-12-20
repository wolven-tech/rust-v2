use crate::kit::Item;
use dioxus::prelude::*;

/// A 2 by 2 sprite of flat isometric blocks, one tile per demo card.
const SPRITE: &str = "data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 200 200'><g fill='%2394a3b8'><path d='M50 30l30 15v30l-30 15-30-15V45z'/><path d='M150 25l25 12v40l-25 12-25-12V37z' fill='%2364748b'/><path d='M50 125l35 18-35 18-35-18z' fill='%2387a878'/><path d='M50 150l35 18-35 18-35-18z' fill='%23c2410c' opacity='.7'/><path d='M150 130l20 10v30l-20 10-20-10v-30z' fill='%23475569'/></g></svg>";

#[component]
pub fn ProductSceneCardDemo() -> Element {
    use rv2_kit::components::product_scene_card::{
        Availability, CardLink, ProductSceneCard, ProductSceneGrid, SceneArt,
    };
    rsx! {
        Item { slug: "product-scene-card", name: "ProductSceneCard",
            ProductSceneGrid { label: "Product portfolio",
                ProductSceneCard {
                    name: "Harbour Ledger",
                    promise: "Log every berth booking and see which nights are still open.",
                    scene: SceneArt::tile(SPRITE, 2, 2, 0, 0),
                    scene_label: "A single block on a plinth".to_string(),
                    audience: "Small marina operators".to_string(),
                    status: (Availability::Live, "Live".to_string()),
                    primary: CardLink { label: "Open product".into(), href: "https://example.com".into(), external: true },
                    secondary: vec![CardLink { label: "Worked example".into(), href: "#example".into(), external: false }],
                }
                ProductSceneCard {
                    name: "Orchard Planner",
                    promise: "Plan one season of planting against the frost dates for your plot.",
                    scene: SceneArt::tile(SPRITE, 2, 2, 1, 0),
                    audience: "Community orchards".to_string(),
                    status: (Availability::Pilot, "Pilot".to_string()),
                    primary: CardLink { label: "Join the pilot".into(), href: "https://example.com".into(), external: true },
                }
                ProductSceneCard {
                    name: "Studio Rota",
                    promise: "Share studio hours fairly across members and record every swap.",
                    scene: SceneArt::tile(SPRITE, 2, 2, 0, 1),
                    audience: "Shared art studios".to_string(),
                    status: (Availability::InReview, "In review".to_string()),
                }
                ProductSceneCard {
                    name: "Ferry Notes",
                    promise: "Keep crossing times and delays for one route in a single record.",
                    scene: SceneArt::tile(SPRITE, 2, 2, 1, 1),
                    audience: "Island commuters".to_string(),
                    status: (Availability::InDevelopment, "In development".to_string()),
                    footnote: "No sign-up yet".to_string(),
                }
            }
        }
    }
}
