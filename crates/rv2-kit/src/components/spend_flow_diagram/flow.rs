//! Pure model of the spend flow diagram: link resolution, column layout, keyboard
//! movement, figures and the detail panel. No Dioxus here, so every rule is testable
//! without a renderer.

use crate::components::metric_tile::{ChangeTone, change_tone, format_percent};
use crate::components::series_trend_chart::{
    SeriesTone, compact_number, finite_or_zero, non_negative, share, share_label,
};

use super::{FlowApp, FlowLink, FlowModel, FlowOutcome, FlowSource, SpendUnit};

/// Left edge of each column, as a percentage of the body width.
const COLUMN_LEFT: [f64; 3] = [0.0, 37.0, 74.0];
/// Width of every card, as a percentage of the body width.
const CARD_W: f64 = 26.0;
/// Space above the first card and below the last, in px.
const PAD: f64 = 12.0;
const GAP: f64 = 10.0;
const MIN_CARD: f64 = 56.0;
const MIN_ROW: f64 = 36.0;
/// A column with more cards than this switches to one-line rows.
pub const ROW_LIMIT: usize = 7;

/// Tokens and dollars of one flow.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Amount {
    pub tokens: f64,
    pub cost: f64,
}

impl Amount {
    pub fn of(self, unit: SpendUnit) -> f64 {
        match unit {
            SpendUnit::Tokens => non_negative(self.tokens),
            SpendUnit::Cost => non_negative(self.cost),
        }
    }

    fn plus(self, other: Amount) -> Amount {
        Amount {
            tokens: self.tokens + other.tokens,
            cost: self.cost + other.cost,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Source = 0,
    Model = 1,
    Outcome = 2,
}

impl Column {
    pub const ALL: [Column; 3] = [Column::Source, Column::Model, Column::Outcome];

    fn slug(self) -> &'static str {
        match self {
            Self::Source => "src",
            Self::Model => "mdl",
            Self::Outcome => "out",
        }
    }

    pub fn left(self) -> f64 {
        COLUMN_LEFT[self as usize]
    }

    pub fn right(self) -> f64 {
        self.left() + CARD_W
    }
}

/// A card: its column and its position in that column's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardKey {
    pub column: Column,
    pub index: usize,
}

