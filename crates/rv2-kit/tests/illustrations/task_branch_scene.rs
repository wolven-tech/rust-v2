use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::illustrations::task_branch_scene::{
    Assignee, ClientNode, NestedCard, Person, Role, SideNode, SubtaskCard, TaskBranchScene,
    TaskCard, initials,
};

#[test]
fn initials_take_the_first_letter_of_up_to_two_words() {
    assert_eq!(initials("Ada Lovelace"), "AL");
    assert_eq!(initials("grace hopper weaver"), "GH");
    assert_eq!(initials(""), "");
}

fn owner(id: &str, avatar: &str) -> Assignee {
    Assignee {
        id: id.to_string(),
        avatar: avatar.to_string(),
    }
}

fn branch_app() -> Element {
    rsx! {
        TaskBranchScene {
            client: ClientNode {
                label: "Client: Northwind Foods".to_string(),
                connection_status: "Connected".to_string(),
            },
            task: TaskCard {
                title: "Task: Q4 onboarding deck".to_string(),
                assignees: vec![owner("ada", "AL"), owner("sam", "SR")],
                tool_icons: vec![],
            },
            side: SideNode {
                label: "Client notes".to_string(),
                meta: "3 notes".to_string(),
            },
            subtasks: SubtaskCard {
                title: "Subtasks: draft the outline".to_string(),
                assignees: vec![owner("a", "A1"), owner("b", "B2"), owner("c", "C3")],
                nested: Some(NestedCard {
                    title: "Subtask 1: draft the outline".to_string(),
                    assignees: vec![owner("d", "D4")],
                    tool_icons: vec![],
                }),
            },
            split_label: "Role split".to_string(),
            role: Role {
                id: "pm".to_string(),
                title: "Project manager".to_string(),
                subline: "Owns the timeline".to_string(),
                person: Person { name: "Dana Miller".to_string(), avatar: "DM".to_string() },
                tool_icons: vec![],
            },
            ghost_role: Some(Role {
                id: "design".to_string(),
                title: "Design lead".to_string(),
                subline: "Owns the look".to_string(),
                person: Person { name: "Mia Lee".to_string(), avatar: "ML".to_string() },
                tool_icons: vec![],
            }),
        }
    }
}

#[test]
fn branch_scene_lists_each_owner_and_is_decorative() {
    let html = render(branch_app);
    assert_eq!(html.matches("kit-branch__avatar\" data-id=").count(), 6);
    assert!(html.contains("data-id=\"ada\""));
    assert!(html.contains("data-id=\"sam\""));
    assert!(html.contains("Connected"));
    assert!(html.contains("aria-hidden=\"true\""));
    assert!(html.contains("kit-branch__node--role"));
    assert!(!html.contains("data-hot"));
}

#[test]
fn branch_scene_at_rest_has_seven_cards_one_chip_and_six_connectors() {
    let html = render(branch_app);
    for node in [
        "client", "task", "side", "subtasks", "nested", "role", "ghost",
    ] {
        assert_eq!(
            html.matches(&format!("data-node=\"{node}\"")).count(),
            1,
            "one {node} card"
        );
    }
    assert_eq!(html.matches("kit-branch__chip").count(), 1);
    let connectors: std::collections::BTreeSet<&str> = html
        .split("data-connector=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
    assert_eq!(connectors.len(), 6, "six connectors: {connectors:?}");
    assert!(html.contains("Role split"));
}

#[test]
fn branch_scene_side_connector_carries_no_text() {
    let html = render(branch_app);
    assert!(html.contains(
        "<span class=\"kit-branch__link kit-branch__link--task-side\" data-connector=\"task-side\" data-touch=\"task side\"></span>"
    ));
}

#[test]
fn branch_scene_only_the_role_split_chip_sits_on_a_connector() {
    let html = render(branch_app);
    assert_eq!(html.matches("kit-branch__chip").count(), 1);
    assert_eq!(html.matches("kit-branch__link--roles").count(), 1);
    assert!(!html.contains("kit-branch__link--split-"));
}

#[test]
fn branch_scene_has_three_background_rings_and_a_side_node_icon() {
    let html = render(branch_app);
    assert_eq!(
        html.matches("kit-branch__ring kit-branch__ring--").count(),
        3
    );
    assert!(html.contains("kit-branch__side-icon"));
}
