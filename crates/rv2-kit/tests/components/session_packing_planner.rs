use crate::close;
use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::session_packing_planner::{
    PackMode, PlacedPart, ScheduledTask, SessionPackingPlanner, Slot, mode_announcement,
    other_mode, place, split_usage,
};
use std::future::Future;

#[test]
fn now_line_sits_inside_the_session_in_progress_and_nowhere_else() {
    fn app() -> Element {
        rsx! {
            SessionPackingPlanner {
                task_queue: Vec::new(),
                day_headers: vec!["Mon".into(), "Tue".into()],
                row_headers: vec!["07:00".into(), "12:00".into()],
                current_slot: Some(Slot { day_index: 0, session_index: 1 }),
                now_fraction: 0.35,
                session_budget: 1.0,
                smallest_fragment: 0.2,
                initial_mode: PackMode::Auto,
                auto_delay: 0,
            }
        }
    }
    let html = render(app);
    assert_eq!(html.matches("kit-pack__nowline").count(), 1);
    let current = html.find("data-current=\"true\"").expect("current cell");
    let line = html.find("kit-pack__nowline").expect("now line");
    let next_cell = html[current..]
        .find("role=\"gridcell\"")
        .map(|offset| current + offset);
    assert!(line > current);
    assert!(next_cell.is_none_or(|next| line < next));
}

fn task(id: &str, usage: f64) -> ScheduledTask {
    ScheduledTask {
        task_id: id.to_string(),
        task_title: id.to_string(),
        usage_share: usage,
        agent_name: None,
        task_detail: None,
        agent_logo: None,
        pinned_slot: None,
    }
}

#[test]
fn oversized_task_splits_and_parts_add_back() {
    let parts = split_usage(2.5, 1.0, 0.5);
    assert_eq!(parts.len(), 3);
    assert!(close(parts.iter().sum::<f64>(), 2.5));
    assert!(parts.iter().all(|p| *p >= 0.5 - 1e-9));
}

#[test]
fn placement_skips_elapsed_sessions_and_reports_unplaced() {
    let tasks = vec![task("big", 2.0), task("huge", 10.0)];
    let current = Some(Slot {
        day_index: 0,
        session_index: 1,
    });
    let (parts, unplaced) = place(&tasks, &[], (1, 2), 1.0, 0.1, current);
    assert!(parts.iter().all(|p| p.session_index >= 1));
    assert_eq!(unplaced, vec!["big".to_string(), "huge".to_string()]);
}

#[test]
fn task_that_cannot_fully_place_rolls_back_and_stays_whole() {
    let tasks = vec![task("big", 1.5), task("small", 0.5)];
    let (parts, unplaced) = place(&tasks, &[], (1, 1), 1.0, 0.1, None);
    assert_eq!(unplaced, vec!["big".to_string()]);
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].planned_task, "small");
    assert!(close(parts[0].usage_share, 0.5));
}

#[test]
fn task_that_fits_one_session_is_not_divided() {
    let occupied = [(
        Slot {
            day_index: 0,
            session_index: 0,
        },
        0.5,
    )];
    let (parts, unplaced) = place(&[task("t", 0.6)], &occupied, (1, 2), 1.0, 0.1, None);
    assert!(unplaced.is_empty());
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].part_count, 1);
    assert_eq!(parts[0].session_index, 1);
}

#[test]
fn mode_switch_toggles_on_arrow_and_announces_the_new_mode() {
    assert_eq!(other_mode(PackMode::Auto), PackMode::Manual);
    assert_eq!(other_mode(PackMode::Manual), PackMode::Auto);
    assert!(mode_announcement(PackMode::Auto).starts_with("Auto"));
    assert!(mode_announcement(PackMode::Manual).starts_with("Manual"));
}

fn gallery_task(
    id: &str,
    title: &str,
    agent: &str,
    share: f64,
    pinned: Option<Slot>,
) -> ScheduledTask {
    ScheduledTask {
        task_id: id.to_string(),
        task_title: title.to_string(),
        usage_share: share,
        agent_name: Some(agent.to_string()),
        task_detail: None,
        agent_logo: None,
        pinned_slot: pinned,
    }
}

