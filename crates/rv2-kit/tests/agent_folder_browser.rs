//! Structure checks for the agent folder browser: the gallery run rendered at rest, the
//! status tags and accessible names, the progress bars, the empty folder, the list view's
//! columns, the formatting helpers and the stylesheet's token and reduced-motion rules.
//! Navigation, Quick Look, drag and keyboard paths are browser checks, not these tests.

use dioxus::prelude::*;
use rv2_kit::agents::agent_folder_browser::{
    AgentFolderBrowser, FinderAction, FinderAgent, FinderEntry, FinderFile, FinderStatus,
    FinderView, format_count, format_seconds, format_size,
};

fn gallery_agents() -> Vec<FinderAgent> {
    let brief = FinderFile {
        kind: Some("PDF document".to_string()),
        tool: Some("Document builder".to_string()),
        size: Some(212 * 1024),
        duration: Some(1.4),
        request: Some("{\"parent\": \"PLAN-17\", \"title\": \"Launch brief\"}".to_string()),
        response: Some(
            "1. Confirm scope\n2. Draft the timeline\n3. Name owners\n4. Review risks\n5. Sign off"
                .to_string(),
        ),
        ..FinderFile::new("brief", "Brief.pdf")
    };
    let issue = FinderFile {
        tool: Some("Issue tracker read".to_string()),
        size: Some(6 * 1024),
        ..FinderFile::new("issue", "ISSUE-482.json")
    };
    let researcher = FinderAgent {
        status: Some(FinderStatus::Done),
        children: ["Sources.md", "Notes.md", "Quotes.md"]
            .iter()
            .enumerate()
            .map(|(i, name)| FinderEntry::File(FinderFile::new(format!("n{i}"), *name)))
            .collect(),
        ..FinderAgent::new("researcher", "Researcher")
    };
    let spec_writer = FinderAgent {
        status: Some(FinderStatus::Done),
        ..FinderAgent::new("spec", "Spec Writer")
    };
    let planner = FinderAgent {
        status: Some(FinderStatus::Running),
        progress: Some(0.45),
        model: Some("Model A".to_string()),
        tokens: Some(51_954),
        cost: Some(0.31),
        task: Some("Turns the brief into a plan".to_string()),
        children: vec![
            FinderEntry::Agent(researcher),
            FinderEntry::Agent(spec_writer),
            FinderEntry::File(brief),
            FinderEntry::File(issue),
        ],
        ..FinderAgent::new("planner", "Planner")
    };
    let coder = FinderAgent {
        status: Some(FinderStatus::Running),
        progress: Some(0.2),
        ..FinderAgent::new("coder", "Coder")
    };
    let writer = FinderAgent {
        status: Some(FinderStatus::Waiting),
        ..FinderAgent::new("writer", "Writer")
    };
    let reviewer = FinderAgent {
        status: Some(FinderStatus::Failed),
        ..FinderAgent::new("reviewer", "Reviewer")
    };
    let publisher = FinderAgent {
        status: Some(FinderStatus::Done),
        ..FinderAgent::new("publisher", "Publisher")
    };
    let support = FinderAgent {
        status: Some(FinderStatus::Idle),
        ..FinderAgent::new("support", "Support Agent")
    };
    vec![planner, coder, writer, reviewer, publisher, support]
}

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn gallery() -> Element {
    rsx! {
        AgentFolderBrowser {
            agents: gallery_agents(),
            title: "Release 2.4",
            subtitle: "Started this morning · running for 2 h 5 min",
        }
    }
}

fn shimmer() -> Element {
    let indexer = FinderAgent {
        status: Some(FinderStatus::Running),
        progress: None,
        ..FinderAgent::new("indexer", "Indexer")
    };
    rsx! { AgentFolderBrowser { agents: vec![indexer], title: "Index" } }
}

fn empty() -> Element {
    rsx! { AgentFolderBrowser { agents: Vec::<FinderAgent>::new(), title: "Empty run" } }
}

fn list() -> Element {
    rsx! {
        AgentFolderBrowser {
            agents: gallery_agents(),
            title: "Release 2.4",
            default_view: FinderView::List,
        }
    }
}

