pub mod agent_handover_scene;
pub mod continent_highlight_map;
pub mod dictation_capture_panel;
pub mod frosted_folder_mark;
pub mod inspected_agent_card_scene;
pub mod inspected_composer_scene;
pub mod integration_arc_flow;
pub mod keyboard_prompt_input;
pub mod model_picker_scene;
pub mod outreach_fanout_lines;
pub mod progress_pill_scene;
pub mod task_branch_scene;
pub mod voice_assistant_orb;

use dioxus::prelude::*;

/// Our own glyph, used wherever a demo needs an icon or a mark.
fn glyph() -> Element {
    rsx! {
        svg { class: "gl-glyph", "viewBox": "0 0 16 16", width: "16", height: "16", "aria-hidden": "true",
            circle { "cx": "8", "cy": "8", "r": "5", fill: "currentColor" }
        }
    }
}
