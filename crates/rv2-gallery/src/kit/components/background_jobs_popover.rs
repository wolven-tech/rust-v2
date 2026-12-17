use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn BackgroundJobsPopoverDemo() -> Element {
    use rv2_kit::components::background_jobs_popover::{
        BackgroundJob, BackgroundJobsPopover, Edge, JobState,
    };
    let mut last = use_signal(String::new);
    let job =
        |id: &str, title: &str, step: &str, state: JobState, done: u32, total: u32| BackgroundJob {
            job_id: id.into(),
            job_title: title.into(),
            current_step: step.into(),
            steps_done: done,
            steps_total: total,
            job_state: state,
        };
    let mut jobs = use_signal(|| {
        vec![
            job(
                "b1",
                "Index meeting notes",
                "Embedding 2024 archive",
                JobState::Running,
                4,
                10,
            ),
            job(
                "b2",
                "Sync invoices",
                "3 invoices over the approval limit",
                JobState::NeedsYou,
                7,
                10,
            ),
            job(
                "b3",
                "Summarise inbox",
                "Reading thread 42 of 118",
                JobState::Running,
                8,
                12,
            ),
            job(
                "b4",
                "Backup photos",
                "Paused on low battery",
                JobState::Paused,
                2,
                8,
            ),
            job(
                "b5",
                "Reconcile ledger",
                "2 entries do not match",
                JobState::NeedsYou,
                9,
                10,
            ),
            job(
                "b6",
                "Export contacts",
                "Written to contacts.csv",
                JobState::Done,
                6,
                6,
            ),
        ]
    });
    rsx! {
        Item { slug: "background-jobs-popover", name: "BackgroundJobsPopover",
            div { class: "gl-canvas", style: "min-height: 460px;",
            BackgroundJobsPopover {
                job_list: jobs(),
                default_open: true,
                align_edge: Edge::Start,
                on_pause: move |id: String| {
                    last.set(format!("pause {id}"));
                    jobs.with_mut(|list| list.iter_mut().filter(|j| j.job_id == id).for_each(|j| j.job_state = JobState::Paused));
                },
                on_resume: move |id: String| {
                    last.set(format!("resume {id}"));
                    jobs.with_mut(|list| list.iter_mut().filter(|j| j.job_id == id).for_each(|j| j.job_state = JobState::Running));
                },
                on_open_job: move |id: String| last.set(format!("open {id}")),
                on_open_all: move |_| last.set("open all".into()),
                on_open_change: move |o: bool| last.set(format!("open {o}")),
            }
            }
            div { class: "gl-out", "data-out": "background-jobs-popover", "{last()}" }
        }
    }
}
