use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::agents::single_agent_stage::{
    DetailRow, FileItem, Requester, SingleAgentStage, ToolGrant, WorkStep, Worker, WorkerStage,
    info_rows, newest_steps, split_files, split_tools, state_word, step_text, tool_status,
    work_slots,
};

#[test]
fn stage_overflow_and_status_rules() {
    let grants: Vec<ToolGrant> = (0..5)
        .map(|i| ToolGrant {
            tool_key: format!("t{i}"),
            mark_source: None,
            display_name: format!("Tool {i}"),
            grant_text: String::new(),
            previous_action: None,
            previous_when: None,
            live_action: None,
            detail_rows: Vec::new(),
        })
        .collect();
    let (shown, more) = split_tools(&grants);
    assert_eq!((shown.len(), more), (4, 1));
    assert_eq!(
        tool_status(&grants[0]),
        ("Ready", "Nothing yet".to_string())
    );
    let files: Vec<FileItem> = (0..6)
        .map(|i| FileItem {
            file_key: format!("f{i}"),
            display_name: format!("f{i}.md"),
            mark_source: None,
            meta_text: None,
            detail_rows: Vec::new(),
        })
        .collect();
    assert_eq!(split_files(&files).1, 2);
}

#[test]
fn stage_work_area_keeps_three_newest_and_words_empty_steps() {
    let log: Vec<WorkStep> = (0..4)
        .map(|i| WorkStep {
            step_key: format!("s{i}"),
            text: String::new(),
            route_key: "files".to_string(),
            in_progress: i == 3,
        })
        .collect();
    let newest = newest_steps(&log);
    assert_eq!(newest.len(), 3);
    assert_eq!(newest[0].step_key, "s3");
    assert_eq!(step_text(&newest[0]), "Working…");
    assert_eq!(step_text(&newest[1]), "Done");
}

#[test]
fn info_card_lists_tool_action_for_this_request() {
    let worker = Worker {
        worker_key: "w".to_string(),
        display_name: "Coder".to_string(),
        subtitle_text: None,
        detail_rows: vec![DetailRow {
            field_label: "Model".to_string(),
            field_value: "x".to_string(),
        }],
    };
    let grant = ToolGrant {
        tool_key: "search".to_string(),
        mark_source: None,
        display_name: "Search".to_string(),
        grant_text: String::new(),
        previous_action: Some("query docs".to_string()),
        previous_when: None,
        live_action: None,
        detail_rows: Vec::new(),
    };
    let rows = info_rows("tool:search", &worker, &[grant], &[]).unwrap();
    assert_eq!(rows.last().unwrap().field_value, "query docs");
    assert!(info_rows("file:none", &worker, &[], &[]).is_none());
}

#[test]
fn stage_renders_waiting_state_and_requester_initials() {
    let html = render(|| {
        let requester = Requester {
            display_name: "Ada".to_string(),
            message_text: "Summarise".to_string(),
            photo_url: None,
        };
        let worker = Worker {
            worker_key: "w".to_string(),
            display_name: "Coder".to_string(),
            subtitle_text: None,
            detail_rows: Vec::new(),
        };
        rsx! { SingleAgentStage { requester: requester, worker: worker, worker_stage: WorkerStage::Waiting } }
    });
    assert!(html.contains("Waiting"));
    assert!(html.contains("aria-expanded=\"false\""));
    assert!(html.contains("Ada"));
}

#[test]
fn stage_draws_one_join_per_tool_card() {
    let html = render(|| {
        let grant = |key: &str| ToolGrant {
            tool_key: key.to_string(),
            mark_source: None,
            display_name: key.to_string(),
            grant_text: String::new(),
            previous_action: None,
            previous_when: None,
            live_action: None,
            detail_rows: Vec::new(),
        };
        let requester = Requester {
            display_name: "Ada".to_string(),
            message_text: "Summarise".to_string(),
            photo_url: None,
        };
        let worker = Worker {
            worker_key: "w".to_string(),
            display_name: "Coder".to_string(),
            subtitle_text: None,
            detail_rows: Vec::new(),
        };
        rsx! {
            SingleAgentStage {
                requester: requester,
                worker: worker,
                worker_stage: WorkerStage::Working,
                tool_grants: vec![grant("search"), grant("mail")],
            }
        }
    });
    assert_eq!(html.matches("class=\"kit-sas__join\"").count(), 2);
}

