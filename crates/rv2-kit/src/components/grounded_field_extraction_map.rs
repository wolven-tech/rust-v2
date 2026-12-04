//! Source documents beside the fields a model read from them, with every extracted value tied to the words it came from.
//!
//! Design choice: a field is found only when its `quote` is an exact substring of the text; a value whose quote is absent is never shown.
//! Design choice: a matched quote with no `value` still counts and is linked; its row reads "No value".
//! Design choice: overlapping quotes share words; a shared run takes the tone of its first revealed field in display order.
//! Design choice: the sequence holds while the pointer is on a row or a row has keyboard focus; a held step restarts its full delay on release.
//! Design choice: with `auto_play` off each document arrives settled and playback starts paused.
//! Design choice: connectors are measured in the browser, so server rendering draws rows and highlights without lines.
//! Browser checks: fields fill in display order and each connector draws; hovering a row or a highlighted span focuses that field and scrolls its quote into view; Space toggles play and Left and Right step while paused; connectors follow scroll and resize; at phone width the columns stack with no connectors and no page scroll; reduced motion shows the settled state at once.
//! Not implemented: the outgoing document does not animate out, only the incoming one blurs in over it; source and reader marks are initials, not glyphs.

use std::ops::Range;

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list, each_resize, next_id, sleep};

const CSS: Asset = asset!("/assets/grounded-field-extraction-map.css");
/// Time a field takes to fill, in milliseconds.
pub const FILL_MS: u32 = 700;
/// Time a finished document rests before the next one starts, or before playback stops.
pub const DWELL_MS: u32 = 2_200;

/// The reader that extracted the fields.
#[derive(Clone, Debug, PartialEq)]
pub struct Reader {
    pub id: String,
    pub name: String,
    pub subtitle: Option<String>,
}

/// Where a document came from; `kind` picks its mark, `label` is shown beside it.
#[derive(Clone, Debug, PartialEq)]
pub struct DocumentSource {
    pub kind: String,
    pub label: String,
}

/// One value the reader was asked to extract.
#[derive(Clone, Debug, PartialEq)]
pub struct ExtractField {
    pub id: String,
    pub label: String,
    pub r#type: String,
    pub value: Option<String>,
    pub quote: Option<String>,
}

/// A source document and the fields extracted from it, in display order.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceDocument {
    pub id: String,
    pub title: String,
    pub text: String,
    pub source: Option<DocumentSource>,
    pub meta: Option<String>,
    pub fields: Vec<ExtractField>,
}

/// Byte range of the first exact occurrence of `quote` in `text`. An absent or empty quote matches nothing.
pub fn quote_span(text: &str, quote: Option<&str>) -> Option<Range<usize>> {
    let quote = quote.filter(|quote| !quote.is_empty())?;
    let start = text.find(quote)?;
    Some(start..start + quote.len())
}

/// The matched span of every field in display order; `None` means not in input.
pub fn field_spans(document: &SourceDocument) -> Vec<Option<Range<usize>>> {
    document
        .fields
        .iter()
        .map(|field| quote_span(&document.text, field.quote.as_deref()))
        .collect()
}

/// Fields among the first `filled` whose quote was found.
pub fn found_count(spans: &[Option<Range<usize>>], filled: usize) -> usize {
    spans.iter().take(filled).flatten().count()
}

/// A stretch of document text between span boundaries, with the fields whose spans cover it.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub text: String,
    /// Field indices whose span covers this run, in display order.
    pub covers: Vec<usize>,
    /// Field indices whose span begins at this run.
    pub starts: Vec<usize>,
}

/// Splits `text` at every span edge so each run is covered by the same set of fields.
pub fn runs(text: &str, spans: &[Option<Range<usize>>]) -> Vec<Run> {
    let mut cuts = vec![0, text.len()];
    for span in spans.iter().flatten() {
        cuts.push(span.start);
        cuts.push(span.end);
    }
    cuts.sort_unstable();
    cuts.dedup();
    cuts.windows(2)
        .filter(|pair| pair[0] < pair[1])
        .map(|pair| {
            let (from, to) = (pair[0], pair[1]);
            let inside = |span: &Range<usize>| span.start <= from && to <= span.end;
            let covers = spans
                .iter()
                .enumerate()
                .filter(|(_, span)| span.as_ref().is_some_and(|span| inside(span)))
                .map(|(index, _)| index)
                .collect();
            let starts = spans
                .iter()
                .enumerate()
                .filter(|(_, span)| span.as_ref().is_some_and(|span| span.start == from))
                .map(|(index, _)| index)
                .collect();
            Run {
                text: text[from..to].to_string(),
                covers,
                starts,
            }
        })
        .collect()
}

