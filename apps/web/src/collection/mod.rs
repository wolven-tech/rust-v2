mod model;

use crate::PUBLIC_PRODUCT_NAME;
use crate::head::DiscoveryHead;
use crate::shell::Shell;
use dioxus::prelude::*;
use model::Preview;
use rv2_a2ui_dioxus::{A2uiSurface, Edit};
use wasm_bindgen::JsCast;

macro_rules! art {
    ($($name:ident ($x:literal,$y:literal) $small:literal $h:literal $large:literal $k:literal;)+) => {
        fn art(name: &str) -> (Asset,Asset) {
            match name {
                $(stringify!($name) => (asset!($small),asset!($large)),)+
                _ => unreachable!("validated catalog name")
            }
        }
    }
}
include!("art.rs");

const GROUPS: &[(&str, &[&str])] = &[
    ("Input", &["Button", "TextField", "UnitField"]),
    ("Reading", &["Heading", "Text", "Callout", "Stamp"]),
    ("Layout", &["Card", "Column", "Grid"]),
    ("Output", &["Meter", "StatStrip", "ResultPanel"]),
];

fn document() -> Option<web_sys::Document> {
    web_sys::window()?.document()
}

fn transfer_focus(from: &str, to: &str) {
    let Some(doc) = document() else { return };
    if doc
        .get_element_by_id(from)
        .is_some_and(|e| e.client_width() == 0)
        && let Ok(Some(target)) = doc.query_selector(to)
        && let Some(el) = target.dyn_ref::<web_sys::HtmlElement>()
    {
        let _ = el.focus();
    }
}

#[component]
pub(super) fn Collection() -> Element {
    let (mut current, mut surfaces) = use_hook(|| {
        let (preview, store) = Preview::open("Button", 0).expect("validated default example");
        (Signal::new(preview), Signal::new(store))
    });
    let mut ready = use_signal(|| false);
    use_effect(move || ready.set(true));
    let mut failure = use_signal(String::new);
    let mut select = move |name: &str| {
        let generation = current.peek().generation + 1;
        match Preview::open(name, generation) {
            Ok((preview, store)) => {
                surfaces.set(store);
                current.set(preview);
                failure.set(String::new());
            }
            Err(reason) => failure.set(format!("{name} · {reason}")),
        }
    };
    let on_edit = move |edit: Edit| {
        let restore = current.write().edit(&mut surfaces.write(), &edit);
        if let Some(value) = restore
            && let Some(el) = document()
                .and_then(|d| d.get_element_by_id(&format!("a2ui-{}-field", edit.surface_id)))
            && let Some(input) = el.dyn_ref::<web_sys::HtmlInputElement>()
        {
            input.set_value(&value);
        }
    };
    let preview = current.read();
    let name = preview.spec.name;
    let (small, large) = art(name);
    let options = GROUPS
        .iter()
        .flat_map(|(_, group)| group.iter().map(|s| (s.to_string(), s.to_string())))
        .collect();
    rsx! {
        DiscoveryHead {
            title: format!("A2UI collection | {PUBLIC_PRODUCT_NAME}"),
            description: "Explore thirteen A2UI components. Try a print job and inspect the messages that render it."
                .to_string(),
            path: "/a2ui",
        }
        document::Stylesheet { href: asset!("/assets/collection.css") }
        div { class: "print-shop",
            Shell { current: "kit",
                fieldset { class: "collection", disabled: !ready(),
                    rv2_ui::Heading { level: 1, "A2UI collection" }
                    p { class: "catalog-note", "13 components · Local print-shop examples" }
                    noscript { "Enable JavaScript to switch examples and edit values." }
                    div {
                        id: "picker-small",
                        onfocusout: move |_| transfer_focus("picker-small", "#picker-wide [aria-pressed=true]"),
                        rv2_ui::Select {
                            label: "Component",
                            value: name,
                            options,
                            onchange: move |s: String| select(&s),
                        }
                    }
                    div { class: "workbench",
                        nav {
                            id: "picker-wide",
                            aria_label: "Components",
                            onfocusout: move |_| transfer_focus("picker-wide", "#picker-small select"),
                            for &(group, names) in GROUPS {
                                div { class: "picker-group",
                                    p { "{group}" }
                                    for &item in names {
                                        rv2_ui::Chip {
                                            active: item == name,
                                            onclick: move |_| select(item),
                                            "{item}"
                                        }
                                    }
                                }
                            }
                        }
                        section {
                            class: "specimen",
                            aria_labelledby: "component-name",
                            header {
                                img {
                                    key: "{name}",
                                    alt: "",
                                    width: 144,
                                    height: 144,
                                    src: small,
                                    srcset: "{small} 1x, {large} 2x",
                                }
                                div {
                                    div { id: "component-name",
                                        rv2_ui::Heading { level: 2, "{name}" }
                                    }
                                    p { "{preview.spec.doc}" }
                                }
                            }
                            if !failure.read().is_empty() {
                                p { role: "alert", "{failure}" }
                            }
                            div {
                                class: "proof",
                                "data-result": preview.response.is_some(),
                                A2uiSurface {
                                    key: "{preview.id}",
                                    surfaces,
                                    surface_id: preview.id.clone(),
                                    on_action: move |request| current.write().submit(&mut surfaces.write(), request),
                                    on_edit,
                                    field_error: preview.error.map(|err| ("field".to_owned(), err.to_owned())),
                                }
                            }
                            div { class: "proof-tools",
                                rv2_ui::Button {
                                    variant: rv2_ui::Variant::Ghost,
                                    class: "reset",
                                    onclick: move |_| select(name),
                                    "Reset"
                                }
                                details {
                                    summary { "Wire messages" }
                                    rv2_ui::Heading { level: 3, "Opening JSONL" }
                                    pre { "{preview.opening}" }
                                    if let Some(action) = &preview.action {
                                        rv2_ui::Heading { level: 3, "Action request" }
                                        pre { "{action}" }
                                    }
                                    if let Some(response) = &preview.response {
                                        rv2_ui::Heading { level: 3, "Response" }
                                        pre { "{response}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