#[test]
fn six_folders_show_as_icons_and_the_path_bar_counts_six() {
    let html = render(gallery);
    assert_eq!(html.matches("role=\"option\"").count(), 6);
    assert!(html.contains("role=\"listbox\""));
    assert!(html.contains("6 items"));
    assert!(html.contains("Release 2.4"));
}

#[test]
fn first_folder_is_selected_at_rest_and_its_name_carries_status_and_children() {
    let html = render(gallery);
    assert!(html.contains("aria-selected=\"true\""));
    assert!(html.contains("aria-label=\"Planner, running, 2 subagents, 2 documents\""));
}

#[test]
fn waiting_and_failed_folders_put_their_status_word_in_the_name() {
    let html = render(gallery);
    assert!(html.contains("aria-label=\"Writer, waiting, 0 subagents, 0 documents\""));
    assert!(html.contains("aria-label=\"Reviewer, failed, 0 subagents, 0 documents\""));
}

#[test]
fn idle_folder_shows_no_status_tag_and_no_status_word() {
    let html = render(gallery);
    assert!(html.contains("aria-label=\"Support Agent, 0 subagents, 0 documents\""));
    assert!(!html.contains("data-status=\"idle\""));
}

#[test]
fn running_folder_with_progress_reports_its_percentage() {
    let html = render(gallery);
    assert!(html.contains("aria-label=\"Planner progress\""));
    assert!(html.contains("aria-valuenow=\"45\""));
}

#[test]
fn running_folder_without_progress_shimmers_and_reports_no_value() {
    let html = render(shimmer);
    assert!(html.contains("aria-label=\"Indexer, in progress\""));
    assert!(html.contains("data-indeterminate=\"true\""));
    assert!(!html.contains("aria-valuenow"));
}

#[test]
fn empty_folder_shows_the_empty_line_and_a_zero_count() {
    let html = render(empty);
    assert!(html.contains("This folder is empty."));
    assert!(html.contains("0 items"));
}

#[test]
fn list_view_is_a_tree_grid_with_status_model_tokens_and_size_columns() {
    let html = render(list);
    assert!(html.contains("role=\"treegrid\""));
    assert!(html.contains("role=\"columnheader\""));
    for column in ["Name", "Status", "Model", "Tokens", "Size"] {
        assert!(html.contains(column));
    }
    assert!(html.contains("aria-level=\"1\""));
}

#[test]
fn counts_sizes_and_durations_read_as_the_sample_values() {
    assert_eq!(format_count(51_954), "51,954");
    assert_eq!(format_count(999), "999");
    assert_eq!(format_size(212 * 1024), "212 KB");
    assert_eq!(format_size(6 * 1024), "6 KB");
    assert_eq!(format_size(512), "512 B");
    assert_eq!(format_size(3 * 512 * 1024), "1.5 MB");
    assert_eq!(format_seconds(1.4), "1.4 s");
    assert_eq!(format_seconds(125.0), "2 min 5 s");
}

#[test]
fn status_and_action_words_match_the_spec_vocabulary() {
    assert_eq!(FinderStatus::Idle.word(), "idle");
    assert_eq!(FinderStatus::Waiting.word(), "waiting");
    assert_eq!(FinderAction::QuickLook.as_str(), "quick-look");
    assert_eq!(FinderAction::Duplicate.as_str(), "duplicate");
    assert_eq!(FinderView::default(), FinderView::Icons);
}

#[test]
fn stylesheet_takes_every_colour_from_a_kit_register() {
    let css = include_str!("../assets/agent-folder-browser.css");
    assert!(!css.contains('#'));
    assert!(!css.contains("rgb("));
    assert!(css.contains("var(--kit-accent)"));
    assert!(css.contains("var(--kit-warn-ink)"));
}

#[test]
fn stylesheet_drops_columns_by_container_width_and_respects_reduced_motion() {
    let css = include_str!("../assets/agent-folder-browser.css");
    assert!(css.contains("@container (max-width: 36rem)"));
    assert!(css.contains("@container (max-width: 28rem)"));
    assert!(css.contains("@container (max-width: 20rem)"));
    assert!(css.contains("@media (prefers-reduced-motion: reduce)"));
    assert!(css.contains("kit-afb__track[data-indeterminate=\"true\"] .kit-afb__fill"));
}