fn hash_tone(key: &str) -> u8 {
    let hash = key.bytes().fold(0u32, |hash, byte| {
        hash.wrapping_mul(31).wrapping_add(u32::from(byte))
    });
    u8::try_from(hash % 6 + 1).unwrap_or(1)
}

/// Colour tone 1 to 6 for a declared field type. The six usual types each get their own.
pub fn type_tone(kind: &str) -> u8 {
    match kind.trim().to_ascii_lowercase().as_str() {
        "string" => 1,
        "number" => 2,
        "date" => 3,
        "enum" => 4,
        "boolean" => 5,
        "email" => 6,
        other => hash_tone(other),
    }
}

/// Cubic path from a span's end `(x1, y1)` to a row's leading edge `(x2, y2)`, leaving and entering horizontally.
pub fn curve_d(x1: f64, y1: f64, x2: f64, y2: f64) -> String {
    let mid = (x1 + x2) / 2.0;
    format!("M {x1:.1} {y1:.1} C {mid:.1} {y1:.1} {mid:.1} {y2:.1} {x2:.1} {y2:.1}")
}

/// The extractor's count badge.
pub fn count_label(found: usize, total: usize) -> String {
    format!("{found}/{total} from input")
}

/// The sentence a finished document announces once.
pub fn completion_line(title: &str, found: usize, total: usize) -> String {
    format!("{title}: {found} of {total} fields found in the input")
}

/// What playback needs to decide its next step.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaybackState {
    pub counts: Vec<usize>,
    pub doc: usize,
    pub filled: usize,
    pub paused: bool,
    pub held: bool,
    pub auto_play: bool,
    pub reduced: bool,
}

/// One scheduled change of playback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Idle,
    /// Fill fields up to this count.
    Fill(usize),
    /// Move to the next document.
    Next,
    /// Stop after the last document; the controls then show paused.
    Stop,
}

/// The next step for a playback state. Paused or held playback is idle.
pub fn next_step(state: &PlaybackState) -> Step {
    if !state.auto_play || state.paused || state.held {
        return Step::Idle;
    }
    let Some(&total) = state.counts.get(state.doc) else {
        return Step::Idle;
    };
    if state.filled < total {
        return Step::Fill(if state.reduced {
            total
        } else {
            state.filled + 1
        });
    }
    if state.doc + 1 < state.counts.len() {
        Step::Next
    } else {
        Step::Stop
    }
}

/// Milliseconds before `step` applies. Reduced motion fills at once.
pub fn step_delay(step: Step, reduced: bool) -> u32 {
    match step {
        Step::Idle => 0,
        Step::Fill(_) if reduced => 0,
        Step::Fill(_) => FILL_MS,
        Step::Next | Step::Stop => DWELL_MS,
    }
}

/// One field row as drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct RowView {
    pub index: usize,
    pub dom_id: String,
    pub label: String,
    pub type_word: String,
    pub tone: u8,
    /// `pending`, `found` or `missing`.
    pub state: &'static str,
    pub value: String,
    pub aria: String,
    pub focused: bool,
    pub dimmed: bool,
}

