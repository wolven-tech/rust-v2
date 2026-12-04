//! Research run board: a research agent at work, as a source list beside the report it is writing.
//!
//! Design choice: the component keeps no clock. `elapsed_seconds` is the host's value, shown in the footer while the run is running.
//! Design choice: the connector is an SVG path from the reading source to the first unfinished section. The browser measures both ends after each change, and the path is drawn only while the run is running and motion is allowed.
//! Design choice: the stop control sits in the footer beside the open-report action, so Tab reaches the source list, then the dig-deeper actions, then the footer, in the order the spec gives.
//! Design choice: a citation is a distinct read source that some section cites. A section's own count and logos use the same rule.
//! Design choice: `root_hook` is an extra class. A host sets kit tokens under it to restyle the board for its own palette.
//! Not implemented: counts re-enter with a short fade instead of tweening digits. A newly read source's logo fades into its citation row rather than travelling there. The expanded source card sits under the list, not beside its row. A source `color` is applied inline, the one colour that does not come from an rv2 register, because the host supplies it as data.
//! Browser checks: the list scrolls the reading row into view; the connector follows both ends while the list scrolls and the window resizes; the bottom fade shows only while rows lie below; Escape closes the source card and returns focus to its row; the narrow layout hides the connector and the footer labels, which stay readable to assistive technology.

use dioxus::prelude::*;

use crate::internal::{KIT_CSS, class_list, each_resize, focus_id, next_id};

const CSS: Asset = asset!("/assets/research-run-board.css");

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RunStatus {
    #[default]
    Running,
    Done,
    Stopped,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SourceStatus {
    #[default]
    Queued,
    Reading,
    Read,
    Skipped,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SectionStatus {
    #[default]
    Queued,
    Writing,
    Done,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentInfo {
    pub id: String,
    pub name: String,
    pub model: Option<String>,
    pub logo: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Source {
    pub id: String,
    pub title: String,
    pub domain: String,
    pub logo: Option<String>,
    pub full: bool,
    pub color: Option<String>,
    pub status: SourceStatus,
    pub quote: Option<String>,
    pub mark: Option<String>,
    pub section_ids: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Section {
    pub id: String,
    pub title: String,
    pub status: SectionStatus,
    pub summary: Option<String>,
    pub words: Option<u32>,
    pub cite_ids: Vec<String>,
    pub deeper: bool,
}

/// `m:ss`, or `h:mm:ss` from an hour on.
pub fn clock_label(seconds: u64) -> String {
    let (hours, minutes, secs) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes}:{secs:02}")
    }
}

pub fn sections_written(sections: &[Section]) -> usize {
    sections
        .iter()
        .filter(|section| section.status == SectionStatus::Done)
        .count()
}

pub fn word_total(sections: &[Section]) -> u32 {
    sections.iter().filter_map(|section| section.words).sum()
}

/// The read sources a section cites, in the order the section lists them.
pub fn cited_read_sources<'a>(sources: &'a [Source], section: &Section) -> Vec<&'a Source> {
    section
        .cite_ids
        .iter()
        .filter_map(|id| {
            sources
                .iter()
                .find(|source| source.id == *id && source.status == SourceStatus::Read)
        })
        .collect()
}

/// Distinct read sources cited by any section.
pub fn citation_count(sources: &[Source], sections: &[Section]) -> usize {
    let mut cited: Vec<&str> = Vec::new();
    for section in sections {
        for source in cited_read_sources(sources, section) {
            if !cited.contains(&source.id.as_str()) {
                cited.push(source.id.as_str());
            }
        }
    }
    cited.len()
}

pub fn reading_index(sources: &[Source]) -> Option<usize> {
    sources
        .iter()
        .position(|source| source.status == SourceStatus::Reading)
}

pub fn writing_index(sections: &[Section]) -> Option<usize> {
    sections
        .iter()
        .position(|section| section.status == SectionStatus::Writing)
}

/// Where the first focus stop of the source list starts: the reading source, else the first.
pub fn initial_focus(sources: &[Source]) -> usize {
    reading_index(sources).unwrap_or(0)
}

/// `(source, section)` indices the connector joins. Only a running run draws one, from the
/// first reading source to the first section that is not done. Skipped sources never qualify.
pub fn connector_target(
    sources: &[Source],
    sections: &[Section],
    status: RunStatus,
) -> Option<(usize, usize)> {
    if status != RunStatus::Running {
        return None;
    }
    let from = reading_index(sources)?;
    let to = sections
        .iter()
        .position(|section| section.status != SectionStatus::Done)?;
    Some((from, to))
}

pub fn activity_word(status: RunStatus, sources: &[Source], sections: &[Section]) -> &'static str {
    match status {
        RunStatus::Done => "Done",
        RunStatus::Stopped => "Stopped",
        RunStatus::Running if reading_index(sources).is_some() => "Reading",
        RunStatus::Running if writing_index(sections).is_some() => "Writing",
        RunStatus::Running => "Working",
    }
}

