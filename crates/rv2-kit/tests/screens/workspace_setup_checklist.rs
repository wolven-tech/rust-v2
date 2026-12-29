use crate::common::{count, render};
use crate::domains;
use dioxus::prelude::*;
use rv2_kit::screens::workspace_setup_checklist::{
    ConnectableTool, SetupValues, WorkspaceSetupChecklist, merge_invites, progress_line, slugify,
    step_hint, step_status, step_valid, step_word, tool_mark, valid_invites,
};

fn tool(id: &str, name: &str, connected: bool) -> ConnectableTool {
    ConnectableTool {
        id: id.into(),
        name: name.into(),
        summary: format!("{name} summary."),
        connected,
    }
}

fn rest_app() -> Element {
    rsx! {
        WorkspaceSetupChecklist {
            workspace_name: "Harbor lane",
            account_first_name: "Ana",
            default_step: 2usize,
            connected_tools: vec![
                tool("drive", "Shared drive", true),
                tool("crm", "Customer records", false),
                tool("calendar", "Calendar", false),
                tool("mail", "Mail", false),
                tool("forms", "Forms", false),
                tool("invoices", "Invoices", false),
            ],
            crumbs: vec!["Workspace home".to_string(), "Set up Harbor lane".to_string()],
            on_complete: move |_: SetupValues| {},
        }
    }
}

#[test]
fn at_rest_the_tool_column_lists_six_tools_and_only_the_first_is_connected() {
    let html = render(rest_app);
    assert_eq!(count(&html, "kit-wsc__tool\""), 6);
    assert_eq!(count(&html, "kit-wsc__badge"), 1);
}

#[test]
fn at_rest_the_help_box_holds_a_book_a_setup_call_link() {
    let html = render(rest_app);
    assert!(html.contains("Book a setup call"));
}

#[test]
fn at_rest_the_breadcrumb_names_the_workspace_home_and_the_flow() {
    let html = render(rest_app);
    assert!(html.contains("aria-label=\"Breadcrumb\""));
    assert!(html.contains("Set up Harbor lane"));
}

#[test]
fn progress_line_reads_one_of_four_done_at_rest() {
    assert_eq!(progress_line(1), "1 of 4 done");
}

#[test]
fn finished_step_one_shows_its_entered_value_and_step_two_reads_in_progress() {
    assert_eq!(step_status(1, "done", "Harbor lane"), "Harbor lane");
    assert_eq!(step_word("done"), "Done");
    assert_eq!(step_word("current"), "In progress");
    assert_eq!(step_word("upcoming"), "Not started");
}

#[test]
fn unfinished_steps_show_a_hint_not_an_empty_line() {
    assert_eq!(
        step_status(2, "current", "Harbor lane"),
        "Pick the tools to connect"
    );
    assert_eq!(step_status(3, "upcoming", ""), "Add teammates by email");
    assert_eq!(step_status(4, "upcoming", ""), step_hint(4));
}

#[test]
fn tool_rows_are_marked_with_their_first_letter() {
    assert_eq!(tool_mark("Shared drive"), "S");
    assert_eq!(tool_mark("calendar"), "C");
    assert_eq!(tool_mark(""), "");
}

#[test]
fn setup_checklist_rules() {
    assert_eq!(slugify("Harbor Lane & Co."), "harbor-lane-co");
    assert_eq!(progress_line(2), "2 of 4 done");
    assert!(!step_valid(1, "  "));
    assert!(step_valid(2, ""));
    let (valid, rejected) = valid_invites("ana@harbor-lane.com, bob@harbor");
    assert_eq!(valid, domains(&["ana@harbor-lane.com"]));
    assert_eq!(rejected, domains(&["bob@harbor"]));
}

fn setup_app() -> Element {
    rsx! {
        rv2_kit::screens::workspace_setup_checklist::WorkspaceSetupChecklist {
            workspace_name: "Harbor lane",
            default_step: 3usize,
            on_complete: move |_| {},
        }
    }
}

#[test]
fn setup_checklist_opens_at_step_three_with_earlier_steps_done() {
    let html = render(setup_app);
    assert!(html.contains("2 of 4 done"), "{html}");
    assert!(html.contains("aria-current=\"step\""), "{html}");
    assert!(html.contains("Invite your team"), "{html}");
}

#[test]
fn every_refused_address_is_kept_not_only_the_first() {
    let current = vec!["ana@harbor-lane.com".to_string()];
    let (next, rejected) = merge_invites(
        &current,
        "bob@harbor-lane.com bad bad2 ana@harbor-lane.com ",
    );
    assert_eq!(
        next,
        domains(&["ana@harbor-lane.com", "bob@harbor-lane.com"])
    );
    assert_eq!(rejected, domains(&["bad", "bad2"]));
}

fn last_step_app() -> Element {
    rsx! {
        WorkspaceSetupChecklist {
            workspace_name: "Harbor lane",
            default_step: 4usize,
            on_complete: move |_: SetupValues| {},
        }
    }
}

#[test]
fn the_last_step_offers_no_skip_button() {
    assert!(render(setup_app).contains("Skip for now"));
    assert!(!render(last_step_app).contains("Skip for now"));
}