/// The rows for a document: `filled` fields are revealed, the rest read as reading.
pub fn row_views(
    fields: &[ExtractField],
    spans: &[Option<Range<usize>>],
    filled: usize,
    focus: Option<usize>,
    id_prefix: &str,
) -> Vec<RowView> {
    fields
        .iter()
        .enumerate()
        .map(|(index, field)| {
            let (state, value, aria) = if index >= filled {
                (
                    "pending",
                    "…".to_string(),
                    format!("{}: reading", field.label),
                )
            } else if spans.get(index).is_some_and(Option::is_some) {
                let value = field
                    .value
                    .clone()
                    .unwrap_or_else(|| "No value".to_string());
                let aria = format!("{}: {value}", field.label);
                ("found", value, aria)
            } else {
                (
                    "missing",
                    "Not in input".to_string(),
                    format!("{}: not in input", field.label),
                )
            };
            RowView {
                index,
                dom_id: format!("{id_prefix}{index}"),
                label: field.label.clone(),
                type_word: field.r#type.clone(),
                tone: type_tone(&field.r#type),
                state,
                value,
                aria,
                focused: focus == Some(index),
                dimmed: focus.is_some_and(|focused| focused != index),
            }
        })
        .collect()
}

/// One stretch of document text as drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct RunView {
    pub text: String,
    /// Tone of the first revealed field covering this run; `None` for plain text.
    pub tone: Option<u8>,
    pub emphasised: bool,
    pub dimmed: bool,
    /// Space-separated field indices whose span begins here; the anchor scrolling and measuring find.
    pub starts: String,
    /// The field a pointer on this run focuses.
    pub hover: Option<usize>,
}

/// The document text as drawn, with revealed quotes highlighted and the focused field emphasised.
pub fn run_views(
    fields: &[ExtractField],
    text: &str,
    spans: &[Option<Range<usize>>],
    filled: usize,
    focus: Option<usize>,
) -> Vec<RunView> {
    runs(text, spans)
        .into_iter()
        .map(|run| {
            let shown: Vec<usize> = run
                .covers
                .iter()
                .copied()
                .filter(|&index| index < filled)
                .collect();
            let tone = shown
                .first()
                .and_then(|&index| fields.get(index))
                .map(|field| type_tone(&field.r#type));
            let emphasised =
                tone.is_some() && focus.is_some_and(|focused| shown.contains(&focused));
            RunView {
                text: run.text,
                tone,
                emphasised,
                dimmed: focus.is_some() && !emphasised,
                starts: run
                    .starts
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(" "),
                hover: shown.first().copied(),
            }
        })
        .collect()
}

/// A connector as drawn.
#[derive(Clone, Debug, PartialEq)]
struct LinkView {
    key: String,
    d: String,
    tone: u8,
    emphasised: bool,
    dimmed: bool,
}

/// A connector measured in the browser, in stage pixels.
#[derive(Clone, Debug, PartialEq)]
struct Link {
    field: usize,
    d: String,
}

/// Stage-relative `[x1, y1, x2, y2]` for each field: the end of its anchor run and the leading edge of its row.
/// A field whose element is missing yields `None`. `None` overall with no browser.
fn measure_links(
    stage_id: &str,
    row_prefix: &str,
    fields: &[usize],
) -> Option<Vec<Option<[f64; 4]>>> {
    #[cfg(target_arch = "wasm32")]
    return Some(browser::measure_links(stage_id, row_prefix, fields));
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (stage_id, row_prefix, fields);
        None
    }
}

/// Whether the text region `text_id` has more below its visible end. `None` with no browser.
fn text_has_more(text_id: &str) -> Option<bool> {
    #[cfg(target_arch = "wasm32")]
    return Some(browser::text_has_more(text_id));
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = text_id;
        None
    }
}

/// Scrolls the anchor of field `index` into view inside the text region, nearest edge.
fn reveal(stage_id: &str, index: usize) {
    #[cfg(target_arch = "wasm32")]
    browser::reveal(stage_id, index);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (stage_id, index);
}