/// The polite live-region text. It changes only at transitions: a new source being read,
/// a new section being written, or the run ending. Counts never appear here.
pub fn transition_text(status: RunStatus, sources: &[Source], sections: &[Section]) -> String {
    match status {
        RunStatus::Done => format!(
            "Report complete, {} sections written.",
            sections_written(sections)
        ),
        RunStatus::Stopped => "Research stopped.".to_string(),
        RunStatus::Running => {
            if let Some(index) = reading_index(sources) {
                format!("Reading {}.", sources[index].title)
            } else if let Some(index) = writing_index(sections) {
                format!("Writing {}.", sections[index].title)
            } else {
                String::new()
            }
        }
    }
}

pub fn source_status_word(status: SourceStatus) -> &'static str {
    match status {
        SourceStatus::Queued => "queued",
        SourceStatus::Reading => "reading",
        SourceStatus::Read => "read",
        SourceStatus::Skipped => "skipped",
    }
}

pub fn section_status_word(status: SectionStatus) -> &'static str {
    match status {
        SectionStatus::Queued => "queued",
        SectionStatus::Writing => "writing",
        SectionStatus::Done => "done",
    }
}

/// The accessible name of a source option: title, domain and read state in words.
pub fn source_option_label(source: &Source) -> String {
    format!(
        "{}, {}, {}",
        source.title,
        source.domain,
        source_status_word(source.status)
    )
}

pub fn section_label(number: usize, section: &Section) -> String {
    format!(
        "Section {number}: {}, {}",
        section.title,
        section_status_word(section.status)
    )
}

pub fn footer_state(status: RunStatus, elapsed_seconds: u64) -> String {
    match status {
        RunStatus::Running => clock_label(elapsed_seconds),
        RunStatus::Done => "Ready".to_string(),
        RunStatus::Stopped => "Stopped".to_string(),
    }
}

/// Keyboard moves inside the source list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListMove {
    Previous,
    Next,
    First,
    Last,
}

/// The source index a move lands on; `None` for an empty list. Previous and Next stop at the ends.
pub fn list_target(current: usize, len: usize, step: ListMove) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let current = current.min(len - 1);
    Some(match step {
        ListMove::Previous => current.saturating_sub(1),
        ListMove::Next => (current + 1).min(len - 1),
        ListMove::First => 0,
        ListMove::Last => len - 1,
    })
}

/// Deterministic identity slot, 1 to 6, picked from the agent id.
pub fn mark_slot(id: &str) -> usize {
    1 + id.bytes().fold(0usize, |acc, byte| {
        acc.wrapping_mul(31).wrapping_add(byte as usize)
    }) % 6
}

fn tile_letter(title: &str) -> char {
    title
        .chars()
        .find(|c| c.is_alphanumeric())
        .map_or('?', |c| c.to_uppercase().next().unwrap_or(c))
}

