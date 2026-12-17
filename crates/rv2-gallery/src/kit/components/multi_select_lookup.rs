use crate::kit::Item;
use dioxus::prelude::*;

fn approver_options() -> Vec<rv2_kit::components::multi_select_lookup::LookupOption> {
    use rv2_kit::components::multi_select_lookup::{LookupOption, OptionImage};
    let person = |value: &str, label: &str, role: &str, group: &str| LookupOption {
        option_hint: Some(role.into()),
        option_image: Some(OptionImage::Initials),
        option_group: Some(group.into()),
        match_terms: vec![label.to_lowercase()],
        ..LookupOption::new(value, label)
    };
    vec![
        person("ada", "Ada Lovelace", "Staff engineer", "Platform"),
        person("ben", "Ben Carter", "Engineer", "Platform"),
        person("cy", "Cy Mora", "Platform lead", "Platform"),
        person("dana", "Dana Ruiz", "Support lead", "Support"),
        person("eli", "Eli Brandt", "Support agent", "Support"),
        person("farah", "Farah Nasser", "Operations manager", "Operations"),
        person("gus", "Gus Holm", "Operations analyst", "Operations"),
    ]
}

#[component]
pub fn MultiSelectLookupDemo() -> Element {
    use rv2_kit::components::multi_select_lookup::{LookupOption, MultiSelectLookup};
    let mut last = use_signal(String::new);
    let mut picked = use_signal(|| vec!["ben".to_string()]);
    let options = approver_options;
    rsx! {
        Item { slug: "multi-select-lookup", name: "MultiSelectLookup",
            MultiSelectLookup {
                option_list: options(),
                selected_values: Some(picked()),
                field_caption: Some("Approvers".to_string()),
                empty_hint: "Add approvers",
                on_selection_change: move |(vals, _): (Vec<String>, Vec<LookupOption>)| {
                    last.set(format!("selected {}", vals.join(",")));
                    picked.set(vals);
                },
            }
            div { class: "gl-out", "data-out": "multi-select-lookup", "{last()}" }
            div { class: "gl-open-demo", style: "min-height: 560px;",
                MultiSelectLookup {
                    option_list: options(),
                    selected_values: Some(vec!["ben".to_string(), "dana".to_string()]),
                    field_caption: Some("Approvers".to_string()),
                    empty_hint: "Add approvers",
                    start_open: true,
                    on_selection_change: move |(vals, _): (Vec<String>, Vec<LookupOption>)| last.set(format!("open selected {}", vals.join(","))),
                }
            }
        }
    }
}