/// A link between two cards with its amounts summed over duplicate pairs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawnLink {
    pub from: CardKey,
    pub to: CardKey,
    pub amount: Amount,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CardBox {
    pub key: CardKey,
    /// Px from the top of the body.
    pub top: f64,
    pub height: f64,
    /// The card's amount in the layout's unit.
    pub value: f64,
    pub overflow: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BandBox {
    pub from: CardKey,
    pub to: CardKey,
    pub value: f64,
    /// SVG path in a viewBox that is 100 wide and as tall as the body in px.
    pub d: String,
    /// Where the twinkle mark sits.
    pub mark: (f64, f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub body_height: f64,
    /// Px per unit of amount.
    pub scale: f64,
    /// Sources, then models, then outcomes, each in list order.
    pub cards: Vec<CardBox>,
    pub bands: Vec<BandBox>,
}

/// Resolves the links the diagram draws. Ends must exist and join adjacent columns.
pub fn draw_links(
    sources: &[FlowSource],
    models: &[FlowModel],
    outcomes: &[FlowOutcome],
    links: &[FlowLink],
) -> Vec<DrawnLink> {
    let source_at = |id: &str| position_of(sources.iter().map(|s| s.id.as_str()), id);
    let model_at = |id: &str| position_of(models.iter().map(|m| m.id.as_str()), id);
    let outcome_at = |id: &str| position_of(outcomes.iter().map(|o| o.id.as_str()), id);
    let mut drawn: Vec<DrawnLink> = Vec::new();
    for link in links {
        let ends = if let (Some(s), Some(m)) = (source_at(&link.from), model_at(&link.to)) {
            Some((
                CardKey {
                    column: Column::Source,
                    index: s,
                },
                CardKey {
                    column: Column::Model,
                    index: m,
                },
            ))
        } else if let (Some(m), Some(o)) = (model_at(&link.from), outcome_at(&link.to)) {
            Some((
                CardKey {
                    column: Column::Model,
                    index: m,
                },
                CardKey {
                    column: Column::Outcome,
                    index: o,
                },
            ))
        } else {
            None
        };
        let Some((from, to)) = ends else {
            continue;
        };
        let amount = Amount {
            tokens: non_negative(link.tokens),
            cost: non_negative(link.cost.unwrap_or(0.0)),
        };
        match drawn.iter().position(|d| d.from == from && d.to == to) {
            Some(at) => drawn[at].amount = drawn[at].amount.plus(amount),
            None => drawn.push(DrawnLink { from, to, amount }),
        }
    }
    drawn
}

pub fn position_of<'a>(mut ids: impl Iterator<Item = &'a str>, id: &str) -> Option<usize> {
    ids.position(|candidate| candidate == id)
}

/// Amount a card stands for: a source's outgoing, an outcome's incoming, and a model's
/// larger side in each unit.
pub fn flow_amount(key: CardKey, drawn: &[DrawnLink]) -> Amount {
    let incoming = drawn
        .iter()
        .filter(|l| l.to == key)
        .fold(Amount::default(), |sum, l| sum.plus(l.amount));
    let outgoing = drawn
        .iter()
        .filter(|l| l.from == key)
        .fold(Amount::default(), |sum, l| sum.plus(l.amount));
    match key.column {
        Column::Source => outgoing,
        Column::Outcome => incoming,
        Column::Model => Amount {
            tokens: incoming.tokens.max(outgoing.tokens),
            cost: incoming.cost.max(outgoing.cost),
        },
    }
}

/// Total of the run: everything the sources emit.
pub fn run_total(drawn: &[DrawnLink]) -> Amount {
    drawn
        .iter()
        .filter(|l| l.from.column == Column::Source)
        .fold(Amount::default(), |sum, l| sum.plus(l.amount))
}

/// Lays out the three columns for `unit` in a body of `height` px, growing when the
/// cards need more room. Returns the cards in column order and one band per drawn link
/// with a positive amount.
pub fn layout(counts: [usize; 3], links: &[DrawnLink], unit: SpendUnit, height: f64) -> Layout {
    let height = finite_or_zero(height).max(0.0);
    let mut outgoing = counts.map(|n| vec![0.0_f64; n]);
    let mut incoming = counts.map(|n| vec![0.0_f64; n]);
    for link in links {
        let value = link.amount.of(unit);
        outgoing[link.from.column as usize][link.from.index] += value;
        incoming[link.to.column as usize][link.to.index] += value;
    }
    let flow = |column: usize, index: usize| match column {
        0 => outgoing[0][index],
        1 => outgoing[1][index].max(incoming[1][index]),
        _ => incoming[2][index],
    };

    let mut scale = f64::INFINITY;
    for (column, &count) in counts.iter().enumerate() {
        let total: f64 = (0..count).map(|index| flow(column, index)).sum();
        if count > 0 && total > 0.0 {
            let budget = height - 2.0 * PAD - (count - 1) as f64 * GAP;
            scale = scale.min(budget.max(0.0) / total);
        }
    }
    if !scale.is_finite() {
        scale = 0.0;
    }

    let mut cards = Vec::new();
    let mut tops: [Vec<f64>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    let mut needed = 0.0_f64;
    for column in 0..3 {
        let count = counts[column];
        let overflow = count > ROW_LIMIT;
        let min_height = if overflow { MIN_ROW } else { MIN_CARD };
        let mut top = PAD;
        for index in 0..count {
            let value = flow(column, index);
            let card_height = (value * scale).max(min_height);
            let key = CardKey {
                column: Column::ALL[column],
                index,
            };
            cards.push(CardBox {
                key,
                top,
                height: card_height,
                value,
                overflow,
            });
            tops[column].push(top);
            top += card_height + GAP;
        }
        if count > 0 {
            needed = needed.max(top - GAP + PAD);
        }
    }

    let mut out_at = tops.clone();
    let mut in_at = tops;
    let mut bands = Vec::new();
    for link in links {
        let value = link.amount.of(unit);
        if value <= 0.0 || scale <= 0.0 {
            continue;
        }
        let thickness = value * scale;
        let (from_column, to_column) = (link.from.column as usize, link.to.column as usize);
        let a0 = out_at[from_column][link.from.index];
        out_at[from_column][link.from.index] += thickness;
        let b0 = in_at[to_column][link.to.index];
        in_at[to_column][link.to.index] += thickness;
        let (x1, x2) = (link.from.column.right(), link.to.column.left());
        bands.push(BandBox {
            from: link.from,
            to: link.to,
            value,
            d: band_path(x1, x2, a0, a0 + thickness, b0, b0 + thickness),
            mark: ((x1 + x2) / 2.0, a0 + thickness / 2.0),
        });
    }

    Layout {
        body_height: height.max(needed),
        scale,
        cards,
        bands,
    }
}

pub fn band_path(x1: f64, x2: f64, a0: f64, a1: f64, b0: f64, b1: f64) -> String {
    let mid = (x1 + x2) / 2.0;
    format!(
        "M{x1:.2} {a0:.2}C{mid:.2} {a0:.2} {mid:.2} {b0:.2} {x2:.2} {b0:.2}L{x2:.2} {b1:.2}C{mid:.2} {b1:.2} {mid:.2} {a1:.2} {x1:.2} {a1:.2}Z"
    )
}

/// The bands touching `key` (one flag each, in band order) and the cards at their ends,
/// `key` first.
pub fn lit_path(key: CardKey, bands: &[BandBox]) -> (Vec<bool>, Vec<CardKey>) {
    let lit: Vec<bool> = bands.iter().map(|b| b.from == key || b.to == key).collect();
    let mut cards = vec![key];
    for (band, _) in bands.iter().zip(&lit).filter(|(_, lit)| **lit) {
        for end in [band.from, band.to] {
            if !cards.contains(&end) {
                cards.push(end);
            }
        }
    }
    (lit, cards)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardMove {
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
}

/// The card a key press moves to. Up and Down stay in the column; Left and Right go to the
/// neighbouring column, nearest to the current card's centre; Home and End jump to the
/// first source and the last outcome.
pub fn next_card(layout: &Layout, from: CardKey, movement: CardMove) -> Option<CardKey> {
    let in_column = |column: Column| {
        layout
            .cards
            .iter()
            .filter(move |c| c.key.column == column)
            .collect::<Vec<_>>()
    };
    match movement {
        CardMove::Up | CardMove::Down => {
            let column = in_column(from.column);
            let at = column.iter().position(|c| c.key == from)?;
            let next = if movement == CardMove::Up {
                at.checked_sub(1)?
            } else {
                at + 1
            };
            column.get(next).map(|c| c.key)
        }
        CardMove::Left | CardMove::Right => {
            let target = match (from.column, movement) {
                (Column::Source, CardMove::Right) => Column::Model,
                (Column::Model, CardMove::Left) => Column::Source,
                (Column::Model, CardMove::Right) => Column::Outcome,
                (Column::Outcome, CardMove::Left) => Column::Model,
                _ => return None,
            };
            let here = layout.cards.iter().find(|c| c.key == from)?;
            let centre = here.top + here.height / 2.0;
            in_column(target)
                .into_iter()
                .min_by(|a, b| {
                    let da = (a.top + a.height / 2.0 - centre).abs();
                    let db = (b.top + b.height / 2.0 - centre).abs();
                    da.total_cmp(&db)
                })
                .map(|c| c.key)
        }
        CardMove::Home => layout
            .cards
            .iter()
            .find(|c| c.key.column == Column::Source)
            .map(|c| c.key),
        CardMove::End => layout
            .cards
            .iter()
            .rev()
            .find(|c| c.key.column == Column::Outcome)
            .map(|c| c.key),
    }
}

/// Change badge against the previous run. Needs a positive previous figure; a lower
/// figure is favourable.
pub fn change_badge(current: f64, previous: Option<f64>) -> Option<(ChangeTone, String)> {
    let previous = previous.filter(|p| p.is_finite() && *p > 0.0)?;
    let change = (non_negative(current) - previous) / previous * 100.0;
    let (_, tone) = change_tone(change, true);
    let text = if change == 0.0 {
        "same as last run".to_string()
    } else {
        let sign = if change < 0.0 { "-" } else { "+" };
        format!("{sign}{} vs last run", format_percent(change.abs()))
    };
    Some((tone, text))
}

/// Tokens as a short figure: `182K`, `1.2M`.
pub fn token_figure(tokens: f64) -> String {
    compact_number(non_negative(tokens)).replace('k', "K")
}

/// Dollars: `$0.74` from a cent up, `$0.0031` below it.
pub fn format_cost(dollars: f64) -> String {
    let value = non_negative(dollars);
    if value == 0.0 {
        "$0.00".to_string()
    } else if value >= 0.01 {
        format!("${value:.2}")
    } else {
        format!("${value:.4}")
    }
}

/// A figure in the unit: tokens short, dollars whole.
pub fn figure(unit: SpendUnit, amount: Amount) -> String {
    match unit {
        SpendUnit::Tokens => token_figure(amount.tokens),
        SpendUnit::Cost => format_cost(amount.cost),
    }
}

/// Price per thousand tokens from a price per million: `$0.0030`.
pub fn price_per_thousand(per_million: f64) -> String {
    format!("${:.4}", non_negative(per_million) / 1000.0)
}

/// Headline and sub-figure of a total: `15K tokens` with `$0.74 spent`, or the reverse.
pub fn headline(unit: SpendUnit, total: Amount) -> (String, String) {
    let tokens = format!("{} tokens", token_figure(total.tokens));
    let cost = format!("{} spent", format_cost(total.cost));
    match unit {
        SpendUnit::Tokens => (tokens, cost),
        SpendUnit::Cost => (cost, tokens),
    }
}

/// The share as spoken: `54 percent`.
pub fn share_words(ratio: f64) -> String {
    share_label(ratio).replace('%', " percent")
}

/// Accessible name of a card: label, amounts in both units, share, price for a model,
/// then the routes it takes.
pub fn card_name(
    label: &str,
    amount: Amount,
    ratio: f64,
    price: Option<f64>,
    routes: &[String],
) -> String {
    let mut parts = vec![
        label.to_string(),
        format!("{} tokens", token_figure(amount.tokens)),
        format_cost(amount.cost),
        format!("{} of all", share_words(ratio)),
    ];
    if let Some(price) = price {
        parts.push(format!("{} per thousand tokens", price_per_thousand(price)));
    }
    parts.extend(routes.iter().cloned());
    parts.join(", ")
}

/// Label of a card, or empty when the key points past its list.
pub fn label_of(
    key: CardKey,
    sources: &[FlowSource],
    models: &[FlowModel],
    outcomes: &[FlowOutcome],
) -> String {
    let label = match key.column {
        Column::Source => sources.get(key.index).map(|s| s.label.clone()),
        Column::Model => models.get(key.index).map(|m| m.label.clone()),
        Column::Outcome => outcomes.get(key.index).map(|o| o.label.clone()),
    };
    label.unwrap_or_default()
}

/// Incoming and outgoing legs of a card: the other card's label and the amount.
pub fn legs(
    key: CardKey,
    drawn: &[DrawnLink],
    sources: &[FlowSource],
    models: &[FlowModel],
    outcomes: &[FlowOutcome],
) -> (Vec<(String, Amount)>, Vec<(String, Amount)>) {
    let incoming: Vec<(String, Amount)> = drawn
        .iter()
        .filter(|l| l.to == key)
        .map(|l| (label_of(l.from, sources, models, outcomes), l.amount))
        .collect();
    let outgoing: Vec<(String, Amount)> = drawn
        .iter()
        .filter(|l| l.from == key)
        .map(|l| (label_of(l.to, sources, models, outcomes), l.amount))
        .collect();
    (incoming, outgoing)
}

pub fn route_text(prefix: &str, legs: &[(String, Amount)], unit: SpendUnit) -> Option<String> {
    if legs.is_empty() {
        return None;
    }
    let items: Vec<String> = legs
        .iter()
        .map(|(label, amount)| format!("{label} {}", figure(unit, *amount)))
        .collect();
    Some(format!("{prefix} {}", items.join(", ")))
}

/// Route words for the accessible name: `from ...` then `to ...`.
pub fn routes_for(
    key: CardKey,
    drawn: &[DrawnLink],
    sources: &[FlowSource],
    models: &[FlowModel],
    outcomes: &[FlowOutcome],
    unit: SpendUnit,
) -> Vec<String> {
    let (incoming, outgoing) = legs(key, drawn, sources, models, outcomes);
    [
        route_text("from", &incoming, unit),
        route_text("to", &outgoing, unit),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Content of the detail panel: label and value pairs, then named lists.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Detail {
    pub facts: Vec<(String, String)>,
    pub sections: Vec<(String, Vec<(String, String)>)>,
}

pub fn amount_text(amount: Amount) -> String {
    format!(
        "{} tokens, {}",
        token_figure(amount.tokens),
        format_cost(amount.cost)
    )
}

pub fn leg_rows(legs: Vec<(String, Amount)>) -> Vec<(String, String)> {
    legs.into_iter()
        .map(|(label, amount)| (label, amount_text(amount)))
        .collect()
}

/// The panel for a card: a source lists what it fed, a model what came in and went out,
/// an outcome what produced it. Both units are shown.
pub fn detail(
    key: CardKey,
    drawn: &[DrawnLink],
    sources: &[FlowSource],
    models: &[FlowModel],
    outcomes: &[FlowOutcome],
    unit: SpendUnit,
    total: Amount,
) -> Detail {
    let amount = flow_amount(key, drawn);
    let ratio = share(amount.of(unit), total.of(unit));
    let (incoming, outgoing) = legs(key, drawn, sources, models, outcomes);
    let mut facts = vec![
        ("Tokens".to_string(), token_figure(amount.tokens)),
        ("Cost".to_string(), format_cost(amount.cost)),
    ];
    let mut sections = Vec::new();
    match key.column {
        Column::Source => {
            facts.push(("Share".to_string(), share_label(ratio)));
            sections.push(("Feeds".to_string(), leg_rows(outgoing)));
        }
        Column::Model => {
            let price = models
                .get(key.index)
                .and_then(|m| m.price)
                .map_or("not set".to_string(), |p| {
                    format!("{} per 1K tokens", price_per_thousand(p))
                });
            facts.insert(0, ("Price".to_string(), price));
            sections.push(("In".to_string(), leg_rows(incoming)));
            sections.push(("Out".to_string(), leg_rows(outgoing)));
        }
        Column::Outcome => {
            facts.push(("Share".to_string(), share_label(ratio)));
            sections.push(("From".to_string(), leg_rows(incoming)));
        }
    }
    Detail { facts, sections }
}

pub fn tone_key(tone: Option<SeriesTone>) -> &'static str {
    match tone {
        Some(tone) => tone.as_str(),
        None => "neutral",
    }
}

pub fn change_tone_name(tone: ChangeTone) -> &'static str {
    match tone {
        ChangeTone::Favourable => "favourable",
        ChangeTone::Unfavourable => "unfavourable",
        ChangeTone::Neutral => "neutral",
    }
}

/// Band colour: the model's colour, since every band touches exactly one model.
pub fn band_tone(band: &BandBox, models: &[FlowModel]) -> &'static str {
    let model = if band.from.column == Column::Model {
        band.from
    } else {
        band.to
    };
    tone_key(models.get(model.index).and_then(|m| m.color))
}

/// Text of an app tile: its own text, else the first letter of its name.
pub fn tile_text(app: &FlowApp) -> String {
    app.tile
        .clone()
        .unwrap_or_else(|| app.name.chars().take(1).collect())
}

pub fn card_id(base: &str, key: CardKey) -> String {
    format!("{base}-{}-{}", key.column.slug(), key.index)
}
