#[path = "../src/collection/model.rs"]
mod model;

use model::Preview;
use rv2_a2ui::{ActionRequest, Surfaces, catalog};
use rv2_a2ui_dioxus::Edit;
use serde_json::json;

#[test]
fn the_picker_groups_list_every_catalog_component_exactly_once() {
    let mut picked: Vec<&str> = model::GROUPS
        .iter()
        .flat_map(|(_, names)| names.iter().copied())
        .collect();
    picked.sort_unstable();
    let mut catalog: Vec<&str> = catalog::COMPONENTS.iter().map(|spec| spec.name).collect();
    catalog.sort_unstable();
    assert_eq!(picked, catalog);
}

#[test]
fn every_catalog_entry_is_reachable_and_replays_from_its_disclosure() {
    for spec in catalog::COMPONENTS {
        let (p, _) = Preview::open(spec.name, 1).unwrap();
        assert_eq!(p.generation, 1);
        let messages: Vec<_> = p
            .opening
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        let mut replay = Surfaces::new();
        replay.apply_all(&messages).unwrap();
        assert!(replay.get(&p.id).unwrap().has_root());
    }
    assert!(Preview::open("../Button", 0).is_err());
    assert!(
        model::validate(
            "Button",
            "test",
            vec![
                rv2_a2ui::ComponentDef::new("root", "Column").children(["missing"]),
                rv2_a2ui::ComponentDef::new("unused", "Button").prop("label", "Off")
            ]
        )
        .is_err()
    );
}

fn action(p: &Preview, copies: &str) -> ActionRequest {
    ActionRequest {
        surface_id: p.id.clone(),
        source_component_id: "go".into(),
        name: "calculate".into(),
        context: json!({"copies":copies}).as_object().unwrap().clone(),
    }
}

fn change(p: &mut Preview, store: &mut Surfaces, s: &str) {
    p.edit(
        store,
        &Edit {
            surface_id: p.id.clone(),
            component_id: "field".into(),
            path: "/copies".into(),
            value: s.into(),
        },
    );
}

#[test]
fn only_current_valid_submissions_publish_an_answer() {
    let (mut p, mut store) = Preview::open("Button", 7).unwrap();
    for s in ["", "０", "-2", "1000", "0", "1.1", " 12", "1e1"] {
        change(&mut p, &mut store, s);
        p.submit(&mut store, action(&p, s));
        assert!(p.error.is_some() && p.response.is_none());
    }
    for s in ["1", "999", "12"] {
        change(&mut p, &mut store, s);
        p.submit(&mut store, action(&p, s));
        assert_eq!(
            store.get(&p.id).unwrap().data()["answer"],
            (2 * s.parse::<u16>().unwrap()).to_string()
        );
    }
    for (generation, field, path) in [
        ("print-6", "field", "/copies"),
        ("print-7", "go", "/copies"),
        ("print-7", "field", "/answer"),
    ] {
        let edit = Edit {
            surface_id: generation.into(),
            component_id: field.into(),
            path: path.into(),
            value: "99".into(),
        };
        p.edit(&mut store, &edit);
        assert!(p.response.is_some() && p.action.is_some() && p.error.is_none());
        assert_eq!(store.get(&p.id).unwrap().data()["answer"], "24");
        assert_eq!(store.get(&p.id).unwrap().data()["copies"], "12");
    }
    for s in ["13", "12"] {
        change(&mut p, &mut store, s);
    }
    for i in 0..5 {
        let mut forged = action(&p, "12");
        match i {
            0 => forged.surface_id.push('0'),
            1 => forged.source_component_id.push('0'),
            2 => forged.name.push('0'),
            3 => {
                forged.context.insert("extra".into(), json!(1));
            }
            _ => {
                forged.context.insert("copies".into(), json!("11"));
            }
        }
        p.submit(&mut store, forged);
        assert!(p.response.is_none());
    }
    change(&mut p, &mut store, &"é".repeat(65));
    p.submit(&mut store, action(&p, "12"));
    assert!(p.error.is_some() && p.response.is_none());
    assert_eq!(store.get(&p.id).unwrap().data()["copies"], "12");
}
