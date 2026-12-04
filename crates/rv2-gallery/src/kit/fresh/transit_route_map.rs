use dioxus::prelude::*;

use rv2_kit::agents::transit_route_map::{
    LabelSide, Route, RouteStatus, Selection, Station, StationStatus, ToolMark, TransitRouteMap,
};

fn stations(review_waiting: bool) -> Vec<Station> {
    let at = |id: &str, label: &str, col: i32, row: i32| Station::new(id, label, col, row);
    let mut question = at("question", "Question", 0, 0);
    question.detail =
        Some("The request as the person wrote it, before anyone reads it closely.".into());
    question.duration = Some("2 s".into());
    let mut track = at("track", "Track", 3, 3);
    track.detail = Some("Keeps the milestone list in step with the plan.".into());
    track.tools = vec![ToolMark::from("tracker"), ToolMark::from("calendar")];
    track.duration = Some("14 s".into());
    let mut branch = at("branch", "Branch", 3, 2);
    branch.tools = vec![ToolMark::from("repo"), ToolMark::from("diff")];
    branch.duration = Some("41 s".into());
    let mut draft = at("draft", "Draft notes", 2, 3);
    draft.tools = vec![ToolMark::from("editor")];
    let mut review = at("review", "Review", 5, 3);
    review.label_side = LabelSide::Above;
    review.detail = Some("Every route reads the same draft here before anything ships.".into());
    review.status = review_waiting.then_some(StationStatus::Waiting);
    let tests = at("tests", "Tests", 4, 2);
    vec![
        question,
        at("search", "Search", 1, 1),
        at("brief", "Brief", 2, 1),
        at("read-docs", "Read docs", 3, 1),
        at("write-fix", "Write fix", 4, 1),
        at("split", "Split work", 2, 2),
        branch,
        tests,
        track,
        draft,
        review,
        at("proofread", "Proofread", 3, 4),
        at("screenshots", "Screenshots", 4, 4),
        at("sign-off", "Sign-off", 6, 4),
        at("staging", "Staging", 7, 4),
        at("production", "Production", 8, 4),
        at("e2e", "E2E tests", 5, 5),
        at("load", "Load test", 6, 5),
        at("help", "Help article", 3, 5),
        at("translate", "Translate", 4, 5),
        at("publish", "Publish docs", 5, 6),
    ]
}

fn running(mut route: Route, at: &str, model: &str, logo: &str) -> Route {
    route.at = Some(at.to_string());
    route.status = Some(RouteStatus::Running);
    route.model = Some(model.to_string());
    route.logo = Some(logo.to_string());
    route
}

fn routes() -> Vec<Route> {
    let logo = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Crect width='16' height='16' rx='4' fill='%2394a3b8'/%3E%3C/svg%3E";
    vec![
        running(
            Route::new(
                "planner",
                "Planner",
                &[
                    "question",
                    "split",
                    "track",
                    "review",
                    "sign-off",
                    "staging",
                    "production",
                ],
            ),
            "track",
            "Atlas 3",
            logo,
        ),
        running(
            Route::new(
                "coder",
                "Coder",
                &["split", "branch", "tests", "write-fix", "review"],
            ),
            "branch",
            "Forge 2",
            logo,
        ),
        running(
            Route::new(
                "writer",
                "Writer",
                &["split", "draft", "proofread", "screenshots", "review"],
            ),
            "draft",
            "Quill 5",
            logo,
        ),
        running(
            Route::new(
                "researcher",
                "Researcher",
                &["search", "brief", "read-docs", "write-fix"],
            ),
            "read-docs",
            "Lens 7",
            logo,
        ),
        running(
            Route::new("qa", "QA", &["review", "e2e", "load", "sign-off"]),
            "review",
            "Probe 1",
            logo,
        ),
        running(
            Route::new(
                "support",
                "Support",
                &["proofread", "help", "translate", "publish"],
            ),
            "proofread",
            "Relay 4",
            logo,
        ),
    ]
}

/// The gallery demo: the "Ship v2" run at rest. A button asks for a decision at
/// Review, which makes that stop waiting so its card offers Approve and Reject.
#[component]
pub fn TransitRouteMapDemo() -> Element {
    let mut review_waiting = use_signal(|| false);
    let mut log = use_signal(String::new);

    let on_select = move |selection: Option<Selection>| {
        let text = match selection {
            Some(Selection::Station(station)) => format!("Opened stop {}.", station.label),
            Some(Selection::Route(route)) => format!("Opened route {}.", route.name),
            None => "Card closed.".to_string(),
        };
        log.set(text);
    };
    let on_approve = move |station: Station| log.set(format!("Approved at {}.", station.label));
    let on_reject = move |station: Station| log.set(format!("Rejected at {}.", station.label));

    let waiting = review_waiting();
    rsx! {
        div {
            button {
                r#type: "button",
                class: "kit-tmap__pill",
                onclick: move |_| review_waiting.set(!waiting),
                if waiting { "Clear the decision at Review" } else { "Ask for a decision at Review" }
            }
            TransitRouteMap {
                stations: stations(waiting),
                routes: routes(),
                heading: "Ship v2",
                on_select,
                on_approve,
                on_reject,
            }
            p { class: "kit-tmap__note", role: "status", {log()} }
        }
    }
}