/// Whether the viewer has not asked for reduced motion. `None` with no browser.
fn prefers_motion() -> Option<bool> {
    #[cfg(target_arch = "wasm32")]
    return browser::prefers_motion();
    #[cfg(not(target_arch = "wasm32"))]
    None
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use wasm_bindgen::JsCast;
    use web_sys::Document;

    fn document() -> Option<Document> {
        web_sys::window()?.document()
    }

    pub(super) fn measure_links(
        stage_id: &str,
        row_prefix: &str,
        fields: &[usize],
    ) -> Vec<Option<[f64; 4]>> {
        let Some(document) = document() else {
            return Vec::new();
        };
        let Some(stage) = document.get_element_by_id(stage_id) else {
            return Vec::new();
        };
        let base = stage.get_bounding_client_rect();
        fields
            .iter()
            .map(|&index| {
                let from = stage
                    .query_selector(&format!("[data-starts~=\"{index}\"]"))
                    .ok()
                    .flatten()?;
                let to = document.get_element_by_id(&format!("{row_prefix}{index}"))?;
                let a = from.get_bounding_client_rect();
                let b = to.get_bounding_client_rect();
                Some([
                    a.right() - base.left(),
                    (a.top() + a.bottom()) / 2.0 - base.top(),
                    b.left() - base.left(),
                    (b.top() + b.bottom()) / 2.0 - base.top(),
                ])
            })
            .collect()
    }

    pub(super) fn text_has_more(text_id: &str) -> bool {
        document()
            .and_then(|document| document.get_element_by_id(text_id))
            .is_some_and(|el| el.scroll_height() - el.scroll_top() - el.client_height() > 4)
    }

    pub(super) fn reveal(stage_id: &str, index: usize) {
        let selector = format!("#{stage_id} [data-starts~=\"{index}\"]");
        let Some(target) =
            document().and_then(|document| document.query_selector(&selector).ok().flatten())
        else {
            return;
        };
        let options = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&options, &"block".into(), &"nearest".into());
        let Ok(scroll) = js_sys::Reflect::get(&target, &"scrollIntoView".into()) else {
            return;
        };
        if let Ok(scroll) = scroll.dyn_into::<js_sys::Function>() {
            let _ = scroll.call1(&target, &options);
        }
    }

    pub(super) fn prefers_motion() -> Option<bool> {
        let window = web_sys::window()?;
        let match_media = js_sys::Reflect::get(&window, &"matchMedia".into())
            .ok()?
            .dyn_into::<js_sys::Function>()
            .ok()?;
        let query = match_media
            .call1(&window, &"(prefers-reduced-motion: reduce)".into())
            .ok()?;
        let matches = js_sys::Reflect::get(&query, &"matches".into())
            .ok()?
            .as_bool()?;
        Some(!matches)
    }
}

fn bump(mut signal: Signal<u64>) {
    let next = signal.peek().wrapping_add(1);
    signal.set(next);
}

/// Sets the focused field, returns focus to the document, and resets the browse position.
fn settle(
    mut at_doc: Signal<usize>,
    mut filled: Signal<usize>,
    mut focused: Signal<Option<usize>>,
    counts: &[usize],
    index: usize,
) {
    at_doc.set(index);
    filled.set(counts.get(index).copied().unwrap_or(0));
    focused.set(None);
}

fn initial(text: &str) -> char {
    text.chars()
        .find(|c| c.is_alphabetic())
        .map_or('?', |c| c.to_uppercase().next().unwrap_or(c))
}