fn stage_grant(key: &str, name: &str) -> ToolGrant {
    ToolGrant {
        tool_key: key.to_string(),
        mark_source: None,
        display_name: name.to_string(),
        grant_text: "Read only".to_string(),
        previous_action: None,
        previous_when: None,
        live_action: None,
        detail_rows: Vec::new(),
    }
}

fn stage_step(key: &str, route: &str, in_progress: bool) -> WorkStep {
    WorkStep {
        step_key: key.to_string(),
        text: format!("step {key}"),
        route_key: route.to_string(),
        in_progress,
    }
}

fn stage_file(key: &str) -> FileItem {
    FileItem {
        file_key: key.to_string(),
        display_name: format!("{key}.md"),
        mark_source: None,
        meta_text: None,
        detail_rows: Vec::new(),
    }
}

#[test]
fn five_files_show_four_rows_and_six_tools_show_four_cards_and_a_summary() {
    let html = render(|| {
        let requester = Requester {
            display_name: "Ada".to_string(),
            message_text: "Summarise".to_string(),
            photo_url: None,
        };
        let worker = Worker {
            worker_key: "w".to_string(),
            display_name: "Coder".to_string(),
            subtitle_text: None,
            detail_rows: Vec::new(),
        };
        let grants: Vec<ToolGrant> = ["a", "b", "c", "d", "e", "f"]
            .iter()
            .map(|key| stage_grant(key, key))
            .collect();
        let files: Vec<FileItem> = ["f1", "f2", "f3", "f4", "f5"]
            .iter()
            .map(|key| stage_file(key))
            .collect();
        rsx! {
            SingleAgentStage {
                requester: requester,
                worker: worker,
                worker_stage: WorkerStage::Working,
                tool_grants: grants,
                file_items: files,
            }
        }
    });
    assert_eq!(html.matches("class=\"kit-sas__file\"").count(), 4);
    assert!(html.contains("+1 more<"));
    assert_eq!(html.matches("class=\"kit-sas__tool\"").count(), 4);
    assert!(html.contains("+2 more tools"));
}

#[test]
fn state_word_reads_working_while_a_step_runs_and_done_once_none_does() {
    let running = [
        stage_step("a", "files", false),
        stage_step("b", "search", true),
    ];
    let settled = [stage_step("a", "files", false)];
    assert_eq!(state_word(WorkerStage::Working, &running), "Working");
    assert_eq!(state_word(WorkerStage::Working, &settled), "Done");
    assert_eq!(state_word(WorkerStage::Working, &[]), "Working");
    assert_eq!(state_word(WorkerStage::Waiting, &running), "Waiting");
    assert_eq!(state_word(WorkerStage::Finished, &running), "Done");
}

#[test]
fn work_area_keeps_three_rows_whether_or_not_steps_are_present() {
    assert_eq!(work_slots(&[]).len(), 3);
    assert_eq!(work_slots(&[stage_step("a", "files", true)]).len(), 3);
    assert_eq!(
        work_slots(&[stage_step("a", "files", false)])[0]
            .as_ref()
            .map(|step| step.step_key.as_str()),
        Some("a")
    );
    let empty = render(|| {
        let requester = Requester {
            display_name: "Ada".to_string(),
            message_text: "Summarise".to_string(),
            photo_url: None,
        };
        let worker = Worker {
            worker_key: "w".to_string(),
            display_name: "Coder".to_string(),
            subtitle_text: None,
            detail_rows: Vec::new(),
        };
        rsx! { SingleAgentStage { requester: requester, worker: worker, worker_stage: WorkerStage::Waiting } }
    });
    let busy = render(|| {
        let requester = Requester {
            display_name: "Ada".to_string(),
            message_text: "Summarise".to_string(),
            photo_url: None,
        };
        let worker = Worker {
            worker_key: "w".to_string(),
            display_name: "Coder".to_string(),
            subtitle_text: None,
            detail_rows: Vec::new(),
        };
        rsx! {
            SingleAgentStage {
                requester: requester,
                worker: worker,
                worker_stage: WorkerStage::Working,
                work_log: vec![stage_step("a", "files", false), stage_step("b", "search", true)],
            }
        }
    });
    assert_eq!(empty.matches("class=\"kit-sas__row\"").count(), 3);
    assert_eq!(busy.matches("class=\"kit-sas__row\"").count(), 3);
    assert!(empty.contains("Waiting for work"));
}

