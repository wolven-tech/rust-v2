use dioxus::prelude::*;
use rv2_kit::components::research_run_board::{
    AgentInfo, ResearchRunBoard, RunStatus, Section, SectionStatus, Source, SourceStatus,
};

fn demo_agent() -> AgentInfo {
    AgentInfo {
        id: "research-assistant".into(),
        name: "Research assistant".into(),
        model: Some("Model A".into()),
        logo: None,
    }
}

fn demo_sources() -> Vec<Source> {
    fn src(id: &str, title: &str, domain: &str, status: SourceStatus) -> Source {
        Source {
            id: id.into(),
            title: title.into(),
            domain: domain.into(),
            status,
            ..Source::default()
        }
    }
    let mut list = vec![
        src(
            "billing",
            "Billing overview",
            "billing.example",
            SourceStatus::Read,
        ),
        src(
            "plans",
            "Plan comparison notes",
            "plans.example",
            SourceStatus::Read,
        ),
        src(
            "credits",
            "Usage credits explainer",
            "credits.example",
            SourceStatus::Read,
        ),
        src(
            "seats",
            "Team seat changes",
            "seats.example",
            SourceStatus::Reading,
        ),
        src(
            "overage",
            "Overage policy",
            "overage.example",
            SourceStatus::Queued,
        ),
        src(
            "enterprise",
            "Enterprise pricing page",
            "enterprise.example",
            SourceStatus::Queued,
        ),
        src(
            "analyst",
            "Analyst note on bundling",
            "analyst.example",
            SourceStatus::Queued,
        ),
        src(
            "archive",
            "Archived pricing snapshot",
            "archive.example",
            SourceStatus::Skipped,
        ),
    ];
    list[0].section_ids = vec!["plan-structures".into()];
    list[1].section_ids = vec!["plan-structures".into()];
    list[2].section_ids = vec!["limits".into()];
    list[3].section_ids = vec!["limits".into()];
    list[3].quote = Some("Seat counts now reset at the start of each billing cycle.".into());
    list[3].mark = Some("Current change".into());
    list[2].quote = Some("Credits roll over for one cycle before they expire.".into());
    list[2].mark = Some("Mechanics".into());
    list[4].section_ids = vec!["overage".into()];
    list[6].section_ids = vec!["bundling".into()];
    list
}

fn demo_sections() -> Vec<Section> {
    let plan = Section {
        id: "plan-structures".into(),
        title: "Plan structures in use".into(),
        status: SectionStatus::Done,
        summary: Some("Most tools sell a base seat price with a pooled allowance on top.".into()),
        words: Some(412),
        cite_ids: vec!["billing".into(), "plans".into(), "credits".into()],
        ..Section::default()
    };
    let limits = Section {
        id: "limits".into(),
        title: "How limits are priced".into(),
        status: SectionStatus::Writing,
        summary: Some("Limits scale with seat count, and credits absorb the overflow.".into()),
        words: Some(96),
        cite_ids: vec!["credits".into(), "seats".into()],
        ..Section::default()
    };
    let overage = Section {
        id: "overage".into(),
        title: "Overage terms".into(),
        status: SectionStatus::Queued,
        ..Section::default()
    };
    let bundling = Section {
        id: "bundling".into(),
        title: "Bundling trends".into(),
        status: SectionStatus::Queued,
        ..Section::default()
    };
    let watch = Section {
        id: "watch".into(),
        title: "What to watch next".into(),
        status: SectionStatus::Queued,
        deeper: true,
        ..Section::default()
    };
    vec![plan, limits, overage, bundling, watch]
}

/// The run as it looks once the agent has read everything it kept and written every section.
fn finished(sources: &[Source], sections: &[Section]) -> (Vec<Source>, Vec<Section>) {
    let sources = sources
        .iter()
        .map(|source| {
            let mut next = source.clone();
            if matches!(next.status, SourceStatus::Reading | SourceStatus::Queued) {
                next.status = SourceStatus::Read;
            }
            next
        })
        .collect();
    let sections = sections
        .iter()
        .enumerate()
        .map(|(index, section)| {
            let mut next = section.clone();
            next.status = SectionStatus::Done;
            next.words = Some(300 + 110 * index as u32);
            next
        })
        .collect();
    (sources, sections)
}

#[component]
pub fn ResearchRunBoardDemo() -> Element {
    let mut status = use_signal(|| RunStatus::Running);
    let mut sources = use_signal(demo_sources);
    let mut sections = use_signal(demo_sections);
    let mut note = use_signal(String::new);

    rsx! {
        div { class: "kit-gallery-demo",
            p { class: "kit-gallery-demo__note", "aria-live": "polite", "{note}" }
            ResearchRunBoard {
                question: "How are seat-based pricing tools changing their usage limits?",
                sources: sources(),
                sections: sections(),
                agent: demo_agent(),
                elapsed_seconds: 754_u64,
                status: status(),
                on_stop: move |_: ()| {
                    status.set(RunStatus::Stopped);
                    note.set("Run stopped. Motion has ceased.".to_string());
                },
                on_deeper: move |id: String| {
                    let title = sections
                        .peek()
                        .iter()
                        .find(|section| section.id == id)
                        .map(|section| section.title.clone())
                        .unwrap_or_default();
                    note.set(format!("Dig deeper queued for {title}."));
                },
                on_open: move |_: ()| note.set("Opening the report.".to_string()),
            }
            div { class: "kit-gallery-demo__controls",
                button {
                    r#type: "button",
                    onclick: move |_| {
                        let (next_sources, next_sections) = finished(&sources.peek(), &sections.peek());
                        sources.set(next_sources);
                        sections.set(next_sections);
                        status.set(RunStatus::Done);
                        note.set(String::new());
                    },
                    "Finish run"
                }
                button {
                    r#type: "button",
                    onclick: move |_| {
                        sources.set(demo_sources());
                        sections.set(demo_sections());
                        status.set(RunStatus::Running);
                        note.set(String::new());
                    },
                    "Start over"
                }
            }
        }
    }
}
