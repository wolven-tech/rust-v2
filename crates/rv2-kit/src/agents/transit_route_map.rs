//! Transit route map: one multi-agent run drawn as a network. Each agent is a
//! route in its own colour, each step a stop, and routes meet at interchanges
//! where work passes from one agent to another. A marker on a running route
//! shows where that agent is now. A card opens for any stop or route.
//!
//! Design choice: the lines are one SVG layer on a fixed viewBox. Stops, names,
//! markers and cards are HTML placed in percent of that box, and every size is
//! a multiple of `--kit-trm-u`, so a narrow container scales the whole map,
//! text included. The page never scrolls sideways.
//! Design choice: each segment is drawn twice, a faded base line and a fill line
//! whose dash offset animates. The stretch behind a marker fills in as the
//! marker moves on; the stretch ahead stays faded.
//! Design choice: routes that share a pair of stops are offset by lane, never
//! drawn one over the other.
//! Design choice: a stop name takes the first of the eight positions around its
//! stop that is clear of route lines, other names and other stops. The requested
//! side is tried first, then a fixed order.
//! Design choice: a card opens below its anchor and flips above it when the
//! viewport has no room below. The check runs once, on open.
//! Design choice: a stop's state comes from the routes (current, next, passed,
//! not reached). A `waiting` or `failed` status overrides it.
//! Not implemented: elbow routing. A pair of stops that is not horizontal,
//! vertical or 45 degrees apart is joined by a straight line.
//! Not implemented: a logo as a node. `logo` is an image URL, as the status
//! card's marks are.
//! Not implemented: a label size floor at phone width. Names scale with the map,
//! so on a narrow screen they are small and the card carries the full text.
//! Not implemented: re-placing an open card on scroll or resize.
//! Browser checks: markers glide and the stretch behind them fills in as a route
//! advances; Tab runs the legend, then the stops, then the open card; Enter opens
//! a stop or route and focus lands on Approve or Close; Escape closes the card
//! and returns focus to its opener; a narrow window scales the map with no
//! horizontal scroll; reduced motion makes markers jump and lines appear at once.

use std::collections::BTreeMap;

mod render;

pub use render::TransitRouteMap;

/// Distance between two columns, in px at full size. A wider container leaves margin.
const COL_STEP: f64 = 96.0;
const ROW_STEP: f64 = 72.0;
const PAD_X: f64 = 48.0;
const PAD_Y: f64 = 40.0;
/// Spacing between routes that share a pair of stops.
const LANE_GAP: f64 = 7.0;
/// Approximate advance of one character of a 12 px name, in px.
const CHAR_W: f64 = 6.6;
const LABEL_H: f64 = 16.0;
const LABEL_GAP: f64 = 10.0;
/// Radius of a stop dot, used to keep names clear of it.
const DOT_R: f64 = 9.0;
/// Colours for routes after the first, by position, when a route sets none.
const PALETTE: [&str; 6] = [
    "var(--kit-id-2)",
    "var(--kit-id-3)",
    "var(--kit-id-4)",
    "var(--kit-id-5)",
    "var(--kit-id-6)",
    "var(--kit-id-1)",
];

/// Where a stop's name sits relative to the stop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LabelSide {
    #[default]
    Below,
    Above,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StationStatus {
    Waiting,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteStatus {
    /// Marker visible on its `at` stop.
    Running,
    /// Arrived: no marker, the whole route at full strength.
    Done,
    /// Not started: no marker, the whole route faded.
    Idle,
}

impl RouteStatus {
    fn key(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Done => "done",
            Self::Idle => "idle",
        }
    }
}

/// A tool used at a stop: its name, and an optional image URL shown before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolMark {
    pub name: String,
    pub mark: Option<String>,
}

impl From<&str> for ToolMark {
    fn from(name: &str) -> Self {
        Self {
            name: name.to_string(),
            mark: None,
        }
    }
}

/// One stop. `col` is its step in time, left to right, and `row` its lane. A
/// negative `col` or `row` has no grid place, so the stop is left off the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Station {
    pub id: String,
    pub label: String,
    pub col: i32,
    pub row: i32,
    pub label_side: LabelSide,
    pub status: Option<StationStatus>,
    pub detail: Option<String>,
    pub tools: Vec<ToolMark>,
    pub duration: Option<String>,
}

impl Station {
    pub fn new(id: &str, label: &str, col: i32, row: i32) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            col,
            row,
            label_side: LabelSide::Below,
            status: None,
            detail: None,
            tools: Vec::new(),
            duration: None,
        }
    }
}

