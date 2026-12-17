use dioxus::prelude::*;
use rv2_kit::agents::step_loop_row::{
    AgentRef, Artifact, ArtifactKind, Loop, ModelRef, Selection, Step, StepLoopRow, StepStatus,
    ToolRef,
};

fn tool(name: &str) -> ToolRef {
    ToolRef {
        name: name.into(),
        logo: None,
    }
}

fn demo_steps() -> Vec<Step> {
    let mut draft = Step::new("draft", "Draft", StepStatus::Done);
    draft.summary = "Outlining the change set".into();
    draft.elapsed_ms = Some(48_000);
    draft.tokens = Some(4_800);
    draft.model = ModelRef {
        name: "Atlas 1".into(),
        logo: None,
    };

    let mut implement = Step::new("implement", "Implement", StepStatus::Done);
    implement.summary = "Applied the migration and config changes".into();
    implement.elapsed_ms = Some(192_000);
    implement.tokens = Some(48_000);
    implement.model = ModelRef {
        name: "Atlas 1".into(),
        logo: None,
    };
    implement.tools = vec![tool("repository"), tool("package registry")];

    let mut verify = Step::new("verify", "Verify", StepStatus::Failed);
    verify.summary = "Two integration checks failed".into();
    verify.elapsed_ms = Some(74_000);
    verify.tokens = Some(212_400);
    verify.model = ModelRef {
        name: "Forge 2".into(),
        logo: None,
    };
    verify.tools = vec![tool("test runner"), tool("staging preview")];

    let mut review = Step::new("review", "Peer review", StepStatus::Running);
    review.summary = "Reading the migration against the config keys".into();
    review.elapsed_ms = Some(41_000);
    review.tokens = Some(9_300);
    review.progress = Some(0.4);
    review.agent = AgentRef {
        agent_key: Some("reviewer".into()),
        name: Some("Reviewer".into()),
        color: None,
    };
    review.model = ModelRef {
        name: "Forge 2".into(),
        logo: None,
    };
    review.tools = vec![tool("pull request")];

    let mut scan = Step::new("scan", "Scan", StepStatus::Queued);
    scan.tools = vec![tool("dependency scanner"), tool("error tracker")];

    vec![draft, implement, verify, review, scan]
}

fn demo_loops() -> Vec<Loop> {
    vec![
        Loop {
            loop_key: None,
            from_step: "verify".into(),
            to_step: "implement".into(),
            count: 2,
            label: Some("checks failed".into()),
            reasons: vec![
                "Migration order broke a test".into(),
                "Timeout in the staging probe".into(),
            ],
        },
        Loop {
            loop_key: None,
            from_step: "review".into(),
            to_step: "implement".into(),
            count: 1,
            label: Some("changes requested".into()),
            reasons: vec!["Config key naming".into()],
        },
        Loop {
            loop_key: None,
            from_step: "scan".into(),
            to_step: "implement".into(),
            count: 0,
            label: Some("vulnerability".into()),
            reasons: Vec::new(),
        },
    ]
}

fn demo_artifacts() -> Vec<Artifact> {
    vec![
        Artifact {
            artifact_key: "shot-phone".into(),
            title: "Checkout screenshot, phone width".into(),
            kind: ArtifactKind::Screenshot,
            step_key: Some("verify".into()),
            status: Some("pending".into()),
            source: None,
            lines: Vec::new(),
            meta: Some("Captured on the staging preview".into()),
            source_logo: None,
        },
        Artifact {
            artifact_key: "shot-desktop".into(),
            title: "Checkout screenshot, desktop width".into(),
            kind: ArtifactKind::Screenshot,
            step_key: Some("verify".into()),
            status: Some("pending".into()),
            source: None,
            lines: Vec::new(),
            meta: Some("Captured on the staging preview".into()),
            source_logo: None,
        },
        Artifact {
            artifact_key: "build-log".into(),
            title: "Build log".into(),
            kind: ArtifactKind::Log,
            step_key: Some("implement".into()),
            status: None,
            source: None,
            lines: vec![
                "$ build --release".into(),
                "compiling 412 modules".into(),
                "warning: unused import in ledger.rs".into(),
                "finished in 2m 40s".into(),
            ],
            meta: Some("Release profile".into()),
            source_logo: None,
        },
        Artifact {
            artifact_key: "dep-scan".into(),
            title: "Dependency scan".into(),
            kind: ArtifactKind::Log,
            step_key: Some("scan".into()),
            status: Some("pending".into()),
            source: None,
            lines: Vec::new(),
            meta: None,
            source_logo: None,
        },
    ]
}

fn describe(selection: Option<Selection>) -> String {
    match selection {
        Some(Selection::Step(step)) => format!("Opened step {}", step.label),
        Some(Selection::Loop(routine)) => format!(
            "Opened route {}",
            routine.label.unwrap_or_else(|| "route".into())
        ),
        Some(Selection::Artifact(artifact)) => format!("Opened artifact {}", artifact.title),
        None => "Closed".to_string(),
    }
}

#[component]
pub fn StepLoopRowDemo() -> Element {
    let mut last = use_signal(|| "Nothing opened".to_string());

    rsx! {
        StepLoopRow {
            steps: demo_steps(),
            loops: demo_loops(),
            artifacts: demo_artifacts(),
            subtitle: "Release candidate · release/2.4",
            on_select: move |selection: Option<Selection>| last.set(describe(selection)),
        }
        p { role: "status", "aria-live": "polite", "{last}" }
    }
}