/// Source documents with each extracted value tied to the words it came from, and the reader's count.
#[component]
pub fn GroundedFieldExtractionMap(
    documents: Vec<SourceDocument>,
    model: Reader,
    #[props(default = true)] auto_play: bool,
    #[props(default, into)] class_name: String,
) -> Element {
    let id = use_hook(|| format!("kit-gfem-{}", next_id()));
    let stage_id = format!("{id}-stage");
    let text_id = format!("{id}-text");
    let row_prefix = format!("{id}-f");

    let counts: Vec<usize> = documents
        .iter()
        .map(|document| document.fields.len())
        .collect();
    let first_total = counts.first().copied().unwrap_or(0);
    let total_docs = counts.len();
    let mut at_doc = use_signal(|| 0usize);
    let mut filled = use_signal(move || if auto_play { 0 } else { first_total });
    let mut paused = use_signal(move || !auto_play);
    let mut held = use_signal(|| false);
    let mut focused = use_signal(|| None::<usize>);
    let mut reduced = use_signal(|| false);
    let mut generation = use_signal(|| 0u64);
    let tick = use_signal(|| 0u64);
    let mut links = use_signal(Vec::<Link>::new);
    let mut more_below = use_signal(|| false);
    let mut live = use_signal(String::new);

    let doc = at_doc().min(total_docs.saturating_sub(1));
    let current = documents.get(doc).cloned();
    let spans = current.as_ref().map(field_spans).unwrap_or_default();
    let fields: &[ExtractField] = match &current {
        Some(document) => &document.fields,
        None => &[],
    };
    let text = current
        .as_ref()
        .map_or("", |document| document.text.as_str());
    let total = fields.len();
    let filled_now = filled().min(total);
    let found_shown = found_count(&spans, filled_now);
    let found_total = found_count(&spans, total);
    let complete = filled_now >= total;
    let focus = focused();
    let is_paused = paused();
    let finished = auto_play && is_paused && doc + 1 >= total_docs && complete;
    let show_nav = total_docs > 1 && is_paused;
    let at_first = doc == 0;
    let playback_state = if !auto_play {
        "manual"
    } else if finished {
        "finished"
    } else if is_paused {
        "paused"
    } else {
        "playing"
    };
    let play_label = if finished {
        "Replay"
    } else if is_paused {
        "Play"
    } else {
        "Pause"
    };

    let playback = PlaybackState {
        counts: counts.clone(),
        doc,
        filled: filled_now,
        paused: is_paused,
        held: held(),
        auto_play,
        reduced: reduced(),
    };
    use_effect(use_reactive(
        (&playback,),
        move |(state,): (PlaybackState,)| {
            let token = generation.peek().wrapping_add(1);
            generation.set(token);
            let step = next_step(&state);
            if step == Step::Idle {
                return;
            }
            let delay = step_delay(step, state.reduced);
            spawn(async move {
                sleep(delay).await;
                if *generation.peek() != token {
                    return;
                }
                match step {
                    Step::Idle => {}
                    Step::Fill(count) => filled.set(count),
                    Step::Next => {
                        at_doc.set(state.doc + 1);
                        filled.set(0);
                    }
                    Step::Stop => paused.set(true),
                }
            });
        },
    ));

    let resize_stage = stage_id.clone();
    use_effect(move || {
        let stage = resize_stage.clone();
        spawn(async move {
            each_resize(&stage, move || bump(tick)).await;
        });
    });

    use_hook(move || {
        spawn(async move {
            if prefers_motion() == Some(false) {
                reduced.set(true);
            }
        });
    });

    let reveal_stage = stage_id.clone();
    use_effect(use_reactive(
        (&focus,),
        move |(target,): (Option<usize>,)| {
            if let Some(index) = target {
                reveal(&reveal_stage, index);
            }
        },
    ));

    let revealed: Vec<usize> = (0..filled_now)
        .filter(|&index| spans[index].is_some())
        .collect();
    let measure_stage = stage_id.clone();
    let measure_prefix = row_prefix.clone();
    let overflow_text = text_id.clone();
    use_effect(use_reactive(
        (&revealed, &doc, &tick()),
        move |(indices, _doc, _tick): (Vec<usize>, usize, u64)| {
            if let Some(points) = measure_links(&measure_stage, &measure_prefix, &indices) {
                let next: Vec<Link> = indices
                    .iter()
                    .zip(points)
                    .filter_map(|(&field, point)| {
                        let [x1, y1, x2, y2] = point?;
                        Some(Link {
                            field,
                            d: curve_d(x1, y1, x2, y2),
                        })
                    })
                    .collect();
                links.set(next);
            }
            if let Some(more) = text_has_more(&overflow_text) {
                more_below.set(more);
            }
        },
    ));

    let announcement = current
        .as_ref()
        .filter(|_| complete)
        .map(|document| completion_line(&document.title, found_total, total));
    use_effect(use_reactive(
        (&announcement,),
        move |(message,): (Option<String>,)| {
            live.set(message.unwrap_or_default());
        },
    ));

    let rows = row_views(fields, &spans, filled_now, focus, &row_prefix);
    let run_list = run_views(fields, text, &spans, filled_now, focus);
    let link_views: Vec<LinkView> = links()
        .into_iter()
        .filter(|link| {
            link.field < filled_now && spans.get(link.field).is_some_and(Option::is_some)
        })
        .map(|link| LinkView {
            key: format!("{doc}-{}", link.field),
            tone: fields
                .get(link.field)
                .map_or(1, |field| type_tone(&field.r#type)),
            emphasised: focus == Some(link.field),
            dimmed: focus.is_some_and(|focused| focused != link.field),
            d: link.d,
        })
        .collect();
    let stack: Vec<(usize, &'static str, String)> = (0..total_docs)
        .map(|index| {
            let state = if index < doc {
                "done"
            } else if index == doc {
                "current"
            } else {
                "todo"
            };
            (
                index,
                state,
                format!("Document {} of {}", index + 1, total_docs),
            )
        })
        .collect();
    let position = format!("Document {} of {}", doc + 1, total_docs);
    let count_text = count_label(found_shown, total);
    let status_state = if complete { "done" } else { "reading" };
    let status_text = if complete {
        format!("done · {found_shown}/{total}")
    } else {
        format!("reading · {filled_now}/{total}")
    };
    let active = !complete && !is_paused && total_docs > 0;
    let has_doc = current.is_some();
    let title = current
        .as_ref()
        .map(|document| document.title.clone())
        .unwrap_or_default();
    let meta = current.as_ref().and_then(|document| document.meta.clone());
    let doc_id = current
        .as_ref()
        .map(|document| document.id.clone())
        .unwrap_or_default();
    let source_mark = current
        .as_ref()
        .and_then(|document| document.source.as_ref())
        .map(|source| {
            (
                hash_tone(&source.kind).to_string(),
                initial(&source.label).to_string(),
                source.label.clone(),
            )
        });
    let reader_tone = hash_tone(&model.id).to_string();
    let reader_letter = initial(&model.name).to_string();
    let model_name = model.name.clone();
    let live_text = live();
    let root_class = class_list("kit-gfem", &class_name);
    let toggle_disabled = !auto_play;

    let counts_prev = counts.clone();
    let counts_next = counts.clone();
    let counts_keys = counts.clone();

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            id: "{id}",
            class: "{root_class}",
            "data-playback": playback_state,
            if total_docs > 0 {
                header { class: "kit-gfem__bar",
                    if total_docs > 1 {
                        span { class: "kit-gfem__position", "{position}" }
                    }
                    div {
                        class: "kit-gfem__playback",
                        role: "group",
                        aria_label: "Playback",
                        onkeydown: move |event: KeyboardEvent| {
                            if !paused() {
                                return;
                            }
                            match event.key() {
                                Key::ArrowLeft if doc > 0 => {
                                    event.prevent_default();
                                    settle(at_doc, filled, focused, &counts_keys, doc - 1);
                                }
                                Key::ArrowRight if doc + 1 < total_docs => {
                                    event.prevent_default();
                                    settle(at_doc, filled, focused, &counts_keys, doc + 1);
                                }
                                _ => {}
                            }
                        },
                        if show_nav {
                            button {
                                r#type: "button",
                                class: "kit-gfem__btn",
                                "aria-label": "Previous document",
                                disabled: at_first,
                                onclick: move |_| settle(at_doc, filled, focused, &counts_prev, doc.saturating_sub(1)),
                                "Previous"
                            }
                        }
                        button {
                            r#type: "button",
                            class: "kit-gfem__btn kit-gfem__toggle",
                            disabled: toggle_disabled,
                            onclick: move |_| {
                                if finished {
                                    at_doc.set(0);
                                    filled.set(0);
                                    focused.set(None);
                                    paused.set(false);
                                } else {
                                    paused.set(!paused());
                                }
                            },
                            "{play_label}"
                        }
                        if show_nav {
                            button {
                                r#type: "button",
                                class: "kit-gfem__btn",
                                "aria-label": "Next document",
                                disabled: total_docs <= doc + 1,
                                onclick: move |_| settle(at_doc, filled, focused, &counts_next, doc + 1),
                                "Next"
                            }
                        }
                    }
                }
            }
            div { id: "{stage_id}", class: "kit-gfem__stage",
                if has_doc {
                    article {
                        key: "{doc_id}",
                        class: "kit-gfem__card kit-gfem__doc",
                        aria_label: "{title}",
                        header { class: "kit-gfem__head",
                            span { class: "kit-gfem__source",
                                if let Some((tone, letter, label)) = &source_mark {
                                    span { class: "kit-gfem__mark", "data-tone": "{tone}", "aria-hidden": "true", "{letter}" }
                                    span { class: "kit-gfem__source-label", title: "{label}", "{label}" }
                                }
                            }
                            span { class: "kit-gfem__trail",
                                ol { class: "kit-gfem__stack", aria_label: "Documents",
                                    for (index, state, label) in stack {
                                        li { key: "{index}", "data-state": state,
                                            span { class: "kit-sr", "{label}" }
                                        }
                                    }
                                }
                                span { class: "kit-gfem__status", "data-state": status_state, "{status_text}" }
                            }
                        }
                        h3 { class: "kit-gfem__title", title: "{title}", "{title}" }
                        if let Some(meta_line) = &meta {
                            p { class: "kit-gfem__meta", title: "{meta_line}", "{meta_line}" }
                        }
                        div { class: "kit-gfem__textwrap", "data-more": if more_below() { "true" } else { "false" },
                            div {
                                id: "{text_id}",
                                class: "kit-gfem__text",
                                tabindex: "0",
                                role: "region",
                                aria_label: "Document text",
                                onscroll: move |_| bump(tick),
                                p { class: "kit-gfem__body",
                                    for (position, RunView { text, tone, emphasised, dimmed, starts, hover }) in run_list.into_iter().enumerate() {
                                        span {
                                            key: "{position}",
                                            class: "kit-gfem__run",
                                            "data-tone": tone.map(|tone| tone.to_string()).unwrap_or_default(),
                                            "data-hl": if tone.is_some() { "true" } else { "false" },
                                            "data-emph": if emphasised { "true" } else { "false" },
                                            "data-dim": if dimmed { "true" } else { "false" },
                                            "data-starts": "{starts}",
                                            onmouseenter: move |_| {
                                                if let Some(index) = hover {
                                                    focused.set(Some(index));
                                                }
                                            },
                                            onmouseleave: move |_| focused.set(None),
                                            "{text}"
                                        }
                                    }
                                }
                            }
                            span { class: "kit-gfem__fade", "aria-hidden": "true" }
                        }
                    }
                }
                section { class: "kit-gfem__card kit-gfem__extractor", aria_label: "Extracted fields",
                    header { class: "kit-gfem__head",
                        span { class: "kit-gfem__who-wrap",
                            span { class: "kit-gfem__mark", "data-tone": "{reader_tone}", "data-active": if active { "true" } else { "false" }, "aria-hidden": "true", "{reader_letter}" }
                            span { class: "kit-gfem__who",
                                span { class: "kit-gfem__model", "{model_name}" }
                                if let Some(subtitle) = &model.subtitle {
                                    span { class: "kit-gfem__sub", "{subtitle}" }
                                }
                            }
                        }
                        if has_doc {
                            span { class: "kit-gfem__count", "{count_text}" }
                        }
                    }
                    if has_doc {
                        ul { class: "kit-gfem__rows", aria_label: "Fields",
                            for RowView { index, dom_id, label, type_word, tone, state, value, aria, focused: is_focused, dimmed } in rows {
                                li { key: "{index}", class: "kit-gfem__item",
                                    button {
                                        r#type: "button",
                                        id: "{dom_id}",
                                        class: "kit-gfem__row",
                                        "data-state": state,
                                        "data-tone": "{tone}",
                                        "data-focus": if is_focused { "true" } else { "false" },
                                        "data-dim": if dimmed { "true" } else { "false" },
                                        aria_label: "{aria}",
                                        onmouseenter: move |_| {
                                            focused.set(Some(index));
                                            held.set(true);
                                        },
                                        onmouseleave: move |_| {
                                            focused.set(None);
                                            held.set(false);
                                        },
                                        onfocus: move |_| {
                                            focused.set(Some(index));
                                            held.set(true);
                                        },
                                        onblur: move |_| {
                                            focused.set(None);
                                            held.set(false);
                                        },
                                        onclick: move |_| focused.set(Some(index)),
                                        span { class: "kit-gfem__key", title: "{label}", "{label}" }
                                        span { class: "kit-gfem__type", "{type_word}" }
                                        span { key: "{state}", class: "kit-gfem__value", "data-state": state, title: "{value}", "{value}" }
                                    }
                                }
                            }
                        }
                    }
                }
                svg { class: "kit-gfem__links", "aria-hidden": "true",
                    for LinkView { key, d, tone, emphasised, dimmed } in link_views {
                        path {
                            key: "{key}",
                            class: "kit-gfem__link",
                            "data-tone": "{tone}",
                            "data-emph": if emphasised { "true" } else { "false" },
                            "data-dim": if dimmed { "true" } else { "false" },
                            d: "{d}",
                        }
                    }
                }
            }
            div { class: "kit-sr", role: "status", "aria-live": "polite", "{live_text}" }
        }
    }
}
