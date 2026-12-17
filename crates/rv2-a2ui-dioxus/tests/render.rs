//! A surface renders through the kit's instructions, with bound values filled
//! from the data model.

use dioxus::prelude::*;
use rv2_a2ui::{CATALOG_ID, ComponentDef, ServerMessage, Surfaces};
use rv2_a2ui_dioxus::A2uiSurface;
use serde_json::json;

fn render(messages: Vec<ServerMessage>) -> String {
    let mut dom = VirtualDom::new_with_props(Host, HostProps { messages });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[derive(Props, Clone, PartialEq)]
struct HostProps {
    messages: Vec<ServerMessage>,
}

#[expect(non_snake_case)]
fn Host(props: HostProps) -> Element {
    let surfaces = use_signal(|| {
        let mut surfaces = Surfaces::new();
        surfaces
            .apply_all(&props.messages)
            .expect("fixture applies");
        surfaces
    });
    rsx! { A2uiSurface { surfaces, surface_id: "s", on_action: move |_| {} } }
}

fn surface(components: Vec<ComponentDef>, data: serde_json::Value) -> Vec<ServerMessage> {
    vec![
        ServerMessage::create_surface("s", CATALOG_ID),
        ServerMessage::update_data_model("s", "/", data),
        ServerMessage::update_components("s", components),
    ]
}

#[test]
fn hosts_without_an_edit_handler_still_write_through_both_fields() {
    for name in ["TextField", "UnitField"] {
        let messages = surface(
            vec![
                ComponentDef::new("root", "Column").children(["input", "echo"]),
                ComponentDef::new("input", name)
                    .prop("label", "Amount")
                    .bind("value", "/amount"),
                ComponentDef::new("echo", "Text").bind("text", "/amount"),
            ],
            json!({"amount":"1"}),
        );
        set_event_converter(Box::new(dioxus_html::SerializedHtmlEventConverter));
        let mut dom = VirtualDom::new_with_props(Host, HostProps { messages });
        let id = dom
            .rebuild_to_vec()
            .edits
            .iter()
            .find_map(|m| match m {
                dioxus::dioxus_core::Mutation::NewEventListener { name, id } if name == "input" => {
                    Some(*id)
                }
                _ => None,
            })
            .expect("input listener");
        let data = SerializedFormData::new("73".into(), vec![]);
        let event = Event::new(
            std::rc::Rc::new(PlatformEventData::new(Box::new(data)))
                as std::rc::Rc<dyn std::any::Any>,
            true,
        );
        dom.runtime().handle_event("input", event, id);
        dom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
        assert!(dioxus_ssr::render(&dom).contains(">73</p>"));
    }
}

#[test]
fn a_surface_without_root_shows_a_loading_state() {
    let html = render(surface(
        vec![ComponentDef::new("a", "Text").prop("text", "orphan")],
        json!({}),
    ));
    assert!(html.contains(r#"aria-label="Loading""#), "{html}");
    assert!(!html.contains("orphan"), "{html}");
}

#[test]
fn many_bound_leaves_render_without_exposing_unreferenced_data() {
    let ids: Vec<_> = (0..128).map(|i| format!("line{i}")).collect();
    let mut nodes = vec![ComponentDef::new("root", "Column").children(ids.clone())];
    nodes.extend(
        ids.into_iter()
            .map(|id| ComponentDef::new(id, "Text").bind("text", "/name")),
    );
    let messages = surface(
        nodes,
        json!({"name":"Folio", "unused":"X".repeat(256*1024)}),
    );
    let expected = render(messages.clone());
    assert_eq!(expected.matches("Folio").count(), 128);
    assert!(!expected.contains("XXXX"));
    let mut times = Vec::new();
    for _ in 0..10 {
        let input = messages.clone();
        let start = std::time::Instant::now();
        let html = render(input);
        times.push(start.elapsed());
        assert_eq!(html, expected);
    }
    times.sort_unstable();
    println!(
        "median {:?}, {} bytes",
        (times[4] + times[5]) / 2,
        expected.len()
    );
    println!("{expected}");
}

#[test]
fn bound_text_comes_from_the_data_model() {
    let html = render(surface(
        vec![
            ComponentDef::new("root", "Column").children(["h", "panel"]),
            ComponentDef::new("h", "Heading")
                .prop("text", "Runway")
                .prop("level", 1),
            ComponentDef::new("panel", "ResultPanel")
                .prop("label", "Runway")
                .bind("value", "/result/runway")
                .prop("lean", "close"),
        ],
        json!({"result": {"runway": "8.0 months"}}),
    ));
    assert!(html.contains("<h1"), "{html}");
    assert!(html.contains("8.0 months"), "{html}");
    assert!(
        html.contains("text-caution-ink"),
        "lean maps to the kit's Close: {html}"
    );
}

#[test]
fn an_input_shows_its_bound_value_under_its_label() {
    let html = render(surface(
        vec![
            ComponentDef::new("root", "Card").children(["cash"]),
            ComponentDef::new("cash", "UnitField")
                .prop("label", "Cash in the bank, £")
                .prop("prefix", "£")
                .bind("value", "/inputs/cash"),
        ],
        json!({"inputs": {"cash": "120000"}}),
    ));
    assert!(html.contains(r#"for="a2ui-s-cash""#), "{html}");
    assert!(html.contains(r#"id="a2ui-s-cash""#), "{html}");
    assert!(html.contains(r#"value="120000""#), "{html}");
}

#[test]
fn a_button_without_an_action_is_disabled() {
    let html = render(surface(
        vec![
            ComponentDef::new("root", "Column").children(["go", "idle"]),
            ComponentDef::new("go", "Button")
                .prop("label", "Go")
                .prop("action", json!({"event": {"name": "go"}})),
            ComponentDef::new("idle", "Button").prop("label", "Idle"),
        ],
        json!({}),
    ));
    let idle = html.find("Idle").expect("idle button renders");
    let go = html.find(">Go<").expect("go button renders");
    // The class list names `disabled:` variants, so read the attributes only.
    let attributes = |end: usize| {
        let tag = &html[html[..end].rfind("<button").unwrap()..end];
        let class_end = tag.find("\" ").expect("class attribute closes");
        tag[class_end..].to_owned()
    };
    let (idle_attrs, go_attrs) = (attributes(idle), attributes(go));
    assert!(idle_attrs.contains("disabled"), "{idle_attrs}");
    assert!(!go_attrs.contains("disabled"), "{go_attrs}");
}

#[test]
fn a_child_that_has_not_arrived_renders_as_pending() {
    let html = render(surface(
        vec![
            ComponentDef::new("root", "Column").children(["here", "later"]),
            ComponentDef::new("here", "Stamp")
                .prop("text", "ready")
                .prop("verdict", "clear"),
        ],
        json!({}),
    ));
    assert!(html.contains("ready"), "{html}");
    assert!(html.contains(r#"aria-label="Loading""#), "{html}");
}

#[test]
fn verdicts_and_stats_reach_the_kit() {
    let html = render(surface(
        vec![
            ComponentDef::new("root", "Column").children(["strip", "call"]),
            ComponentDef::new("strip", "StatStrip").prop(
                "stats",
                json!([{"label": "Cash", "value": {"path": "/cash"}, "lean": "good"}]),
            ),
            ComponentDef::new("call", "Callout")
                .prop("verdict", "stop")
                .prop("title", "Under six months")
                .prop("text", "Cut burn."),
        ],
        json!({"cash": "£120,000"}),
    ));
    assert!(html.contains("<dt"), "{html}");
    assert!(html.contains("£120,000"), "{html}");
    assert!(
        html.contains(r#"role="alert""#),
        "a stop callout is an alert: {html}"
    );
    assert!(html.contains("Under six months"), "{html}");
}