/// One agent's run: its stops in order and, when running, where its marker sits.
/// With `status` unset, a route is `Running` when `at` names one of its stops and
/// `Idle` otherwise.
#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    pub id: String,
    pub name: String,
    pub stations: Vec<String>,
    pub at: Option<String>,
    pub status: Option<RouteStatus>,
    pub color: Option<String>,
    pub model: Option<String>,
    pub logo: Option<String>,
}

impl Route {
    pub fn new(id: &str, name: &str, stations: &[&str]) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            stations: stations.iter().map(|s| s.to_string()).collect(),
            at: None,
            status: None,
            color: None,
            model: None,
            logo: None,
        }
    }
}

/// What a card describes. Passed to `on_select` when a card opens.
#[derive(Clone, Debug, PartialEq)]
pub enum Selection {
    Station(Station),
    Route(Route),
}

/// A stop's state as a person reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopState {
    Passed,
    Current,
    Next,
    NotReached,
    Waiting,
    Failed,
}

impl StopState {
    pub fn word(self) -> &'static str {
        match self {
            Self::Passed => "Passed",
            Self::Current => "Current",
            Self::Next => "Next",
            Self::NotReached => "Not reached",
            Self::Waiting => "Waiting",
            Self::Failed => "Failed",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Passed => "passed",
            Self::Current => "current",
            Self::Next => "next",
            Self::NotReached => "not-reached",
            Self::Waiting => "waiting",
            Self::Failed => "failed",
        }
    }
}

/// The eight positions around a stop where its name can sit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelPos {
    N,
    Ne,
    E,
    Se,
    S,
    Sw,
    W,
    Nw,
}

impl LabelPos {
    fn key(self) -> &'static str {
        match self {
            Self::N => "n",
            Self::Ne => "ne",
            Self::E => "e",
            Self::Se => "se",
            Self::S => "s",
            Self::Sw => "sw",
            Self::W => "w",
            Self::Nw => "nw",
        }
    }
}

/// A route after resolution: stop ids turned into indices, unknown ids dropped.
#[derive(Clone, Debug, PartialEq)]
pub struct RouteModel {
    pub id: String,
    pub name: String,
    pub model: Option<String>,
    pub logo: Option<String>,
    pub status: RouteStatus,
    pub color: String,
    /// Indices into `Model::stations`, in route order.
    pub stops: Vec<usize>,
    /// Index into `stops` of the marker. Only a running route has one.
    pub marker: Option<usize>,
    pub source: Route,
}

impl RouteModel {
    /// Whether the route has arrived at stop `j` of its list, marker stop included.
    pub fn reached(&self, j: usize) -> bool {
        match self.status {
            RouteStatus::Done => true,
            RouteStatus::Running => self.marker.is_some_and(|m| j <= m),
            RouteStatus::Idle => false,
        }
    }

    /// Whether the route has gone past stop `j` of its list.
    pub fn passed(&self, j: usize) -> bool {
        match self.status {
            RouteStatus::Done => true,
            RouteStatus::Running => self.marker.is_some_and(|m| j < m),
            RouteStatus::Idle => false,
        }
    }
}

/// The map after resolution: valid stops with their positions, and the routes that draw.
#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub stations: Vec<Station>,
    /// Position of each stop in the viewBox.
    pub xy: Vec<(f64, f64)>,
    pub routes: Vec<RouteModel>,
    pub width: f64,
    pub height: f64,
}

/// One drawn segment of a route, in viewBox units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seg {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    pub len: f64,
    /// Whether the route has travelled along this segment.
    pub filled: bool,
}

/// The colour of a route: its own, else the accent for the first route and a
/// palette colour for the rest, in order.
pub fn route_color(index: usize, explicit: Option<&str>) -> String {
    match explicit.map(str::trim).filter(|c| !c.is_empty()) {
        Some(color) => color.to_string(),
        None if index == 0 => "var(--kit-accent)".to_string(),
        None => PALETTE[(index - 1) % PALETTE.len()].to_string(),
    }
}

fn grid_point(col: i32, row: i32) -> (f64, f64) {
    (
        PAD_X + f64::from(col) * COL_STEP,
        PAD_Y + f64::from(row) * ROW_STEP,
    )
}

