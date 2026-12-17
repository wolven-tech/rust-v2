use crate::close;
use crate::common::{render, rule_body};
use dioxus::prelude::*;
use rv2_kit::components::background_jobs_popover::{
    BackgroundJob, BackgroundJobsPopover, JobCounts, JobState, NavKey, job_counts, next_index,
    progress as job_progress, ring_path, status_word, summary_text,
};

#[test]
fn popover_width_leaves_a_gutter_on_a_phone_screen() {
    let css = include_str!("../../assets/background-jobs-popover.css");
    assert!(rule_body(css, ".kit-jobs__panel {").contains("width: min(27rem, calc(100vw - 32px))"));
}

#[test]
fn phone_rows_truncate_the_title_and_step_on_one_line() {
    let css = include_str!("../../assets/background-jobs-popover.css");
    let phone = &css[css.find("(max-width: 480px)").expect("phone block")..];
    assert!(phone.contains(".kit-jobs__title, .kit-jobs__step { white-space: nowrap; overflow: hidden; text-overflow: ellipsis;"));
    assert!(phone.contains(".kit-jobs__text { flex: 1 1 0; min-width: 0; }"));
}

#[test]
fn needs_you_badge_keeps_its_full_label_and_the_control_follows_the_open_button() {
    use rv2_kit::components::background_jobs_popover::{
        BackgroundJob, BackgroundJobsPopover, JobState,
    };
    fn app() -> Element {
        rsx! {
            BackgroundJobsPopover {
                job_list: vec![BackgroundJob {
                    job_id: "j1".into(),
                    job_title: "Quarterly reconciliation export for the finance team".into(),
                    current_step: "Matching ledger rows".into(),
                    steps_done: 3,
                    steps_total: 5,
                    job_state: JobState::NeedsYou,
                }],
                default_open: true,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("kit-jobs__badge\">Needs you<"));
    let open = html
        .find("class=\"kit-jobs__open\"")
        .expect("row open control");
    let control = html.find("class=\"kit-jobs__icon\"").expect("row control");
    assert!(open < control);
}

fn open_popover() -> Element {
    let jobs = vec![
        BackgroundJob {
            job_id: "a".into(),
            job_title: "Sync invoices".into(),
            current_step: "3 over the approval limit".into(),
            steps_done: 7,
            steps_total: 10,
            job_state: JobState::NeedsYou,
        },
        BackgroundJob {
            job_id: "b".into(),
            job_title: "Backup photos".into(),
            current_step: "Paused on low battery".into(),
            steps_done: 2,
            steps_total: 8,
            job_state: JobState::Paused,
        },
    ];
    rsx! {
        BackgroundJobsPopover { job_list: jobs, default_open: true }
    }
}

#[test]
fn status_pills_read_in_title_case_while_the_summary_stays_a_sentence() {
    let html = render(open_popover);
    assert!(html.contains("kit-jobs__badge\">Needs you<"));
    assert!(html.contains("kit-jobs__pill\">Paused<"));
    assert!(html.contains("1 needs you"));
}

#[test]
fn status_word_capitalises_only_the_first_letter() {
    assert_eq!(status_word("needs you"), "Needs you");
    assert_eq!(status_word(""), "");
}

#[test]
fn paused_jobs_are_not_counted_as_running() {
    let jobs = vec![
        BackgroundJob {
            job_id: "1".into(),
            job_title: "a".into(),
            current_step: "s".into(),
            steps_done: 1,
            steps_total: 2,
            job_state: JobState::Running,
        },
        BackgroundJob {
            job_id: "2".into(),
            job_title: "b".into(),
            current_step: "s".into(),
            steps_done: 1,
            steps_total: 2,
            job_state: JobState::Running,
        },
        BackgroundJob {
            job_id: "3".into(),
            job_title: "c".into(),
            current_step: "s".into(),
            steps_done: 0,
            steps_total: 2,
            job_state: JobState::NeedsYou,
        },
        BackgroundJob {
            job_id: "4".into(),
            job_title: "d".into(),
            current_step: "s".into(),
            steps_done: 0,
            steps_total: 2,
            job_state: JobState::Paused,
        },
    ];
    let counts = job_counts(&jobs);
    assert_eq!(
        counts,
        JobCounts {
            running: 2,
            needs_you: 1,
            paused: 1
        }
    );
    let text = summary_text(counts, "running", "needs you", "paused");
    assert_eq!(text.as_deref(), Some("2 running, 1 needs you"));
}

#[test]
fn job_progress_is_zero_without_steps_and_ring_is_empty() {
    assert_eq!(job_progress(0, 0), 0.0);
    assert!(ring_path(0.0).is_empty());
    assert!(close(job_progress(1, 4), 0.25));
}

#[test]
fn job_keyboard_moves_clamp_and_wrap_at_edges() {
    assert_eq!(next_index(3, None, NavKey::Down), Some(0));
    assert_eq!(next_index(3, Some(2), NavKey::Down), Some(2));
    assert_eq!(next_index(3, Some(0), NavKey::Up), Some(0));
    assert_eq!(next_index(3, None, NavKey::End), Some(2));
    assert_eq!(next_index(0, None, NavKey::Home), None);
}

#[test]
fn background_jobs_trigger_has_full_accessible_summary() {
    fn app() -> Element {
        let jobs = vec![BackgroundJob {
            job_id: "1".into(),
            job_title: "Index".into(),
            current_step: "scan".into(),
            steps_done: 1,
            steps_total: 4,
            job_state: JobState::Running,
        }];
        rsx! { BackgroundJobsPopover { job_list: jobs } }
    }
    let html = render(app);
    assert!(html.contains("Background tasks: 1 running"));
    assert!(html.contains("aria-expanded=\"false\""));
}