fn agent_letter(name: &str) -> char {
    name.chars()
        .find(|c| c.is_alphanumeric())
        .map_or('?', |c| c.to_uppercase().next().unwrap_or(c))
}

/// Connector ends in board-relative CSS pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geom {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

/// A path that bends twice: out of the source, across at the midpoint, into the section.
pub fn connector_path(geom: Geom) -> String {
    let mid = (geom.x1 + geom.x2) / 2.0;
    format!(
        "M {} {} H {} V {} H {}",
        geom.x1, geom.y1, mid, geom.y2, geom.x2
    )
}

/// What the browser measured: whether more rows lie below, whether motion is allowed, and
/// the connector ends when both apply.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Measure {
    pub more_below: bool,
    pub motion: bool,
    pub geom: Option<Geom>,
}

#[cfg(target_arch = "wasm32")]
fn prefers_motion() -> bool {
    web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_none_or(|query| !query.matches())
}

/// Measures the board in the browser. `None` when there is no document to measure.
#[cfg(target_arch = "wasm32")]
fn measure_board(root_id: &str, list_id: &str, from_id: &str, to_id: &str) -> Option<Measure> {
    let document = web_sys::window()?.document()?;
    let (Some(root), Some(list)) = (
        document.get_element_by_id(root_id),
        document.get_element_by_id(list_id),
    ) else {
        return Some(Measure::default());
    };
    let motion = prefers_motion();
    let more_below = list.scroll_height() > list.client_height() + list.scroll_top() + 4;
    let geom = match (
        motion,
        document.get_element_by_id(from_id),
        document.get_element_by_id(to_id),
    ) {
        (true, Some(from), Some(to)) => {
            let origin = root.get_bounding_client_rect();
            let p = from.get_bounding_client_rect();
            let q = to.get_bounding_client_rect();
            Some(Geom {
                x1: p.right() - origin.left(),
                y1: p.top() + p.height() / 2.0 - origin.top(),
                x2: q.left() - origin.left(),
                y2: q.top() + q.height() / 2.0 - origin.top(),
            })
        }
        _ => None,
    };
    Some(Measure {
        more_below,
        motion,
        geom,
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn measure_board(root_id: &str, list_id: &str, from_id: &str, to_id: &str) -> Option<Measure> {
    let _ = (root_id, list_id, from_id, to_id);
    None
}

#[cfg(target_arch = "wasm32")]
fn scroll_row_into_view(id: &str) {
    let Some(element) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(id))
    else {
        return;
    };
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_block(web_sys::ScrollLogicalPosition::Nearest);
    options.set_behavior(if prefers_motion() {
        web_sys::ScrollBehavior::Smooth
    } else {
        web_sys::ScrollBehavior::Auto
    });
    element.scroll_into_view_with_scroll_into_view_options(&options);
}

#[cfg(not(target_arch = "wasm32"))]
fn scroll_row_into_view(id: &str) {
    let _ = id;
}

fn bump(mut counter: Signal<u64>) {
    let next = counter() + 1;
    counter.set(next);
}

/// A research run as a source list beside the report it writes, with a connector from the
/// source being read to the section it feeds.
#[component]
pub fn ResearchRunBoard(
    question: String,
    sources: Vec<Source>,
    sections: Vec<Section>,
    agent: AgentInfo,
    elapsed_seconds: u64,
    #[props(default)] status: RunStatus,
    #[props(default)] on_stop: Option<EventHandler<()>>,
    #[props(default)] on_deeper: Option<EventHandler<String>>,
    #[props(default)] on_open: Option<EventHandler<()>>,
    #[props(default = 4)] min_rows: u32,
    #[props(default, into)] root_hook: String,
) -> Element {
    let base = use_hook(|| format!("kit-rrb-{}", next_id()));
    let mut expanded = use_signal(|| None::<String>);
    let mut roving = use_signal(|| initial_focus(&sources));
    let layout = use_signal(|| 0_u64);
    let mut measure = use_signal(|| Measure {
        motion: true,
        ..Measure::default()
    });
    let mut announce = use_signal(String::new);

    let running = status == RunStatus::Running;
    let total = sections.len();
    let done = sections_written(&sections);
    let pct = (done * 100).checked_div(total).unwrap_or(0);
    let words = word_total(&sections);
    let cites = citation_count(&sources, &sections);
    let activity = activity_word(status, &sources, &sections);
    let target = connector_target(&sources, &sections, status);
    let reading = reading_index(&sources);
    let transition = transition_text(status, &sources, &sections);
    let footer_text = footer_state(status, elapsed_seconds);

    let root_id = format!("{base}-root");
    let list_id = format!("{base}-list");
    let peek_id = format!("{base}-peek");
    let option_ids: Vec<String> = (0..sources.len())
        .map(|i| format!("{base}-opt-{i}"))
        .collect();
    let section_dom: Vec<String> = (0..total).map(|i| format!("{base}-sec-{i}")).collect();
    let source_ids: Vec<String> = sources.iter().map(|s| s.id.clone()).collect();
    let from_id = target
        .map(|(from, _)| option_ids[from].clone())
        .unwrap_or_default();
    let to_id = target
        .map(|(_, to)| section_dom[to].clone())
        .unwrap_or_default();
    let reading_id = reading.map(|i| option_ids[i].clone()).unwrap_or_default();
    let content_key = format!(
        "{reading_id}|{to_id}|{status:?}|{}|{total}|{done}|{}",
        sources.len(),
        expanded().unwrap_or_default()
    );

    let root_cls = class_list("kit-rrb", &root_hook);
    let state_attr = match status {
        RunStatus::Running => "running",
        RunStatus::Done => "done",
        RunStatus::Stopped => "stopped",
    };
    let agent_slot = mark_slot(&agent.id);
    let agent_mark = agent_letter(&agent.name).to_string();
    let region_label = format!("Deep research: {question}");
    let progress_text = format!("{done} of {total} sections written");
    let more_attr = if measure().more_below {
        "true"
    } else {
        "false"
    };
    let running_attr = if running { "true" } else { "false" };

    let observe_id = root_id.clone();
    use_effect(move || {
        let id = observe_id.clone();
        let counter = layout;
        spawn(async move {
            each_resize(&id, move || bump(counter)).await;
        });
    });

    let (r, l, f, t) = (
        root_id.clone(),
        list_id.clone(),
        from_id.clone(),
        to_id.clone(),
    );
    let layout_now = layout();
    use_effect(use_reactive(
        (&r, &l, &f, &t, &layout_now, &content_key),
        move |(root, list, from, to, _, _)| {
            if let Some(next) = measure_board(&root, &list, &from, &to) {
                measure.set(next);
            }
        },
    ));

    use_effect(use_reactive((&reading_id,), move |(id,)| {
        if !id.is_empty() {
            scroll_row_into_view(&id);
        }
    }));

    use_effect(use_reactive((&transition,), move |(next,)| {
        announce.set(next);
    }));

    let kb_ids = option_ids.clone();
    let kb_src = source_ids.clone();
    let peek_source = expanded().and_then(|open| {
        sources
            .iter()
            .enumerate()
            .find(|(_, source)| source.id == open)
            .map(|(index, source)| (index, source.clone()))
    });
    let peek_feeds: Vec<String> = peek_source
        .as_ref()
        .map(|(_, source)| {
            sections
                .iter()
                .filter(|section| source.section_ids.contains(&section.id))
                .map(|section| section.title.clone())
                .collect()
        })
        .unwrap_or_default();
    let peek_feeds_text = peek_feeds.join(", ");

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            id: "{root_id}",
            class: "{root_cls}",
            role: "region",
            "aria-label": "{region_label}",
            "data-state": state_attr,
            style: "--kit-rrb-rows: {min_rows};",
            header { class: "kit-rrb__head",
                span { class: "kit-rrb__agent-mark is-id-{agent_slot}", "aria-hidden": "true", "{agent_mark}" }
                span { class: "kit-rrb__agent-name", "{agent.name}" }
                if let Some(model) = agent.model.clone() {
                    span { class: "kit-rrb__tag",
                        if let Some(logo) = agent.logo.clone() {
                            img { src: "{logo}", alt: "" }
                        }
                        "{model}"
                    }
                }
                span { class: "kit-rrb__activity", "data-running": running_attr, "{activity}" }
            }
            div { class: "kit-rrb__cols",
                div { class: "kit-rrb__sources",
                    ul {
                        id: "{list_id}",
                        class: "kit-rrb__list",
                        role: "listbox",
                        "aria-label": "Sources",
                        "data-more": more_attr,
                        onscroll: move |_| bump(layout),
                        onkeydown: move |event: KeyboardEvent| {
                            let key = event.key();
                            let current = roving();
                            let step = match key {
                                Key::ArrowUp => Some(ListMove::Previous),
                                Key::ArrowDown => Some(ListMove::Next),
                                Key::Home => Some(ListMove::First),
                                Key::End => Some(ListMove::Last),
                                _ => None,
                            };
                            if let Some(step) = step {
                                event.prevent_default();
                                if let Some(next) = list_target(current, kb_ids.len(), step) {
                                    roving.set(next);
                                    expanded.set(kb_src.get(next).cloned());
                                    focus_id(&kb_ids[next]);
                                }
                                return;
                            }
                            let space = matches!(&key, Key::Character(c) if c.as_str() == " ");
                            if key == Key::Enter || space {
                                event.prevent_default();
                                if let Some(id) = kb_src.get(current) {
                                    expanded.set(Some(id.clone()));
                                }
                            } else if key == Key::Escape && expanded().is_some() {
                                event.prevent_default();
                                expanded.set(None);
                                if let Some(id) = kb_ids.get(current) {
                                    focus_id(id);
                                }
                            }
                        },
                        for (index, source) in sources.iter().enumerate() {
                            {
                                let option_id = option_ids[index].clone();
                                let label = source_option_label(source);
                                let selected = expanded().as_deref() == Some(source.id.as_str());
                                let selected_attr = if selected { "true" } else { "false" };
                                let status_word = source_status_word(source.status);
                                let tab_stop = if roving() == index { "0" } else { "-1" };
                                let click_id = source.id.clone();
                                let tile_style = source
                                    .color
                                    .as_deref()
                                    .map(|c| format!("--kit-rrb-tile: {c};"))
                                    .unwrap_or_default();
                                let tile_class = if source.full && source.logo.is_some() {
                                    "kit-rrb__tile is-full"
                                } else {
                                    "kit-rrb__tile"
                                };
                                let letter = tile_letter(&source.title).to_string();
                                let logo = source.logo.clone();
                                let domain = source.domain.clone();
                                let title = source.title.clone();
                                let row_key = option_id.clone();
                                rsx! {
                                    li {
                                        key: "{row_key}",
                                        id: "{option_id}",
                                        class: "kit-rrb__src",
                                        role: "option",
                                        "aria-selected": selected_attr,
                                        "aria-label": "{label}",
                                        tabindex: tab_stop,
                                        "data-status": status_word,
                                        onclick: move |_| {
                                            roving.set(index);
                                            let next = if expanded().as_deref() == Some(click_id.as_str()) {
                                                None
                                            } else {
                                                Some(click_id.clone())
                                            };
                                            expanded.set(next);
                                        },
                                        div { class: tile_class, style: "{tile_style}", "aria-hidden": "true",
                                            if let Some(logo) = logo {
                                                img { class: "kit-rrb__logo", src: "{logo}", alt: "" }
                                            } else {
                                                span { "{letter}" }
                                            }
                                        }
                                        span { class: "kit-rrb__src-text", "aria-hidden": "true",
                                            span { class: "kit-rrb__src-title", "{title}" }
                                            span { class: "kit-rrb__src-domain", "{domain}" }
                                        }
                                        {
                                            match source.status {
                                                SourceStatus::Reading if running => rsx! {
                                                    span { class: "kit-rrb__live", "aria-hidden": "true" }
                                                },
                                                SourceStatus::Read => rsx! {
                                                    span { class: "kit-rrb__check", "aria-hidden": "true" }
                                                },
                                                SourceStatus::Skipped => rsx! {
                                                    span { class: "kit-rrb__skip", "aria-hidden": "true" }
                                                },
                                                _ => rsx! {},
                                            }
                                        }
                                        span { class: "kit-rrb__state", "aria-hidden": "true", "{status_word}" }
                                    }
                                }
                            }
                        }
                    }
                    if sources.is_empty() {
                        p { class: "kit-rrb__empty", "No sources yet." }
                    }
                    if let Some((_, source)) = peek_source {
                        div { id: "{peek_id}", class: "kit-rrb__peek", role: "group", "aria-label": "Source details",
                            span { class: "kit-rrb__peek-title", "{source.title}" }
                            span { class: "kit-rrb__peek-meta", "{source.domain}" }
                            if let Some(mark) = source.mark.clone() {
                                span { class: "kit-rrb__peek-mark", "{mark}" }
                            }
                            if let Some(quote) = source.quote.clone() {
                                blockquote { class: "kit-rrb__quote", "{quote}" }
                            }
                            if !peek_feeds_text.is_empty() {
                                p { class: "kit-rrb__feeds", "Feeds: {peek_feeds_text}" }
                            }
                        }
                    }
                }
                div { class: "kit-rrb__report",
                    ol { class: "kit-rrb__sections",
                        for (index, section) in sections.iter().enumerate() {
                            {
                                let number = index + 1;
                                let dom_id = section_dom[index].clone();
                                let label = section_label(number, section);
                                let word = section_status_word(section.status);
                                let is_done = section.status == SectionStatus::Done;
                                let mark_kind = match section.status {
                                    SectionStatus::Done => "is-done",
                                    SectionStatus::Writing if running => "is-writing",
                                    SectionStatus::Writing => "is-paused",
                                    SectionStatus::Queued => "is-queued",
                                };
                                let card_key = dom_id.clone();
                                let mark_class = format!("kit-rrb__mark {mark_kind}");
                                let title = section.title.clone();
                                let summary = section.summary.clone();
                                let waiting = section.status == SectionStatus::Queued;
                                let words_key = section.words.unwrap_or(0).to_string();
                                let words_text = section.words.map(|w| format!("{w} words")).unwrap_or_default();
                                let cited_count = cited_read_sources(&sources, section).len();
                                let cite_nodes: Vec<Element> = cited_read_sources(&sources, section)
                                    .into_iter()
                                    .map(|source| {
                                        let key = format!("{dom_id}-cite-{}", source.id);
                                        let letter = tile_letter(&source.title).to_string();
                                        let logo = source.logo.clone();
                                        rsx! {
                                            span { key: "{key}", class: "kit-rrb__cite-logo", "aria-hidden": "true",
                                                if let Some(logo) = logo {
                                                    img { src: "{logo}", alt: "" }
                                                } else {
                                                    "{letter}"
                                                }
                                            }
                                        }
                                    })
                                    .collect();
                                let deeper_tag = section.deeper && !is_done;
                                let deeper_handler = on_deeper.clone().filter(|_| !is_done);
                                let deeper_id = section.id.clone();
                                let deeper_label = format!("Dig deeper into {}", section.title);
                                rsx! {
                                    li { key: "{card_key}", class: "kit-rrb__item",
                                        article {
                                            id: "{dom_id}",
                                            class: "kit-rrb__sec",
                                            "data-status": word,
                                            "aria-label": "{label}",
                                            div { class: "kit-rrb__sec-head",
                                                span { class: "{mark_class}", "aria-hidden": "true" }
                                                span { class: "kit-rrb__num", "aria-hidden": "true", "{number}" }
                                                h3 { class: "kit-rrb__sec-title", "{title}" }
                                                span { class: "kit-rrb__state", "{word}" }
                                            }
                                            if waiting {
                                                p { class: "kit-rrb__waiting", "Waiting to be written." }
                                            } else if let Some(text) = summary {
                                                p { class: "kit-rrb__summary", "{text}" }
                                            }
                                            div { class: "kit-rrb__sec-meta",
                                                if section.words.is_some() {
                                                    span { key: "{words_key}", class: "kit-rrb__words kit-rrb__roll", "{words_text}" }
                                                }
                                                if cited_count > 0 {
                                                    span { class: "kit-rrb__cites",
                                                        span { class: "kit-rrb__cite-count", "{cited_count} cited" }
                                                        for node in cite_nodes {
                                                            {node}
                                                        }
                                                    }
                                                }
                                                if deeper_tag {
                                                    span { class: "kit-rrb__tag-deeper", "Dig deeper" }
                                                }
                                                if let Some(handler) = deeper_handler {
                                                    button {
                                                        r#type: "button",
                                                        class: "kit-rrb__deeper",
                                                        "aria-label": "{deeper_label}",
                                                        onclick: move |_| handler.call(deeper_id.clone()),
                                                        "Dig deeper"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if sections.is_empty() {
                        p { class: "kit-rrb__empty", "Waiting for the first section." }
                    }
                }
                if let Some((from_i, to_i)) = target {
                    if measure().motion {
                        svg {
                            class: "kit-rrb__connector",
                            "aria-hidden": "true",
                            "data-from": "{from_i}",
                            "data-to": "{to_i}",
                            path {
                                class: "kit-rrb__path",
                                d: "{measure().geom.map(connector_path).unwrap_or_default()}",
                            }
                        }
                    }
                }
            }
            footer { class: "kit-rrb__foot",
                span { class: "kit-rrb__ring", "aria-hidden": "true", style: "--kit-rrb-pct: {pct};" }
                span { class: "kit-rrb__progress-text", "{progress_text}" }
                span { class: "kit-rrb__stat",
                    span { class: "kit-rrb__icon is-source", "aria-hidden": "true" }
                    span { class: "kit-rrb__stat-num kit-rrb__roll", "{sources.len()}" }
                    span { class: "kit-rrb__label", "sources" }
                }
                span { class: "kit-rrb__stat",
                    span { class: "kit-rrb__icon is-cite", "aria-hidden": "true" }
                    {rsx! { span { key: "{cites}", class: "kit-rrb__stat-num kit-rrb__roll", "{cites}" } }}
                    span { class: "kit-rrb__label", "citations" }
                }
                span { class: "kit-rrb__stat",
                    span { class: "kit-rrb__icon is-words", "aria-hidden": "true" }
                    {rsx! { span { key: "{words}", class: "kit-rrb__stat-num kit-rrb__roll", "{words}" } }}
                    span { class: "kit-rrb__label", "words" }
                }
                span { class: "kit-rrb__clock", "{footer_text}" }
                if running {
                    if let Some(handler) = on_stop {
                        button {
                            r#type: "button",
                            class: "kit-rrb__stop",
                            onclick: move |_| handler.call(()),
                            "Stop"
                        }
                    }
                }
                if status == RunStatus::Done {
                    if let Some(handler) = on_open {
                        button {
                            r#type: "button",
                            class: "kit-rrb__open",
                            onclick: move |_| handler.call(()),
                            "Open report"
                        }
                    }
                }
            }
            p { class: "kit-rrb__sr", role: "status", "aria-live": "polite", "{announce}" }
        }
    }
}
