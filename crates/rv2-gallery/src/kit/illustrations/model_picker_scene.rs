use crate::kit::Item;
use dioxus::prelude::*;

/// Our own placeholder shapes for model rows, one per index: circle, diamond, triangle, square,
/// star, hexagon, ring. They are not vendor marks.
fn shape_mark(index: usize) -> Element {
    let (d, rule) = match index % 7 {
        0 => ("M8 3a5 5 0 1 0 0.01 0Z", "nonzero"),
        1 => ("M8 2.5 13.5 8 8 13.5 2.5 8Z", "nonzero"),
        2 => ("M8 2.5 13.5 13 2.5 13Z", "nonzero"),
        3 => ("M3 3h10v10H3Z", "nonzero"),
        4 => (
            "M8 2 9.8 6.1 14.2 6.5 10.9 9.4 11.9 13.8 8 11.5 4.1 13.8 5.1 9.4 1.8 6.5 6.2 6.1Z",
            "nonzero",
        ),
        5 => (
            "M8 2.2 13.3 5.1 13.3 10.9 8 13.8 2.7 10.9 2.7 5.1Z",
            "nonzero",
        ),
        _ => (
            "M8 3a5 5 0 1 0 0.01 0Z M8 5.5a2.5 2.5 0 1 1 0.01 0Z",
            "evenodd",
        ),
    };
    rsx! {
        svg { class: "gl-glyph", "viewBox": "0 0 16 16", width: "14", height: "14", "aria-hidden": "true",
            path { d, fill: "currentColor", "fill-rule": rule }
        }
    }
}

#[component]
pub fn ModelPickerDemo() -> Element {
    use rv2_kit::illustrations::model_picker_scene::{ModelGroup, ModelOption, ModelPickerScene};
    let names = [
        ("flash", "Flash 2"),
        ("deep", "Deep reason"),
        ("large", "Large context"),
        ("compact", "Compact 3"),
        ("vision", "Vision pro"),
        ("code", "Code mini"),
        ("legacy", "Legacy v1"),
    ];
    let groups = vec![ModelGroup {
        label: "Fast models".to_string(),
        models: names
            .iter()
            .enumerate()
            .map(|(index, (id, name))| ModelOption {
                id: id.to_string(),
                name: name.to_string(),
                vendor_mark: Some(shape_mark(index)),
                available: true,
            })
            .collect(),
    }];
    let mut chosen = use_signal(|| "deep".to_string());
    rsx! {
        Item { slug: "model-picker-scene", name: "ModelPickerScene",
            div { style: "width: min(100%, 560px); margin: 0 auto;",
                ModelPickerScene {
                    groups: groups.clone(),
                    default_id: "deep",
                    on_select: move |id: String| chosen.set(id),
                }
            }
            div { class: "gl-row",
                ModelPickerScene {
                    groups: groups.clone(),
                    popover: true,
                    on_select: move |id: String| chosen.set(id),
                }
            }
            div { class: "gl-out", "data-out": "model-picker-scene", {chosen()} }
        }
    }
}