/// The gallery's eleven tasks. Shares are fractions of one session's budget.
fn gallery_queue() -> Vec<ScheduledTask> {
    vec![
        gallery_task("t1", "Model migration", "Planner", 0.9, None),
        gallery_task("t2", "Weekly report", "Writer", 0.9, None),
        gallery_task("t3", "Re-embed archive", "Indexer", 1.9, None),
        gallery_task("t4", "Code review", "Reviewer", 0.9, None),
        gallery_task("t5", "Invoice audit", "Auditor", 0.9, None),
        gallery_task("t6", "Weekly digest", "Writer", 0.9, None),
        gallery_task("t7", "Data sync", "Exporter", 0.9, None),
        gallery_task("t8", "Full reindex", "Indexer", 1.8, None),
        gallery_task("t9", "Quarterly audit", "Auditor", 1.4, None),
        gallery_task("t10", "Archive restore", "Indexer", 1.6, None),
        gallery_task(
            "t11",
            "Data export",
            "Exporter",
            0.9,
            Some(Slot {
                day_index: 3,
                session_index: 0,
            }),
        ),
    ]
}

fn gallery_current() -> Option<Slot> {
    Some(Slot {
        day_index: 0,
        session_index: 1,
    })
}

/// Auto placement of the gallery's unpinned tasks around the pinned Thursday booking.
fn gallery_auto_place() -> (Vec<PlacedPart>, Vec<String>) {
    let tasks: Vec<ScheduledTask> = gallery_queue()
        .into_iter()
        .filter(|t| t.pinned_slot.is_none())
        .collect();
    let pinned_booking = [(
        Slot {
            day_index: 3,
            session_index: 0,
        },
        0.9,
    )];
    place(&tasks, &pinned_booking, (4, 3), 1.0, 0.2, gallery_current())
}

#[test]
fn gallery_auto_slotting_places_six_whole_and_splits_one_pair() {
    let (parts, unplaced) = gallery_auto_place();
    let mut placed: Vec<(String, usize, usize)> = parts
        .iter()
        .map(|p| (p.planned_task.clone(), p.day_index, p.session_index))
        .collect();
    placed.sort();
    let expected: Vec<(String, usize, usize)> = [
        ("t1", 0, 2),
        ("t2", 1, 0),
        ("t3", 1, 1),
        ("t3", 1, 2),
        ("t4", 2, 0),
        ("t5", 2, 1),
        ("t6", 2, 2),
        ("t7", 3, 1),
    ]
    .iter()
    .map(|(id, d, s)| (id.to_string(), *d, *s))
    .collect();
    assert_eq!(placed, expected);
    assert_eq!(unplaced, vec!["t8", "t9", "t10"]);
}

#[test]
fn gallery_split_task_parts_add_back_to_the_original_share() {
    let (parts, _) = gallery_auto_place();
    let split: Vec<_> = parts.iter().filter(|p| p.planned_task == "t3").collect();
    assert_eq!(split.len(), 2);
    assert!(split.iter().all(|p| p.part_count == 2));
    assert!(close(split.iter().map(|p| p.usage_share).sum::<f64>(), 1.9));
}

#[test]
fn auto_slotting_leaves_the_session_in_progress_empty() {
    let current = Some(Slot {
        day_index: 0,
        session_index: 0,
    });
    let (parts, unplaced) = place(&[task("t", 0.5)], &[], (1, 2), 1.0, 0.1, current);
    assert!(unplaced.is_empty());
    assert_eq!(parts[0].session_index, 1);
}

