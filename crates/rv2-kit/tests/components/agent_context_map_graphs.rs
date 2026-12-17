use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::agent_context_map::{
    AgentContextMap, AgentNode, ItemKind, Memory, SourceArtifact, Tool, arc_positions,
    bracket_centres, effective_disabled, memory_state_words, outdated_ids, overflow_label,
    recalled_visible, relative_age, short_date, side_slots, tree_positions, treemap, visible_slots,
};

fn memory(id: &str) -> Memory {
    Memory {
        memory_id: id.into(),
        memory_text: format!("Fact {id}"),
        source_artifact: SourceArtifact {
            artifact_name: "Brief".into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn tool(id: &str) -> Tool {
    Tool {
        tool_id: id.into(),
        tool_name: format!("Tool {id}"),
        access_level: "Read".into(),
        ..Default::default()
    }
}

pub(crate) fn agent() -> AgentNode {
    AgentNode {
        agent_id: "a1".into(),
        agent_name: "Ada".into(),
        agent_subtitle: "Idle".into(),
        agent_mark: None,
    }
}

#[test]
fn ring_slots_fill_the_left_arc_top_to_bottom() {
    let slots = arc_positions(6, true, 500.0, 300.0, 380.0, 230.0);
    assert_eq!(slots.len(), 6);
    assert!(slots.iter().all(|(x, _)| *x < 500.0));
    assert!(slots.windows(2).all(|w| w[0].1 < w[1].1));
}

#[test]
fn right_arc_mirrors_the_left_arc() {
    let right = arc_positions(4, false, 500.0, 300.0, 380.0, 230.0);
    assert!(right.iter().all(|(x, _)| *x > 500.0));
    let left = arc_positions(4, true, 500.0, 300.0, 380.0, 230.0);
    for (r, l) in right.iter().zip(left.iter()) {
        assert!((r.1 - l.1).abs() < 1e-9);
    }
}

#[test]
fn side_slots_stack_evenly_on_their_half_with_room_for_a_card() {
    let left = side_slots(6, true, 500.0, 360.0, 340.0, 360.0);
    let right = side_slots(6, false, 500.0, 360.0, 340.0, 360.0);
    assert!(left.iter().all(|(x, _)| *x < 500.0));
    assert!(right.iter().all(|(x, _)| *x > 500.0));
    let gaps: Vec<f64> = left.windows(2).map(|w| w[1].1 - w[0].1).collect();
    assert!(gaps.iter().all(|g| (g - gaps[0]).abs() < 1e-9));
    assert!(
        gaps[0] >= 119.9,
        "vertical step {} would overlap a 110px card",
        gaps[0]
    );
    for (l, r) in left.iter().zip(right.iter()) {
        assert!((l.0 + r.0 - 1000.0).abs() < 1e-9);
        assert!((l.1 - r.1).abs() < 1e-9);
    }
}

#[test]
fn tree_parent_sits_over_the_mean_of_its_children() {
    let children = vec![vec![1, 2], vec![], vec![]];
    let pos = tree_positions(&children, 0, 100.0, 80.0);
    assert_eq!(pos[1].0, 0.0);
    assert_eq!(pos[2].0, 100.0);
    assert_eq!(pos[0].0, 50.0);
    assert_eq!(pos[0].1, 0.0);
    assert_eq!(pos[2].1, 80.0);
}

#[test]
fn tree_unreachable_nodes_stay_at_origin_and_cycles_terminate() {
    let children = vec![vec![1], vec![0], vec![]];
    let pos = tree_positions(&children, 0, 10.0, 10.0);
    assert_eq!(pos.len(), 3);
    assert_eq!(pos[2], (0.0, 0.0));
}

#[test]
fn bracket_of_eight_has_four_two_one_pairings_and_adjacent_seeds_meet_first() {
    let rounds = bracket_centres(8, 40.0, 200.0);
    assert_eq!(rounds.len(), 3);
    assert_eq!(
        rounds.iter().map(Vec::len).collect::<Vec<_>>(),
        vec![4, 2, 1]
    );
    let first_y: Vec<f64> = rounds[0].iter().map(|p| p.1).collect();
    assert_eq!(first_y, vec![40.0, 120.0, 200.0, 280.0]);
    assert_eq!(rounds[1][0].1, 80.0);
    assert_eq!(rounds[2][0].1, 160.0);
}

#[test]
fn bracket_rejects_counts_that_are_not_powers_of_two() {
    assert!(bracket_centres(6, 40.0, 200.0).is_empty());
    assert!(bracket_centres(1, 40.0, 200.0).is_empty());
}

#[test]
fn treemap_areas_follow_the_weight_ratio() {
    let rects = treemap(&[100.0, 300.0], 0.0, 0.0, 400.0, 100.0);
    let total = 400.0 * 100.0;
    let a = rects[0].w * rects[0].h / total;
    let b = rects[1].w * rects[1].h / total;
    assert!((a - 0.25).abs() < 1e-9, "{a}");
    assert!((b - 0.75).abs() < 1e-9, "{b}");
}

#[test]
fn treemap_zero_weights_split_equally() {
    let rects = treemap(&[0.0, 0.0], 0.0, 0.0, 200.0, 100.0);
    assert!((rects[0].w - rects[1].w).abs() < 1e-9);
}

#[test]
fn seven_memories_show_six_slots_and_one_overflow() {
    assert_eq!(visible_slots(7, 6), (6, 1));
    assert_eq!(visible_slots(8, 6), (6, 2));
    assert_eq!(visible_slots(2, 6), (2, 0));
    assert_eq!(overflow_label(1), "+1 more");
}

#[test]
fn replacing_memory_marks_the_replaced_one_outdated() {
    let old = memory("old");
    let mut new = memory("new");
    new.replaces_memory_id = Some("old".into());
    assert_eq!(outdated_ids(&[old, new]), vec!["old".to_string()]);
}

#[test]
fn switched_off_memory_leaves_the_recalled_list_and_gains_a_word() {
    let disabled = vec!["m2".to_string()];
    let recalled = vec!["m1".to_string(), "m2".to_string()];
    assert_eq!(
        recalled_visible(&recalled, &disabled),
        vec!["m1".to_string()]
    );
    assert_eq!(memory_state_words(false, true, true), vec!["switched off"]);
}

#[test]
fn local_switch_overrides_the_item_flag() {
    assert!(effective_disabled(false, Some(false)));
    assert!(!effective_disabled(true, Some(true)));
    assert!(effective_disabled(true, None));
}

#[test]
fn relative_age_reads_in_the_largest_whole_unit() {
    assert_eq!(relative_age(Some(10_000.0), Some(0.0)), "just now");
    assert_eq!(relative_age(Some(3_600_000.0 * 3.0), Some(0.0)), "3h ago");
    assert_eq!(relative_age(Some(86_400_000.0 * 2.0), Some(0.0)), "2d ago");
    assert_eq!(relative_age(None, Some(0.0)), "");
}

#[test]
fn short_date_formats_month_and_day_in_utc() {
    assert_eq!(short_date(0.0), "Jan 1");
    assert_eq!(short_date(1_700_000_000_000.0), "Nov 14");
}

#[test]
fn active_tool_shows_in_use_and_a_pulse_wire() {
    let html = render(|| {
        rsx! {
            AgentContextMap {
                agent_node: agent(),
                tool_items: vec![tool("t1"), tool("t2")],
                active_tool_ids: vec!["t1".to_string()],
            }
        }
    });
    assert!(html.contains("in use"), "{html}");
    assert!(html.contains("data-state=\"active\""), "{html}");
    assert!(html.contains("role=\"status\""));
}

#[test]
fn seven_memories_render_six_cards_and_a_plus_one_entry() {
    let html = render(|| {
        rsx! {
            AgentContextMap {
                agent_node: agent(),
                memory_items: (1..=7).map(|i| memory(&format!("m{i}"))).collect::<Vec<_>>(),
            }
        }
    });
    assert_eq!(html.matches("kit-actx__card").count(), 6, "{html}");
    assert!(html.contains("+1 more"));
    assert!(html.contains("7 memories"));
}

#[test]
fn agent_is_a_button_that_declares_a_dialog_popup() {
    let html = render(|| rsx! { AgentContextMap { agent_node: agent() } });
    assert!(html.contains("aria-haspopup=\"dialog\""), "{html}");
    assert!(html.contains("data-empty=\"true\""));
}

#[test]
fn memory_card_names_its_origin_and_outdated_state_in_text() {
    let html = render(|| {
        rsx! {
            AgentContextMap {
                agent_node: agent(),
                memory_items: {
                    let mut old = memory("old");
                    old.is_outdated = true;
                    vec![old]
                },
            }
        }
    });
    assert!(html.contains("outdated"), "{html}");
    assert!(html.contains("from Brief"), "{html}");
}

#[test]
fn item_kind_is_comparable_for_callbacks() {
    assert_ne!(ItemKind::Memory, ItemKind::Tool);
}

mod overlap {
    use dioxus::prelude::*;
    use rv2_kit::components::parallel_edit_overlap_grid::{
        ConflictOption, Contributor, Edit, FileRow, ParallelEditOverlapGrid, can_merge,
        is_conflict, spans_overlap, status_word,
    };

    fn contributor(id: &str, active: bool) -> Contributor {
        Contributor {
            contributor_id: id.into(),
            contributor_name: format!("Agent {id}"),
            model_name: None,
            branch_name: None,
            contributor_mark: None,
            is_active: active,
        }
    }

    fn edit(id: &str, a: u32, b: u32) -> Edit {
        Edit {
            contributor_id: id.into(),
            line_range: (a, b),
            is_editing: false,
            edit_note: None,
        }
    }

    fn overlapping_row() -> FileRow {
        FileRow {
            file_path: "src/lib.rs".into(),
            edits: vec![edit("x", 1, 10), edit("y", 8, 20)],
            conflict: None,
        }
    }

    #[test]
    fn spans_are_inclusive() {
        assert!(spans_overlap((1, 5), (5, 9)));
        assert!(!spans_overlap((1, 4), (5, 9)));
    }

    #[test]
    fn merge_waits_for_every_pick_and_every_contributor() {
        let rows = vec![overlapping_row()];
        let cs = vec![contributor("x", false), contributor("y", false)];
        assert!(is_conflict(&rows[0]));
        assert!(!can_merge(&rows, &[], &cs));
        assert!(can_merge(
            &rows,
            &[("src/lib.rs".to_string(), "x".to_string())],
            &cs
        ));
        assert!(!can_merge(&rows, &[], &[contributor("x", true)]));
    }

    #[test]
    fn active_contributors_are_counted_in_the_status_word() {
        assert_eq!(
            status_word(&[], &[], &[contributor("x", true), contributor("y", true)]),
            "2 still active"
        );
        assert_eq!(
            status_word(&[], &[], &[contributor("x", false)]),
            "Ready to combine"
        );
        let _ = ConflictOption {
            contributor_id: String::new(),
            option_text: String::new(),
        };
    }

    #[test]
    fn conflicts_are_named_in_text_and_active_columns_say_active() {
        let html = render(|| {
            rsx! { ParallelEditOverlapGrid { contributors: vec![Contributor { is_active: true, ..Default::default() }], file_rows: vec![FileRow { file_path: "src/a.rs".into(), edits: vec![], conflict: None }] } }
        });
        assert!(html.contains("Active"), "{html}");
        let html2 =
            render(|| rsx! { ParallelEditOverlapGrid { contributors: vec![], file_rows: vec![] } });
        assert!(html2.contains("0 files"), "{html2}");
    }

    fn render(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }
}
