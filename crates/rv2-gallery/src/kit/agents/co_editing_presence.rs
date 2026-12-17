use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn CoEditingPresenceDemo() -> Element {
    use rv2_kit::agents::co_editing_presence::{
        Block, BlockKind, CoEditingPresence, ImageBlock, Participant, Pin, Position, Proposal,
        TableCell, View, WrapSide,
    };
    use std::collections::BTreeMap;
    const SAMPLE_IMAGE: &str = "data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 9'><rect width='16' height='9' fill='%23cbd5e1'/><rect x='2' y='2' width='12' height='5' rx='1' fill='%2364748b'/></svg>";
    let mut last = use_signal(String::new);
    let mut active_view = use_signal(|| Some("doc".to_string()));
    let block = |id: &str, kind: BlockKind, text: &str| Block {
        id: id.into(),
        kind,
        text: text.into(),
        image: None,
        cell_grid: vec![],
    };
    let content = vec![
        block("b1", BlockKind::Title, "Launch plan"),
        block("b2", BlockKind::Heading, "Goals"),
        block(
            "b3",
            BlockKind::Paragraph,
            "Ship the kit gallery before the review on Friday.",
        ),
        block("b4", BlockKind::Item, "Verify every component in a browser"),
        block("b5", BlockKind::Item, "Check each card in dark theme"),
        block("b6", BlockKind::Item, "Record the gaps in the review notes"),
        block("b7", BlockKind::Heading, "Owners"),
        block(
            "b8",
            BlockKind::Paragraph,
            "Ada leads the build. Ben owns the review.",
        ),
        Block {
            id: "b9".into(),
            kind: BlockKind::Table,
            text: String::new(),
            image: None,
            cell_grid: [
                vec![("Owner", None), ("Task", None), ("Status", None)],
                vec![("Ada", None), ("Build", None), ("On track", Some("ok"))],
                vec![("Ben", None), ("Review", None), ("Waiting", None)],
            ]
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .map(|(text, badge)| TableCell {
                        text: text.into(),
                        badge_key: badge.map(Into::into),
                    })
                    .collect()
            })
            .collect(),
        },
        Block {
            id: "b10".into(),
            kind: BlockKind::Image,
            text: "Gallery at 1280px".into(),
            image: Some(ImageBlock {
                column_fraction: 0.6,
                aspect: 16.0 / 9.0,
                wrap_side: WrapSide::Right,
                is_loading: false,
                source_url: Some(SAMPLE_IMAGE.into()),
                description: Some("Kit gallery preview".into()),
            }),
            cell_grid: vec![],
        },
        block(
            "b11",
            BlockKind::Paragraph,
            "Ship the light and dark themes together. The review reads the gallery at three widths.",
        ),
    ];
    let content: Vec<Block> = if active_view().as_deref() == Some("outline") {
        content
            .into_iter()
            .filter(|b| {
                matches!(
                    b.kind,
                    BlockKind::Title | BlockKind::Heading | BlockKind::Item
                )
            })
            .collect()
    } else {
        content
    };
    let participant = |id: &str, name: &str, palette: &str, spend: f64| Participant {
        id: id.into(),
        name: name.into(),
        palette_key: Some(palette.into()),
        picture: None,
        wash_key: None,
        spend: Some(spend),
    };
    let participants = vec![
        participant("u1", "Ada", "blue", 0.02),
        participant("u2", "Ben", "amber", 0.01),
        participant("u3", "Dee", "violet", 0.03),
        participant("u4", "Cy", "emerald", 0.01),
    ];
    let at = |block: &str, offset: Option<usize>, activity: Option<&str>, typing: bool| Position {
        block_id: block.into(),
        offset,
        in_proposal: None,
        selection: None,
        activity: activity.map(Into::into),
        is_typing: typing,
    };
    let positions = BTreeMap::from([
        ("u1".to_string(), at("b3", Some(4), Some("editing"), true)),
        (
            "u2".to_string(),
            at("b4", Some(7), Some("reviewing"), false),
        ),
        (
            "u3".to_string(),
            Position {
                selection: Some(0..41),
                ..at("b8", Some(0), Some("drafting notes"), false)
            },
        ),
        (
            "u4".to_string(),
            at("b6", Some(12), Some("checking"), false),
        ),
    ]);
    let pins = vec![Pin {
        id: "pin1".into(),
        participant_id: "u1".into(),
        block_id: "b8".into(),
        offset: Some(4),
        horizontal_fraction: None,
        vertical_offset: None,
        body: "Can we name the owner?".into(),
        is_open: false,
    }];
    let proposals = vec![
        Proposal {
            id: "pr1".into(),
            participant_id: "u2".into(),
            block_id: "b3".into(),
            offset: 0,
            removal: Some("Ship".into()),
            insertion: Some("Land".into()),
            reason: Some("Tighter verb".into()),
        },
        Proposal {
            id: "pr2".into(),
            participant_id: "u3".into(),
            block_id: "b5".into(),
            offset: 29,
            removal: None,
            insertion: Some(" and light".into()),
            reason: Some("Covers both themes".into()),
        },
    ];
    let views = vec![
        View {
            id: "doc".into(),
            caption: "Document".into(),
        },
        View {
            id: "outline".into(),
            caption: "Outline".into(),
        },
    ];
    rsx! {
        Item { slug: "co-editing-presence", name: "CoEditingPresence",
            CoEditingPresence {
                heading: "Workspace / Launch plan",
                page_height: 520,
                participants,
                content,
                positions,
                pins,
                proposals,
                views,
                active_view: active_view(),
                on_view_change: move |v: String| {
                    last.set(format!("view {v}"));
                    active_view.set(Some(v));
                },
                on_apply: move |p: Proposal| last.set(format!("apply {}", p.id)),
                on_dismiss: move |p: Proposal| last.set(format!("dismiss {}", p.id)),
                on_apply_all: move |_| last.set("apply all".into()),
                on_pin_close: move |p: Pin| last.set(format!("close pin {}", p.id)),
                on_pin_reply: move |(p, t): (Pin, String)| last.set(format!("reply {} {t}", p.id)),
            }
            div { class: "gl-out", "data-out": "co-editing-presence", "{last()}" }
        }
    }
}
