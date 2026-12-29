use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::agents::transit_route_map::{
    LabelPos, LabelSide, Model, Route, RouteStatus, Station, StationStatus, StopState,
    TransitRouteMap, join_names, label_box, label_order, place_labels, position_text, resolve,
    route_color, route_segments, routes_through, station_aria, station_states, visits,
};

fn gallery_stations() -> Vec<Station> {
    let at = |id: &str, label: &str, col: i32, row: i32| Station::new(id, label, col, row);
    vec![
        at("question", "Question", 0, 0),
        at("search", "Search", 1, 1),
        at("brief", "Brief", 2, 1),
        at("read-docs", "Read docs", 3, 1),
        at("write-fix", "Write fix", 4, 1),
        at("split", "Split work", 2, 2),
        at("branch", "Branch", 3, 2),
        at("tests", "Tests", 4, 2),
        at("track", "Track", 3, 3),
        at("draft", "Draft notes", 2, 3),
        at("review", "Review", 5, 3),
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

fn running(mut route: Route, at: &str) -> Route {
    route.at = Some(at.to_string());
    route.status = Some(RouteStatus::Running);
    route.model = Some(
        match route.id.as_str() {
            "planner" => "Atlas 3",
            "coder" => "Forge 2",
            "writer" => "Quill 5",
            "researcher" => "Lens 7",
            "qa" => "Probe 1",
            _ => "Relay 4",
        }
        .to_string(),
    );
    route
}

fn gallery_routes() -> Vec<Route> {
    let planner = Route::new(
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
    );
    let coder = Route::new(
        "coder",
        "Coder",
        &["split", "branch", "tests", "write-fix", "review"],
    );
    let writer = Route::new(
        "writer",
        "Writer",
        &["split", "draft", "proofread", "screenshots", "review"],
    );
    let researcher = Route::new(
        "researcher",
        "Researcher",
        &["search", "brief", "read-docs", "write-fix"],
    );
    let qa = Route::new("qa", "QA", &["review", "e2e", "load", "sign-off"]);
    let support = Route::new(
        "support",
        "Support",
        &["proofread", "help", "translate", "publish"],
    );
    vec![
        running(planner, "track"),
        running(coder, "branch"),
        running(writer, "draft"),
        running(researcher, "read-docs"),
        running(qa, "review"),
        running(support, "proofread"),
    ]
}

fn gallery() -> Element {
    rsx! {
        TransitRouteMap {
            stations: gallery_stations(),
            routes: gallery_routes(),
            heading: "Ship v2",
        }
    }
}

fn empty() -> Element {
    rsx! {
        TransitRouteMap { stations: Vec::<Station>::new(), routes: Vec::<Route>::new(), heading: "Nothing yet" }
    }
}

fn waiting_review() -> Element {
    let mut stations = gallery_stations();
    for station in &mut stations {
        if station.id == "review" {
            station.status = Some(StationStatus::Waiting);
        }
    }
    rsx! {
        TransitRouteMap {
            stations,
            routes: gallery_routes(),
            heading: "Ship v2",
            on_approve: move |_: Station| {},
            on_reject: move |_: Station| {},
        }
    }
}

fn index_of(model: &Model, id: &str) -> usize {
    model
        .stations
        .iter()
        .position(|s| s.id == id)
        .expect("stop exists")
}

#[test]
fn the_gallery_names_the_run_and_lists_six_routes_in_order() {
    let html = render(gallery);
    assert!(html.contains("aria-label=\"Ship v2\""));
    let order: Vec<usize> = [
        "Planner route",
        "Coder route",
        "Writer route",
        "Researcher route",
        "QA route",
        "Support route",
    ]
    .iter()
    .map(|name| html.find(name).expect("legend pill rendered"))
    .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(html.matches("class=\"kit-trm__pill\"").count(), 6);
}

#[test]
fn every_route_marker_sits_at_the_stop_its_name_gives() {
    let html = render(gallery);
    assert_eq!(html.matches("class=\"kit-trm__marker\"").count(), 6);
    let model = resolve(&gallery_stations(), &gallery_routes());
    let support = model
        .routes
        .iter()
        .find(|r| r.id == "support")
        .expect("route");
    assert_eq!(
        position_text(&model, support),
        "at Proofread, 0 of 4 stations"
    );
    assert!(html.contains("aria-label=\"Support route, Relay 4, at Proofread, 0 of 4 stations\""));
}

#[test]
fn the_gallery_at_rest_has_no_card_and_no_waiting_or_failed_stop() {
    let html = render(gallery);
    assert!(!html.contains("kit-trm__card\""));
    assert!(!html.contains("data-status=\"waiting\""));
    assert!(!html.contains("data-status=\"failed\""));
}

#[test]
fn a_shared_stop_is_an_interchange_with_a_ring_per_route() {
    let html = render(gallery);
    assert!(html.contains("data-interchange=\"true\""));
    assert!(html.contains("Review, interchange, Planner, Coder, Writer and QA routes"));
    let model = resolve(&gallery_stations(), &gallery_routes());
    assert_eq!(visits(&model, index_of(&model, "review")).len(), 4);
    assert_eq!(visits(&model, index_of(&model, "question")).len(), 1);
}

#[test]
fn stops_before_the_marker_are_passed_and_the_marker_stop_is_current() {
    let route = running(Route::new("r", "Run", &["a", "b", "c", "d"]), "c");
    let stations = vec![
        Station::new("a", "A", 0, 0),
        Station::new("b", "B", 1, 0),
        Station::new("c", "C", 2, 0),
        Station::new("d", "D", 3, 0),
    ];
    let model = resolve(&stations, &[route]);
    let states = station_states(&model);
    assert_eq!(
        states,
        vec![
            StopState::Passed,
            StopState::Passed,
            StopState::Current,
            StopState::Next
        ]
    );
}

#[test]
fn an_idle_route_has_no_marker_and_a_done_route_is_fully_passed() {
    let mut idle = Route::new("i", "Idle", &["a", "x"]);
    idle.at = Some("x".to_string());
    idle.status = Some(RouteStatus::Idle);
    let mut done = Route::new("d", "Done", &["b", "c"]);
    done.at = Some("c".to_string());
    done.status = Some(RouteStatus::Done);
    let stations = vec![
        Station::new("a", "A", 0, 0),
        Station::new("x", "X", 0, 1),
        Station::new("b", "B", 1, 0),
        Station::new("c", "C", 2, 0),
    ];
    let model = resolve(&stations, &[idle, done]);
    assert!(model.routes.iter().all(|r| r.marker.is_none()));
    let states = station_states(&model);
    assert_eq!(states[index_of(&model, "a")], StopState::NotReached);
    assert_eq!(states[index_of(&model, "b")], StopState::Passed);
    assert_eq!(states[index_of(&model, "c")], StopState::Passed);
}

#[test]
fn a_stop_listed_twice_is_drawn_once() {
    let mut stations = gallery_stations();
    stations.push(Station::new("track", "Track again", 0, 6));
    let model = resolve(&stations, &gallery_routes());
    assert_eq!(model.stations.len(), 21);
    assert_eq!(model.stations[index_of(&model, "track")].label, "Track");
}

#[test]
fn stops_without_a_grid_place_are_left_off_and_unknown_route_stops_are_skipped() {
    let stations = vec![
        Station::new("a", "A", 0, 0),
        Station::new("bad", "Bad", -1, 0),
        Station::new("b", "B", 1, 0),
    ];
    let routes = vec![
        Route::new("ok", "Ok", &["a", "missing", "b"]),
        Route::new("none", "None", &["missing"]),
    ];
    let model = resolve(&stations, &routes);
    assert_eq!(model.stations.len(), 2);
    assert_eq!(model.routes.len(), 1);
    assert_eq!(model.routes[0].stops.len(), 2);
}

#[test]
fn a_marker_that_is_not_one_of_the_stops_is_not_shown() {
    let mut route = Route::new("r", "Run", &["a", "b"]);
    route.at = Some("zzz".to_string());
    let model = resolve(
        &[Station::new("a", "A", 0, 0), Station::new("b", "B", 1, 0)],
        &[route],
    );
    assert_eq!(model.routes[0].marker, None);
    assert_eq!(model.routes[0].status, RouteStatus::Idle);
}

#[test]
fn colours_fall_to_the_accent_then_the_palette_in_order() {
    assert_eq!(route_color(0, None), "var(--kit-accent)");
    assert_eq!(route_color(1, None), "var(--kit-id-2)");
    assert_eq!(route_color(2, None), "var(--kit-id-3)");
    assert_eq!(route_color(3, Some("#ff0000")), "#ff0000");
}

#[test]
fn two_routes_between_the_same_pair_are_drawn_on_separate_lanes() {
    let stations = vec![Station::new("a", "A", 0, 0), Station::new("b", "B", 3, 0)];
    let routes = vec![
        Route::new("x", "X", &["a", "b"]),
        Route::new("y", "Y", &["b", "a"]),
    ];
    let model = resolve(&stations, &routes);
    let segs = route_segments(&model);
    let first = segs[0][0];
    let second = segs[1][0];
    assert!(
        (first.y1 - second.y1).abs() > 1.0,
        "lanes must differ: {first:?} {second:?}"
    );
    assert!(
        (first.y1 - first.y2).abs() < 1e-9,
        "a horizontal pair stays horizontal"
    );
}

#[test]
fn a_segment_is_filled_once_the_route_has_travelled_it() {
    let route = running(Route::new("r", "Run", &["a", "b", "c"]), "b");
    let model = resolve(
        &[
            Station::new("a", "A", 0, 0),
            Station::new("b", "B", 1, 0),
            Station::new("c", "C", 2, 0),
        ],
        &[route],
    );
    let segs = route_segments(&model);
    assert!(segs[0][0].filled);
    assert!(!segs[0][1].filled);
}

#[test]
fn position_text_counts_stops_passed_and_names_the_marker_stop() {
    let model = resolve(&gallery_stations(), &gallery_routes());
    let planner = model
        .routes
        .iter()
        .find(|r| r.id == "planner")
        .expect("route");
    assert_eq!(position_text(&model, planner), "at Track, 2 of 7 stations");
    let coder = model
        .routes
        .iter()
        .find(|r| r.id == "coder")
        .expect("route");
    assert_eq!(position_text(&model, coder), "at Branch, 1 of 5 stations");
}

#[test]
fn a_stop_name_reads_its_label_interchange_and_state() {
    let model = resolve(&gallery_stations(), &gallery_routes());
    let review = index_of(&model, "review");
    let states = station_states(&model);
    let name = station_aria(&model, review, states[review]);
    assert!(name.starts_with("Review, interchange,"));
    assert!(name.ends_with("Current"));
}

#[test]
fn a_failed_stop_reads_failed_and_a_waiting_stop_reads_waiting() {
    let mut stations = gallery_stations();
    let question = index_of_station(&stations, "question");
    let staging = index_of_station(&stations, "staging");
    stations[question].status = Some(StationStatus::Failed);
    stations[staging].status = Some(StationStatus::Waiting);
    let model = resolve(&stations, &gallery_routes());
    let states = station_states(&model);
    assert_eq!(states[index_of(&model, "question")], StopState::Failed);
    assert_eq!(states[index_of(&model, "staging")], StopState::Waiting);
}

fn index_of_station(stations: &[Station], id: &str) -> usize {
    stations
        .iter()
        .position(|s| s.id == id)
        .expect("stop exists")
}

#[test]
fn a_label_avoids_the_route_that_leaves_its_stop() {
    let mut first = Station::new("a", "Alpha", 0, 0);
    first.label_side = LabelSide::Right;
    let model = resolve(
        &[first, Station::new("b", "B", 2, 0)],
        &[Route::new("r", "R", &["a", "b"])],
    );
    let positions = place_labels(&model);
    assert_ne!(
        positions[0],
        LabelPos::E,
        "east is the line's own direction"
    );
}

#[test]
fn label_order_tries_the_requested_side_first_then_the_rest() {
    let order = label_order(LabelSide::Left);
    assert_eq!(order[0], LabelPos::W);
    assert_eq!(order.len(), 8);
    let unique: std::collections::BTreeSet<String> =
        order.iter().map(|p| format!("{p:?}")).collect();
    assert_eq!(unique.len(), 8);
}

#[test]
fn a_label_box_sits_beside_its_stop_on_the_requested_side() {
    let (x0, _, x1, _) = label_box(100.0, 100.0, 40.0, LabelPos::E);
    assert!(x0 > 100.0 && x1 > x0);
    let (_, y0, _, y1) = label_box(100.0, 100.0, 40.0, LabelPos::N);
    assert!(y1 < 100.0 && y0 < y1);
}

#[test]
fn names_join_in_english_list_form() {
    assert_eq!(join_names(&["Planner".to_string()]), "Planner");
    assert_eq!(
        join_names(&["Planner".to_string(), "Coder".to_string()]),
        "Planner and Coder"
    );
    assert_eq!(
        join_names(&["Planner".to_string(), "Coder".to_string(), "QA".to_string()]),
        "Planner, Coder and QA"
    );
}

#[test]
fn an_empty_map_renders_the_heading_and_no_canvas() {
    let html = render(empty);
    assert!(html.contains("Nothing yet"));
    assert!(!html.contains("kit-trm__canvas"));
    assert_eq!(html.matches("class=\"kit-trm__pill\"").count(), 0);
}

#[test]
fn the_canvas_scales_to_its_container_through_one_unit_variable() {
    let html = render(gallery);
    assert!(html.contains("--kit-trm-u: min(1px, calc(100cqw /"));
    assert!(html.contains("class=\"kit-trm__frame\""));
}

#[test]
fn the_route_status_and_station_light_are_marked_for_styling() {
    let html = render(waiting_review);
    assert!(html.contains("data-status=\"waiting\""));
    assert!(html.contains("Review, interchange"));
    assert!(html.contains("Waiting"));
}

#[test]
fn the_legend_wraps_and_the_map_has_no_fixed_page_width() {
    let html = render(gallery);
    assert!(html.contains("class=\"kit-trm__legend\""));
    assert!(html.contains("aspect-ratio: 864 / 512; max-width: 864px"));
}

#[test]
fn a_route_that_revisits_a_stop_passes_through_it_once() {
    let stations = vec![Station::new("a", "A", 0, 0), Station::new("b", "B", 1, 0)];
    let model = resolve(&stations, &[Route::new("r", "Planner", &["a", "b", "a"])]);
    assert_eq!(routes_through(&model, 0), vec![0]);
}
