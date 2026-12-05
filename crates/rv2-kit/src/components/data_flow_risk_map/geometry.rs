//! Grid, connector and fit geometry of the map, in natural px of the canvas.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn center(self) -> Point {
        Point {
            x: self.x + self.w / 2.0,
            y: self.y + self.h / 2.0,
        }
    }
}

fn add(a: Point, b: Point) -> Point {
    Point {
        x: a.x + b.x,
        y: a.y + b.y,
    }
}

/// Where a node card sits on the grid, in natural px.
pub fn node_rect(node: &Node) -> Rect {
    Rect {
        x: PAD + node.col.max(0.0) * CELL_X,
        y: PAD + node.row.max(0.0) * CELL_Y,
        w: CARD_W,
        h: CARD_H,
    }
}

/// Natural size of the canvas: the grid, plus room under the lowest card for an open card.
pub fn canvas_size(nodes: &[Node]) -> (f64, f64) {
    let cols = nodes.iter().map(|n| n.col.max(0.0)).fold(0.0, f64::max);
    let rows = nodes.iter().map(|n| n.row.max(0.0)).fold(0.0, f64::max);
    (
        PAD * 2.0 + cols * CELL_X + CARD_W,
        PAD * 2.0 + rows * CELL_Y + CARD_H + CARD_ROOM,
    )
}

/// The quiet region drawn behind a boundary's nodes, or `None` when none of them is on the grid.
pub fn region_rect(boundary: &Boundary, nodes: &[Node]) -> Option<Rect> {
    let rects: Vec<Rect> = nodes
        .iter()
        .filter(|n| boundary.nodes.contains(&n.id))
        .map(node_rect)
        .collect();
    if rects.is_empty() {
        return None;
    }
    let left = rects.iter().map(|r| r.x).fold(f64::MAX, f64::min) - REGION_PAD;
    let top = rects.iter().map(|r| r.y).fold(f64::MAX, f64::min) - REGION_PAD;
    let right = rects.iter().map(|r| r.x + r.w).fold(f64::MIN, f64::max) + REGION_PAD;
    let bottom = rects.iter().map(|r| r.y + r.h).fold(f64::MIN, f64::max) + REGION_PAD;
    Some(Rect {
        x: left,
        y: top,
        w: right - left,
        h: bottom - top,
    })
}

/// Where a ray from the centre of `rect` towards `toward` leaves the card.
pub fn anchor(rect: Rect, toward: Point) -> Point {
    let c = rect.center();
    let (dx, dy) = (toward.x - c.x, toward.y - c.y);
    let sx = if dx.abs() > f64::EPSILON {
        rect.w / 2.0 / dx.abs()
    } else {
        f64::INFINITY
    };
    let sy = if dy.abs() > f64::EPSILON {
        rect.h / 2.0 / dy.abs()
    } else {
        f64::INFINITY
    };
    let t = sx.min(sy);
    if t.is_finite() {
        Point {
            x: c.x + dx * t,
            y: c.y + dy * t,
        }
    } else {
        c
    }
}

/// Perpendicular offset of each flow. Parallel flows between the same two nodes spread into lanes around the line.
pub fn lane_offsets(flows: &[Flow]) -> Vec<f64> {
    let pair = |f: &Flow| {
        if f.from <= f.to {
            (f.from.clone(), f.to.clone())
        } else {
            (f.to.clone(), f.from.clone())
        }
    };
    flows
        .iter()
        .enumerate()
        .map(|(i, flow)| {
            let key = pair(flow);
            let group: Vec<usize> = flows
                .iter()
                .enumerate()
                .filter(|(_, other)| pair(other) == key)
                .map(|(j, _)| j)
                .collect();
            let slot = group.iter().position(|&j| j == i).unwrap_or(0);
            (slot as f64 - (group.len() as f64 - 1.0) / 2.0) * LANE_GAP
        })
        .collect()
}

/// Ends, midpoint and heading of one connector, in natural px of the canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowPath {
    pub p1: Point,
    pub p2: Point,
    pub mid: Point,
    pub angle: f64,
}

fn perpendicular(a: Point, b: Point, lane: f64) -> Point {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len = dx.hypot(dy);
    if len < f64::EPSILON {
        return Point { x: 0.0, y: 0.0 };
    }
    Point {
        x: -dy / len * lane,
        y: dx / len * lane,
    }
}

/// The connector of every flow, or `None` for a flow whose ends are not on the grid or that loops back to its sender.
pub fn flow_paths(nodes: &[Node], flows: &[Flow]) -> Vec<Option<FlowPath>> {
    let lanes = lane_offsets(flows);
    flows
        .iter()
        .zip(lanes)
        .map(|(flow, lane)| {
            if flow.from == flow.to {
                return None;
            }
            let from = nodes.iter().find(|n| n.id == flow.from)?;
            let to = nodes.iter().find(|n| n.id == flow.to)?;
            let (a, b) = (node_rect(from), node_rect(to));
            // The lane is measured from the canonical direction, so a reverse flow lands on the same line.
            let (ca, cb) = if flow.from <= flow.to {
                (a.center(), b.center())
            } else {
                (b.center(), a.center())
            };
            let perp = perpendicular(ca, cb, lane);
            let p1 = add(anchor(a, b.center()), perp);
            let p2 = add(anchor(b, a.center()), perp);
            Some(FlowPath {
                p1,
                p2,
                mid: Point {
                    x: (p1.x + p2.x) / 2.0,
                    y: (p1.y + p2.y) / 2.0,
                },
                angle: (p2.y - p1.y).atan2(p2.x - p1.x).to_degrees(),
            })
        })
        .collect()
}

/// SVG points of an arrowhead at `tip`, pointing away from `tail`.
pub fn arrow_points(tail: Point, tip: Point) -> String {
    let (dx, dy) = (tip.x - tail.x, tip.y - tail.y);
    let len = dx.hypot(dy).max(f64::EPSILON);
    let (ux, uy) = (dx / len, dy / len);
    let base_x = tip.x - ux * ARROW_LEN;
    let base_y = tip.y - uy * ARROW_LEN;
    format!(
        "{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}",
        tip.x,
        tip.y,
        base_x - uy * ARROW_HALF,
        base_y + ux * ARROW_HALF,
        base_x + uy * ARROW_HALF,
        base_y - ux * ARROW_HALF,
    )
}

/// The direction a fill travels when it enters the receiver: (1, 0) when the sender sits to the left, and so on.
pub fn approach(from: Rect, to: Rect) -> (f64, f64) {
    let (a, b) = (from.center(), to.center());
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    if dx.abs() >= dy.abs() {
        (if dx < 0.0 { -1.0 } else { 1.0 }, 0.0)
    } else {
        (0.0, if dy < 0.0 { -1.0 } else { 1.0 })
    }
}

/// The scale that fits `natural` into `available`: never above 1, never below `MIN_SCALE`. Unmeasured, it is 1.
pub fn fit_scale(available: Option<f64>, natural: f64) -> f64 {
    match available {
        Some(width) if width > 0.0 && natural > 0.0 => (width / natural).clamp(MIN_SCALE, 1.0),
        _ => 1.0,
    }
}

/// A card's left edge, kept inside the canvas.
pub(crate) fn card_left(x: f64, canvas_w: f64) -> f64 {
    x.clamp(0.0, (canvas_w - CARD_TEXT_W).max(0.0))
}
