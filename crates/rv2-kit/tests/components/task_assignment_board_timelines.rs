use crate::close;
use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::task_assignment_board::{
    TaskAssignmentBoard, WorkItem, Worker, assign, busy_until, least_busy, next_auto, queue_for,
    queued_cost, unassigned,
};

fn worker(id: &str, busy: f64, rate: f64) -> Worker {
    Worker {
        worker_id: id.to_string(),
        worker_name: id.to_string(),
        worker_model_name: None,
        worker_avatar: None,
        busy_minutes: busy,
        cost_per_minute: rate,
    }
}

fn item(id: &str, est: f64, who: Option<&str>) -> WorkItem {
    WorkItem {
        work_id: id.to_string(),
        work_title: id.to_string(),
        estimate_minutes: est,
        required_tools: vec![],
        assigned_worker_id: who.map(str::to_string),
    }
}

#[test]
fn busy_until_adds_busy_and_queue_estimates() {
    let w = worker("a", 10.0, 0.5);
    let items = vec![item("x", 5.0, Some("a")), item("y", 7.0, Some("a"))];
    let queue = queue_for(&items, "a");
    assert!(close(busy_until(100.0, &w, &queue), 122.0));
    assert!(close(queued_cost(&w, &queue), 11.0));
}

#[test]
fn automatic_assigns_first_unassigned_to_least_busy() {
    let workers = vec![worker("a", 30.0, 1.0), worker("b", 5.0, 1.0)];
    let items = vec![item("x", 3.0, None), item("y", 2.0, Some("a"))];
    assert_eq!(least_busy(&workers, &items), Some("b".to_string()));
    assert_eq!(
        next_auto(&workers, &items),
        Some(("x".to_string(), "b".to_string()))
    );
    let assigned = assign(&items, "x", Some("b"));
    assert_eq!(unassigned(&assigned, &workers).len(), 0);
}

#[test]
fn board_renders_overflow_chip_after_three_items() {
    fn app() -> Element {
        let workers = vec![worker("a", 0.0, 1.0)];
        let items = (0..5)
            .map(|i| item(&format!("i{i}"), 1.0, Some("a")))
            .collect();
        rsx! { TaskAssignmentBoard { worker_list: workers, work_items: items } }
    }
    let html = render(app);
    assert!(html.contains("+2"));
}