/// Drops stops with no grid place and repeated ids (the first one stays), and
/// routes with no valid stop. Route stops that are unknown are skipped.
pub fn resolve(stations: &[Station], routes: &[Route]) -> Model {
    let mut kept: Vec<Station> = Vec::new();
    let mut index: BTreeMap<String, usize> = BTreeMap::new();
    for station in stations {
        if station.col < 0 || station.row < 0 || index.contains_key(&station.id) {
            continue;
        }
        index.insert(station.id.clone(), kept.len());
        kept.push(station.clone());
    }
    let xy: Vec<(f64, f64)> = kept.iter().map(|s| grid_point(s.col, s.row)).collect();
    let max_col = kept.iter().map(|s| s.col).max().unwrap_or(0);
    let max_row = kept.iter().map(|s| s.row).max().unwrap_or(0);
    let (width, height) = if kept.is_empty() {
        (0.0, 0.0)
    } else {
        (
            2.0 * PAD_X + f64::from(max_col) * COL_STEP,
            2.0 * PAD_Y + f64::from(max_row) * ROW_STEP,
        )
    };
    let routes = routes
        .iter()
        .enumerate()
        .filter_map(|(i, route)| route_model(i, route, &kept, &index))
        .collect();
    Model {
        stations: kept,
        xy,
        routes,
        width,
        height,
    }
}

fn route_model(
    index: usize,
    route: &Route,
    kept: &[Station],
    ids: &BTreeMap<String, usize>,
) -> Option<RouteModel> {
    let stops: Vec<usize> = route
        .stations
        .iter()
        .filter_map(|id| ids.get(id).copied())
        .collect();
    if stops.is_empty() {
        return None;
    }
    let at = route
        .at
        .as_ref()
        .and_then(|at| stops.iter().position(|&s| kept[s].id == *at));
    let status = route.status.unwrap_or(if at.is_some() {
        RouteStatus::Running
    } else {
        RouteStatus::Idle
    });
    let marker = if status == RouteStatus::Running {
        at
    } else {
        None
    };
    Some(RouteModel {
        id: route.id.clone(),
        name: route.name.clone(),
        model: route.model.clone(),
        logo: route.logo.clone(),
        status,
        color: route_color(index, route.color.as_deref()),
        stops,
        marker,
        source: route.clone(),
    })
}

/// Every (route, position in its stops) at which stop `si` is visited.
pub fn visits(model: &Model, si: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (r, route) in model.routes.iter().enumerate() {
        for (j, &s) in route.stops.iter().enumerate() {
            if s == si {
                out.push((r, j));
            }
        }
    }
    out
}

/// Each route that visits stop `si`, once, in route order.
pub fn routes_through(model: &Model, si: usize) -> Vec<usize> {
    let mut routes: Vec<usize> = visits(model, si).into_iter().map(|(r, _)| r).collect();
    routes.dedup();
    routes
}

fn state_of(model: &Model, si: usize) -> StopState {
    match model.stations[si].status {
        Some(StationStatus::Failed) => return StopState::Failed,
        Some(StationStatus::Waiting) => return StopState::Waiting,
        None => {}
    }
    let at = visits(model, si);
    if at.iter().any(|&(r, j)| model.routes[r].marker == Some(j)) {
        return StopState::Current;
    }
    let heading_here = at.iter().any(|&(r, j)| {
        let route = &model.routes[r];
        route.status == RouteStatus::Running && route.marker.is_some_and(|m| j == m + 1)
    });
    if heading_here {
        return StopState::Next;
    }
    if !at.is_empty() && at.iter().all(|&(r, j)| model.routes[r].passed(j)) {
        return StopState::Passed;
    }
    StopState::NotReached
}

/// The state of every stop, in stop order.
pub fn station_states(model: &Model) -> Vec<StopState> {
    (0..model.stations.len())
        .map(|si| state_of(model, si))
        .collect()
}

/// The text of a route's position: where its marker is and how many stops it has
/// passed, counted as the marker's index. Shared by the route card and the legend.
pub fn position_text(model: &Model, route: &RouteModel) -> String {
    let total = route.stops.len();
    match (route.status, route.marker) {
        (RouteStatus::Running, Some(m)) => format!(
            "at {}, {m} of {total} stations",
            model.stations[route.stops[m]].label
        ),
        (RouteStatus::Done, _) => format!("Finished, {total} of {total} stations"),
        _ => format!("Not started, 0 of {total} stations"),
    }
}

/// Accessible name of a route's legend pill and route button.
pub fn route_aria(model: &Model, route: &RouteModel) -> String {
    let mut parts = vec![format!("{} route", route.name)];
    if let Some(name) = route.model.as_deref().filter(|m| !m.is_empty()) {
        parts.push(name.to_string());
    }
    parts.push(position_text(model, route));
    parts.join(", ")
}

