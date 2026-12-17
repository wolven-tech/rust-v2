use crate::kit::Item;
use crate::kit::illustrations::glyph;
use dioxus::prelude::*;

fn composer() -> rv2_kit::illustrations::inspected_composer_scene::Composer {
    rv2_kit::illustrations::inspected_composer_scene::Composer {
        message: "Draft the release notes for version 3".to_string(),
        mode_label: "Auto".to_string(),
    }
}

#[component]
pub fn ComposerDemo() -> Element {
    use rv2_kit::illustrations::inspected_composer_scene::InspectedComposerScene;
    rsx! {
        Item { slug: "inspected-composer-scene", name: "InspectedComposerScene",
            InspectedComposerScene {
                composer: composer(),
                connected_apps: vec![glyph(), glyph(), glyph()],
                interactive: true,
            }
        }
    }
}
