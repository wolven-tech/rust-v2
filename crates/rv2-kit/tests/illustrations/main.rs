//! SSR and pure-logic tests for the `rv2_kit::illustrations` modules, one child module per kit module.

#[path = "../common/mod.rs"]
mod common;

mod agent_handover_scene;
mod continent_highlight_map;
mod dictation_capture_panel;
mod frosted_folder_mark;
mod inspected_agent_card_scene;
mod inspected_composer_scene;
mod integration_arc_flow;
mod integration_arc_flow_illustrations;
mod keyboard_prompt_input;
mod model_picker_scene;
mod model_picker_scene_illustrations;
mod outreach_fanout_lines;
mod outreach_fanout_lines_illustrations;
mod progress_pill_scene;
mod task_branch_scene;
mod voice_assistant_orb;

fn css_rule<'a>(css: &'a str, selector: &str) -> &'a str {
    css.split(&format!("{selector} {{"))
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .unwrap_or_else(|| panic!("rule {selector} missing"))
}
