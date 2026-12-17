use crate::kit::Item;
use crate::kit::illustrations::glyph;
use dioxus::prelude::*;

#[component]
pub fn TaskBranchDemo() -> Element {
    use rv2_kit::illustrations::task_branch_scene::{
        Assignee, ClientNode, NestedCard, Person, Role, SideNode, SubtaskCard, TaskBranchScene,
        TaskCard,
    };
    let owner = |id: &str, avatar: &str| Assignee {
        id: id.to_string(),
        avatar: avatar.to_string(),
    };
    let icons = |count: usize| (0..count).map(|_| glyph()).collect::<Vec<_>>();
    rsx! {
        Item { slug: "task-branch-scene", name: "TaskBranchScene",
            div { style: "width: min(100%, 880px); margin: 0 auto;",
                TaskBranchScene {
                    client: ClientNode {
                        label: "Client: Northwind Foods".to_string(),
                        connection_status: "Connected".to_string(),
                    },
                    task: TaskCard {
                        title: "Task: Q4 onboarding deck".to_string(),
                        assignees: vec![owner("al", "AL"), owner("sr", "SR")],
                        tool_icons: icons(5),
                    },
                    side: SideNode {
                        label: "Client notes".to_string(),
                        meta: "3 notes".to_string(),
                    },
                    subtasks: SubtaskCard {
                        title: "Subtasks: draft the outline".to_string(),
                        assignees: vec![owner("dm", "DM"), owner("ml", "ML"), owner("jk", "JK")],
                        nested: Some(NestedCard {
                            title: "Subtask 1: draft the outline".to_string(),
                            assignees: vec![owner("al", "AL")],
                            tool_icons: icons(4),
                        }),
                    },
                    split_label: "Role split".to_string(),
                    role: Role {
                        id: "pm".to_string(),
                        title: "Project manager".to_string(),
                        subline: "Owns the timeline".to_string(),
                        person: Person { name: "Dana Miller".to_string(), avatar: "DM".to_string() },
                        tool_icons: icons(3),
                    },
                    ghost_role: Some(Role {
                        id: "design".to_string(),
                        title: "Design lead".to_string(),
                        subline: "Owns the look".to_string(),
                        person: Person { name: "Mia Lee".to_string(), avatar: "ML".to_string() },
                        tool_icons: icons(3),
                    }),
                    tool_tag: "Stack",
                }
            }
        }
    }
}
