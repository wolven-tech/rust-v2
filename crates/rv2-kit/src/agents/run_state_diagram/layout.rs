//! Placement of the run state diagram: card sizes, the column gaps that fill the width,
//! and each move as an SVG curve with the point where its count control sits.

pub(super) const CARD_W: f64 = 168.0;
pub(super) const CARD_H: f64 = 124.0;
const GAP_MIN: f64 = 56.0;
const GAP_MAX: f64 = 112.0;
const ROW_GAP: f64 = 40.0;
const PAD_X: f64 = 28.0;
const PAD_Y: f64 = 56.0;
const LOOP_W: f64 = 34.0;
const LANE_STEP: f64 = 12.0;
const LANE_OFFSET: f64 = 14.0;
pub(super) const POP_W: f64 = 264.0;
pub(super) const POP_GAP: f64 = 14.0;
/// Stage room reserved on the open side while a card is expanded.
pub(super) const CARD_ROOM: f64 = 260.0;
/// Stage width assumed before the container has been measured (SSR, tests).
pub(super) const UNMEASURED_W: f64 = 880.0;

pub(super) type Point = (f64, f64);

/// The target of an expanded card: a state by index, or a move by index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Open {
    State(usize),
    Move(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Route {
    pub(super) d: String,
    pub(super) arrow: String,
    pub(super) mid: Point,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Layout {
    pub(super) scale: f64,
    pub(super) stage_w: f64,
    pub(super) stage_h: f64,
    /// Top-left corner of each state's card, in state order.
    pub(super) cells: Vec<Point>,
    /// One route per move, in move order.
    pub(super) routes: Vec<Route>,
}

/// Lays out `grid` (one cell per state) and the moves `edges` (state index pairs) in a
/// stage `width` px wide. `top_extra` and `bottom_extra` reserve room for an expanded card.
pub(super) fn lay_out(
    edges: &[(usize, usize)],
    grid: &[(u32, u32)],
    width: f64,
    top_extra: f64,
    bottom_extra: f64,
) -> Layout {
    let cols = grid.iter().map(|c| c.0 + 1).max().unwrap_or(1) as f64;
    let rows = grid.iter().map(|c| c.1 + 1).max().unwrap_or(1) as f64;
    let width = width.max(1.0);
    let fixed = 2.0 * PAD_X + LOOP_W + cols * CARD_W;
    let gap = if cols > 1.0 {
        ((width - fixed) / (cols - 1.0)).clamp(GAP_MIN, GAP_MAX)
    } else {
        GAP_MIN
    };
    let stage_w = fixed + (cols - 1.0) * gap;
    let scale = (width / stage_w).min(1.0);
    let top = top_extra + PAD_Y;
    let grid_bottom = top + (rows - 1.0) * (CARD_H + ROW_GAP) + CARD_H;
    let stage_h = grid_bottom + PAD_Y + bottom_extra;
    let cells: Vec<Point> = grid
        .iter()
        .map(|&(c, r)| {
            (
                PAD_X + c as f64 * (CARD_W + gap),
                top + r as f64 * (CARD_H + ROW_GAP),
            )
        })
        .collect();

    let mut over_lanes = 0.0_f64;
    let mut under_lanes = 0.0_f64;
    let mut routes = Vec::with_capacity(edges.len());
    for &(a, b) in edges {
        let (ca, ra) = grid[a];
        let (cb, rb) = grid[b];
        let (xa, ya) = cells[a];
        let (xb, yb) = cells[b];
        let points = if a == b {
            let x = xa + CARD_W;
            let (y0, y1) = (ya + CARD_H * 0.3, ya + CARD_H * 0.7);
            let k = LOOP_W * 1.6;
            [
                (x, y0),
                (x + k, y0 - LANE_OFFSET),
                (x + k, y1 + LANE_OFFSET),
                (x, y1),
            ]
        } else if ca == cb {
            let bulge = gap * if rb > ra { 0.4 } else { 0.8 };
            let (x, y0, y1) = (xa + CARD_W, ya + CARD_H / 2.0, yb + CARD_H / 2.0);
            [(x, y0), (x + bulge, y0), (x + bulge, y1), (x, y1)]
        } else if cb > ca {
            let (x0, y0) = (xa + CARD_W, ya + CARD_H / 2.0);
            let (x1, y1) = (xb, yb + CARD_H / 2.0);
            let dx = (x1 - x0) / 2.0;
            [(x0, y0), (x0 + dx, y0), (x1 - dx, y1), (x1, y1)]
        } else {
            let blocked = grid
                .iter()
                .any(|&(c, r)| (c == ca && r < ra) || (c == cb && r < rb));
            let (x0, x1) = (xa + CARD_W / 2.0, xb + CARD_W / 2.0);
            if blocked {
                let band = grid_bottom + LANE_OFFSET + under_lanes * LANE_STEP;
                under_lanes += 1.0;
                [(x0, ya + CARD_H), (x0, band), (x1, band), (x1, yb + CARD_H)]
            } else {
                let band = top - LANE_OFFSET - over_lanes * LANE_STEP;
                over_lanes += 1.0;
                [(x0, ya), (x0, band), (x1, band), (x1, yb)]
            }
        };
        routes.push(Route {
            d: bezier(points),
            arrow: arrow(points[2], points[3]),
            mid: bezier_mid(points),
        });
    }

    Layout {
        scale,
        stage_w,
        stage_h,
        cells,
        routes,
    }
}

/// The point an expanded card's position is measured from: a state's centre or a move's
/// count control.
pub(super) fn anchor(target: Open, lay: &Layout) -> Point {
    match target {
        Open::State(i) => (lay.cells[i].0 + CARD_W / 2.0, lay.cells[i].1 + CARD_H / 2.0),
        Open::Move(i) => lay.routes[i].mid,
    }
}

/// The cubic curve through four points, as an SVG path.
fn bezier(p: [Point; 4]) -> String {
    format!(
        "M {:.1} {:.1} C {:.1} {:.1} {:.1} {:.1} {:.1} {:.1}",
        p[0].0, p[0].1, p[1].0, p[1].1, p[2].0, p[2].1, p[3].0, p[3].1
    )
}

/// The point the curve passes at its midpoint.
fn bezier_mid(p: [Point; 4]) -> Point {
    (
        (p[0].0 + 3.0 * p[1].0 + 3.0 * p[2].0 + p[3].0) / 8.0,
        (p[0].1 + 3.0 * p[1].1 + 3.0 * p[2].1 + p[3].1) / 8.0,
    )
}

/// A small open arrowhead at `to`, pointing along the direction from `from`.
fn arrow(from: Point, to: Point) -> String {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let len = (dx * dx + dy * dy).sqrt().max(1e-6);
    let (ux, uy) = (dx / len, dy / len);
    let base = (to.0 - ux * 8.0, to.1 - uy * 8.0);
    let (px, py) = (-uy * 4.0, ux * 4.0);
    format!(
        "M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1}",
        base.0 + px,
        base.1 + py,
        to.0,
        to.1,
        base.0 - px,
        base.1 - py
    )
}