#[test]
fn exactly_one_file_row_is_highlighted_at_rest() {
    let html = render(|| {
        let requester = Requester {
            display_name: "Ada".to_string(),
            message_text: "Summarise".to_string(),
            photo_url: None,
        };
        let worker = Worker {
            worker_key: "w".to_string(),
            display_name: "Coder".to_string(),
            subtitle_text: None,
            detail_rows: Vec::new(),
        };
        rsx! {
            SingleAgentStage {
                requester: requester,
                worker: worker,
                worker_stage: WorkerStage::Working,
                file_items: vec![stage_file("f1"), stage_file("f2"), stage_file("f3")],
                reading_file_key: Some("f2".to_string()),
            }
        }
    });
    assert_eq!(html.matches("data-reading=\"true\"").count(), 1);
}

#[test]
fn calling_used_and_idle_tools_read_live_action_last_action_and_nothing_yet() {
    let html = render(|| {
        let requester = Requester {
            display_name: "Ada".to_string(),
            message_text: "Summarise".to_string(),
            photo_url: None,
        };
        let worker = Worker {
            worker_key: "w".to_string(),
            display_name: "Coder".to_string(),
            subtitle_text: None,
            detail_rows: Vec::new(),
        };
        let mut calling = stage_grant("search", "Search");
        calling.live_action = Some("Querying sites".to_string());
        let mut used = stage_grant("calendar", "Calendar");
        used.previous_action = Some("Read Friday's agenda".to_string());
        used.previous_when = Some("2 min ago".to_string());
        let idle = stage_grant("mail", "Mail");
        rsx! {
            SingleAgentStage {
                requester: requester,
                worker: worker,
                worker_stage: WorkerStage::Working,
                tool_grants: vec![calling, used, idle],
            }
        }
    });
    assert!(html.contains("Calling"));
    assert!(html.contains("Querying sites"));
    assert!(html.contains("Used"));
    assert!(html.contains("2 min ago"));
    assert!(html.contains("Nothing yet"));
    assert_eq!(html.matches("data-live=\"true\"").count(), 1);
}

#[test]
fn requester_message_carries_its_full_text_on_hover() {
    let html = render(|| {
        let requester = Requester {
            display_name: "Maya".to_string(),
            message_text:
                "Can you tidy the onboarding copy before Friday? Keep it friendly and short."
                    .to_string(),
            photo_url: None,
        };
        let worker = Worker {
            worker_key: "w".to_string(),
            display_name: "Copy agent".to_string(),
            subtitle_text: None,
            detail_rows: Vec::new(),
        };
        rsx! { SingleAgentStage { requester: requester, worker: worker, worker_stage: WorkerStage::Working } }
    });
    assert!(html.contains("class=\"kit-sas__message\""));
    assert!(html.contains(
        "title=\"Can you tidy the onboarding copy before Friday? Keep it friendly and short.\""
    ));
}

#[test]
fn only_the_connector_to_the_tool_in_progress_carries_traffic() {
    let html = render(|| {
        let requester = Requester {
            display_name: "Ada".to_string(),
            message_text: "Summarise".to_string(),
            photo_url: None,
        };
        let worker = Worker {
            worker_key: "w".to_string(),
            display_name: "Coder".to_string(),
            subtitle_text: None,
            detail_rows: Vec::new(),
        };
        rsx! {
            SingleAgentStage {
                requester: requester,
                worker: worker,
                worker_stage: WorkerStage::Working,
                tool_grants: vec![stage_grant("search", "Search"), stage_grant("mail", "Mail")],
                work_log: vec![stage_step("a", "mail", true)],
            }
        }
    });
    assert_eq!(html.matches("data-carrying=\"true\"").count(), 1);
}