/// `A`, `A and B`, `A, B and C`.
pub fn join_names(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

fn route_names(model: &Model, si: usize) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for r in routes_through(model, si) {
        let name = model.routes[r].name.clone();
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// Accessible name of a stop: its label, interchange status, routes and state word.
/// Example: "Review, interchange, Planner and Coder routes, Not reached".
pub fn station_aria(model: &Model, si: usize, state: StopState) -> String {
    let names = route_names(model, si);
    let mut parts = vec![model.stations[si].label.clone()];
    if names.len() > 1 {
        parts.push("interchange".to_string());
    }
    if !names.is_empty() {
        let noun = if names.len() == 1 { "route" } else { "routes" };
        parts.push(format!("{} {noun}", join_names(&names)));
    }
    parts.push(state.word().to_string());
    parts.join(", ")
}

/// The unordered key of the stop pair a segment joins.
fn pair_key(a: usize, b: usize) -> (usize, usize) {
    (a.min(b), a.max(b))
}

/// Each route's drawn segments. Routes sharing a pair of stops are spread across
/// lanes around the pair's centre line, in route order.
pub fn route_segments(model: &Model) -> Vec<Vec<Seg>> {
    let mut users: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (r, route) in model.routes.iter().enumerate() {
        for pair in route.stops.windows(2) {
            let list = users.entry(pair_key(pair[0], pair[1])).or_default();
            if list.last() != Some(&r) {
                list.push(r);
            }
        }
    }
    model
        .routes
        .iter()
        .enumerate()
        .map(|(r, route)| {
            route
                .stops
                .windows(2)
                .enumerate()
                .map(|(i, pair)| {
                    let key = pair_key(pair[0], pair[1]);
                    let list = &users[&key];
                    let rank = list.iter().position(|&x| x == r).unwrap_or(0);
                    let lane = rank as f64 - (list.len() as f64 - 1.0) / 2.0;
                    let (ka, kb) = (model.xy[key.0], model.xy[key.1]);
                    let (dx, dy) = (kb.0 - ka.0, kb.1 - ka.1);
                    let len = dx.hypot(dy);
                    let (ox, oy) = if len > 0.0 {
                        (-dy / len * lane * LANE_GAP, dx / len * lane * LANE_GAP)
                    } else {
                        (0.0, 0.0)
                    };
                    let (a, b) = (model.xy[pair[0]], model.xy[pair[1]]);
                    Seg {
                        x1: a.0 + ox,
                        y1: a.1 + oy,
                        x2: b.0 + ox,
                        y2: b.1 + oy,
                        len: (b.0 - a.0).hypot(b.1 - a.1),
                        filled: route.reached(i + 1),
                    }
                })
                .collect::<Vec<Seg>>()
        })
        .collect()
}

type Rect = (f64, f64, f64, f64);

fn requested_pos(side: LabelSide) -> LabelPos {
    match side {
        LabelSide::Below => LabelPos::S,
        LabelSide::Above => LabelPos::N,
        LabelSide::Left => LabelPos::W,
        LabelSide::Right => LabelPos::E,
    }
}

/// The eight positions in the order tried: the requested one, then the rest.
pub fn label_order(side: LabelSide) -> Vec<LabelPos> {
    let first = requested_pos(side);
    let rest = [
        LabelPos::S,
        LabelPos::N,
        LabelPos::E,
        LabelPos::W,
        LabelPos::Se,
        LabelPos::Ne,
        LabelPos::Sw,
        LabelPos::Nw,
    ];
    let mut order = vec![first];
    order.extend(rest.into_iter().filter(|p| *p != first));
    order
}

/// The box `(x0, y0, x1, y1)` of a name `width` wide placed at `pos` of the stop at `(x, y)`.
pub fn label_box(x: f64, y: f64, width: f64, pos: LabelPos) -> Rect {
    let g = LABEL_GAP;
    let d = LABEL_GAP * 0.7;
    let h = LABEL_H;
    let w = width;
    match pos {
        LabelPos::E => (x + g, y - h / 2.0, x + g + w, y + h / 2.0),
        LabelPos::W => (x - g - w, y - h / 2.0, x - g, y + h / 2.0),
        LabelPos::S => (x - w / 2.0, y + g, x + w / 2.0, y + g + h),
        LabelPos::N => (x - w / 2.0, y - g - h, x + w / 2.0, y - g),
        LabelPos::Se => (x + d, y + d, x + d + w, y + d + h),
        LabelPos::Ne => (x + d, y - d - h, x + d + w, y - d),
        LabelPos::Sw => (x - d - w, y + d, x - d, y + d + h),
        LabelPos::Nw => (x - d - w, y - d - h, x - d, y - d),
    }
}

fn label_width(text: &str) -> f64 {
    text.chars().count() as f64 * CHAR_W + 8.0
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
}

fn segment_hits(a: (f64, f64), b: (f64, f64), r: Rect) -> bool {
    (0..=24).any(|k| {
        let t = f64::from(k) / 24.0;
        let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        x >= r.0 && x <= r.2 && y >= r.1 && y <= r.3
    })
}

fn dot_hits(c: (f64, f64), r: Rect) -> bool {
    let (x, y) = (c.0.clamp(r.0, r.2), c.1.clamp(r.1, r.3));
    let (dx, dy) = (x - c.0, y - c.1);
    dx * dx + dy * dy <= DOT_R * DOT_R
}

/// The name position of each stop: the first of `label_order` whose box clears
/// the route lines, the stop dots and the names already placed. The requested
/// side is used when nothing is clear.
pub fn place_labels(model: &Model) -> Vec<LabelPos> {
    let lines: Vec<((f64, f64), (f64, f64))> = model
        .routes
        .iter()
        .flat_map(|route| {
            route
                .stops
                .windows(2)
                .map(|p| (model.xy[p[0]], model.xy[p[1]]))
        })
        .collect();
    let mut placed: Vec<Rect> = Vec::new();
    let mut out = Vec::with_capacity(model.stations.len());
    for (si, station) in model.stations.iter().enumerate() {
        let (x, y) = model.xy[si];
        let w = label_width(&station.label);
        let clear = |rect: Rect| {
            !placed.iter().any(|p| overlaps(rect, *p))
                && model.xy.iter().all(|&c| !dot_hits(c, rect))
                && lines.iter().all(|&(a, b)| !segment_hits(a, b, rect))
        };
        let pos = label_order(station.label_side)
            .into_iter()
            .find(|&pos| clear(label_box(x, y, w, pos)))
            .unwrap_or(requested_pos(station.label_side));
        placed.push(label_box(x, y, w, pos));
        out.push(pos);
    }
    out
}

/// Percent of `total`, 0 when there is no extent.
fn pct(v: f64, total: f64) -> f64 {
    if total > 0.0 { v / total * 100.0 } else { 0.0 }
}

fn card_style(x: f64, y: f64, model: &Model) -> String {
    let (l, t) = (pct(x, model.width), pct(y, model.height));
    format!("left: clamp(0px, calc({l}% - 130px), calc(100% - 260px)); top: calc({t}% + 16px)")
}

/// Whether a station's state can be dimmed because of the current focus.
fn station_dimmed(model: &Model, si: usize, focus: Option<&Focus>) -> bool {
    match focus {
        None => false,
        Some(f) => match &f.target {
            Target::Route(id) => !model
                .routes
                .iter()
                .any(|r| r.id == *id && r.stops.contains(&si)),
            Target::Station(id) => f.carded && model.stations[si].id != *id,
        },
    }
}

fn route_has(model: &Model, route: &RouteModel, station_id: &str) -> bool {
    route
        .stops
        .iter()
        .any(|&s| model.stations[s].id == station_id)
}

fn route_dimmed(model: &Model, route: &RouteModel, focus: Option<&Focus>) -> bool {
    match focus {
        None => false,
        Some(f) => match &f.target {
            Target::Route(id) => route.id != *id,
            Target::Station(id) => !route_has(model, route, id),
        },
    }
}

/// What the map is emphasising: a route or stop under the pointer or focus, or
/// the one whose card is open.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Target {
    Station(String),
    Route(String),
}

impl Target {
    fn key(&self) -> String {
        match self {
            Self::Station(id) => format!("s:{id}"),
            Self::Route(id) => format!("r:{id}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Focus {
    target: Target,
    /// True while the target's card is open, false while it is only hovered or focused.
    carded: bool,
}

fn anchor_station(model: &Model, target: &Target) -> Option<usize> {
    match target {
        Target::Station(id) => model.stations.iter().position(|s| s.id == *id),
        Target::Route(id) => model
            .routes
            .iter()
            .find(|r| r.id == *id)
            .map(|r| r.stops[r.marker.unwrap_or(0)]),
    }
}