#[test]
fn task_that_fits_one_session_without_room_stays_whole_and_oversize_is_divided() {
    let occupied = [
        (
            Slot {
                day_index: 0,
                session_index: 0,
            },
            0.6,
        ),
        (
            Slot {
                day_index: 0,
                session_index: 1,
            },
            0.6,
        ),
    ];
    let (parts, unplaced) = place(&[task("fits", 0.5)], &occupied, (1, 2), 1.0, 0.1, None);
    assert_eq!(unplaced, vec!["fits".to_string()]);
    assert!(parts.is_empty());
    let (parts, unplaced) = place(&[task("over", 1.5)], &[], (1, 2), 1.0, 0.1, None);
    assert!(unplaced.is_empty());
    assert_eq!(parts.len(), 2);
    assert!(parts.iter().all(|p| p.part_count == 2));
}

#[test]
fn gallery_at_rest_shows_split_pair_pinned_card_and_unplaceable_backlog() {
    fn app() -> Element {
        rsx! {
            SessionPackingPlanner {
                task_queue: gallery_queue(),
                day_headers: vec!["Mon".into(), "Tue".into(), "Wed".into(), "Thu".into()],
                row_headers: vec!["07:00".into(), "12:00".into(), "17:00".into()],
                current_slot: gallery_current(),
                now_fraction: 0.35,
                session_budget: 1.0,
                smallest_fragment: 0.2,
                initial_mode: PackMode::Auto,
                auto_delay: 0,
            }
        }
    }
    let html = render(app);
    assert_eq!(html.matches(">part 1 of 2<").count(), 1);
    assert_eq!(html.matches(">part 2 of 2<").count(), 1);
    assert_eq!(html.matches("pinned").count(), 1);
    assert_eq!(html.matches("No session has room for this card").count(), 3);
    assert!(html.contains("Unplaced"));
    assert_eq!(html.matches("class=\"kit-pack__card\"").count(), 12);
    assert_eq!(html.matches("In progress").count(), 1);
    assert_eq!(html.matches("kit-pack__nowline").count(), 1);
    assert_eq!(html.matches("data-current=\"true\"").count(), 1);
    assert_eq!(html.matches("data-elapsed=\"true\"").count(), 1);
    assert_eq!(html.matches("% used").count(), 12);
    for label in ["07:00", "12:00", "17:00", "Mon", "Tue", "Wed", "Thu"] {
        assert!(html.contains(label), "missing {label}");
    }
    assert!(html.find("Unplaced").unwrap() < html.find("role=\"grid\"").unwrap());
    assert_eq!(html.matches("aria-checked=\"true\"").count(), 1);
    let checked = html.find("aria-checked=\"true\"").unwrap();
    assert!(html[checked..].find(">Auto<").unwrap() < 200);
}

thread_local! {
    static WITH_LATE_TASK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn growing_planner() -> Element {
    let mut queue = vec![task("first", 0.4), task("second", 0.4)];
    if WITH_LATE_TASK.with(|flag| flag.get()) {
        queue.push(task("late arrival", 0.4));
    }
    rsx! {
        SessionPackingPlanner {
            task_queue: queue,
            day_headers: vec!["Mon".into(), "Tue".into()],
            row_headers: vec!["07:00".into()],
            initial_mode: PackMode::Auto,
            auto_delay: 10,
        }
    }
}

/// Runs effects and spawned tasks until they settle; `sleep` resolves at once off wasm.
fn pump(dom: &mut VirtualDom) {
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    for _ in 0..50 {
        let _ = std::pin::pin!(dom.wait_for_work()).poll(&mut cx);
        dom.render_immediate_to_vec();
    }
}

#[test]
fn a_task_added_after_the_auto_plan_settles_is_placed_into_the_grid() {
    WITH_LATE_TASK.with(|flag| flag.set(false));
    let mut dom = VirtualDom::new(growing_planner);
    dom.rebuild_in_place();
    pump(&mut dom);
    let html = dioxus_ssr::render(&dom);
    let grid = html.find("role=\"grid\"").expect("grid");
    assert!(html[grid..].contains(">second<"));
    WITH_LATE_TASK.with(|flag| flag.set(true));
    dom.mark_dirty(ScopeId::APP);
    pump(&mut dom);
    let html = dioxus_ssr::render(&dom);
    let grid = html.find("role=\"grid\"").expect("grid");
    assert!(html[grid..].contains(">late arrival<"));
}
