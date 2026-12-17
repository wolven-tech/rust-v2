use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::components::ranking_bracket::{
    Entrant, RankingBracket, Verdict, champion, resolve_bracket,
};

#[test]
fn bracket_arrows_follow_the_feeds_and_stay_in_range() {
    use rv2_kit::components::ranking_bracket::pair_step;
    let sizes = [4, 2, 1];
    assert_eq!(pair_step(&sizes, (0, 3), &Key::ArrowRight), Some((1, 1)));
    assert_eq!(pair_step(&sizes, (1, 1), &Key::ArrowLeft), Some((0, 2)));
    assert_eq!(pair_step(&sizes, (2, 0), &Key::ArrowLeft), Some((1, 0)));
    assert_eq!(pair_step(&sizes, (2, 0), &Key::ArrowRight), None);
    assert_eq!(pair_step(&sizes, (0, 0), &Key::ArrowUp), None);
    assert_eq!(pair_step(&sizes, (0, 0), &Key::ArrowDown), Some((0, 1)));
    assert_eq!(pair_step(&sizes, (1, 1), &Key::ArrowDown), None);
}

/// The body of one CSS rule, from its selector's opening brace to the closing brace.
fn css_rule<'a>(css: &'a str, selector: &str) -> &'a str {
    let start = css
        .find(&format!("\n{selector} {{"))
        .map(|at| at + 1)
        .unwrap_or_else(|| panic!("{selector} rule exists"));
    let body = &css[start..];
    &body[..body.find('}').expect("rule closes")]
}

/// The pixel value of one declaration inside a rule body.
fn px(rule: &str, property: &str) -> f64 {
    let start = rule
        .find(&format!("{property}: "))
        .unwrap_or_else(|| panic!("{property} declared"))
        + property.len()
        + 2;
    let value = &rule[start..];
    value[..value.find("px").expect("px unit")]
        .trim()
        .parse()
        .expect("numeric px value")
}

#[test]
fn name_and_meta_lines_fit_inside_one_slot_of_a_pairing() {
    let css = include_str!("../../assets/ranking-bracket.css");
    let pair_height = px(css_rule(css, ".kit-rb__pair"), "height");
    let name_line = px(css_rule(css, ".kit-rb__name"), "line-height");
    let meta_line = px(css_rule(css, ".kit-rb__slot-meta"), "line-height");
    let pair_inner = pair_height - 2.0;
    let slot_room = pair_inner / 2.0 - 1.0;
    assert!(
        name_line + meta_line <= slot_room,
        "name {name_line}px + meta {meta_line}px must fit the {slot_room}px slot"
    );
}

fn entrant(id: &str, name: &str) -> Entrant {
    Entrant {
        entrant_id: id.into(),
        entrant_name: name.into(),
        entrant_meta: Some("3 files".into()),
        entrant_text: Some(format!("Output from {name}")),
        ..Default::default()
    }
}

fn eight_entrants() -> Vec<Entrant> {
    [
        ("a", "Dedupe table"),
        ("b", "Outbox"),
        ("c", "Queue retry"),
        ("d", "Token guard"),
        ("e", "Client retry"),
        ("f", "Manual review"),
        ("g", "Saga"),
        ("h", "Lock per order"),
    ]
    .into_iter()
    .map(|(id, name)| entrant(id, name))
    .collect()
}

fn verdict(winner: &str, upper: f64, lower: f64) -> Verdict {
    Verdict {
        winner_id: winner.into(),
        rationale: Some("Smallest change that stops the second charge.".into()),
        scores: Some((upper, lower)),
    }
}

fn quarterfinal_verdicts() -> Vec<(String, Verdict)> {
    vec![
        ("0:0".to_string(), verdict("a", 82.0, 74.0)),
        ("0:1".to_string(), verdict("d", 61.0, 77.0)),
        ("0:2".to_string(), verdict("e", 70.0, 45.0)),
        ("0:3".to_string(), verdict("h", 58.0, 80.0)),
    ]
}

fn in_progress_verdicts() -> Vec<(String, Verdict)> {
    let mut verdicts = quarterfinal_verdicts();
    verdicts.push(("1:0".to_string(), verdict("a", 85.0, 79.0)));
    verdicts
}

fn complete_verdicts() -> Vec<(String, Verdict)> {
    let mut verdicts = in_progress_verdicts();
    verdicts.push(("1:1".to_string(), verdict("h", 71.0, 68.0)));
    verdicts.push(("2:0".to_string(), verdict("a", 90.0, 76.0)));
    verdicts
}

fn in_progress_app() -> Element {
    rsx! {
        RankingBracket {
            entrants: eight_entrants(),
            verdicts: in_progress_verdicts(),
            pairing_in_flight: Some("1:1".to_string()),
            open_pairing: Some("0:1".to_string()),
            judge_label: "Judge model B".to_string(),
            brief: "Stop duplicate charges when a payment is retried.".to_string(),
        }
    }
}

fn complete_app() -> Element {
    rsx! {
        RankingBracket {
            entrants: eight_entrants(),
            verdicts: complete_verdicts(),
            judge_label: "Judge model B".to_string(),
            on_adopt: move |_: Entrant| {},
        }
    }
}

fn complete_without_adopt_app() -> Element {
    rsx! {
        RankingBracket {
            entrants: eight_entrants(),
            verdicts: complete_verdicts(),
        }
    }
}

#[test]
fn in_progress_bracket_has_no_winner_beyond_its_last_settled_pairing() {
    let rounds = resolve_bracket(&eight_entrants(), &in_progress_verdicts());
    assert_eq!(champion(&rounds), None);
    assert_eq!(rounds[1][0].winner.as_deref(), Some("a"));
    assert_eq!(rounds[1][1].winner, None);
    assert_eq!(rounds[2][0].winner, None);
}

#[test]
fn complete_bracket_shows_a_trophy_and_the_adopt_action_for_the_final_winner() {
    let html = render(complete_app);
    assert!(html.contains("kit-rb__trophy"), "{html}");
    assert!(html.contains("Winner Dedupe table"), "{html}");
    assert!(html.contains("Use Dedupe table"), "{html}");
}

#[test]
fn complete_bracket_without_an_adopt_handler_renders_no_adopt_action() {
    let html = render(complete_without_adopt_app);
    assert!(html.contains("kit-rb__trophy"), "{html}");
    assert!(!html.contains("kit-rb__adopt"), "{html}");
}

#[test]
fn open_detail_shows_both_answers_with_scores_and_rationale_in_order() {
    let html = render(in_progress_app);
    let detail_at = html.find("kit-rb__detail").expect("detail panel");
    let detail = &html[detail_at..];
    assert_eq!(detail.matches("kit-rb__answer\"").count(), 2, "{html}");
    let upper_at = detail.find("Score 61").expect("upper score");
    let lower_at = detail.find("Score 77").expect("lower score");
    assert!(upper_at < lower_at, "{html}");
    assert!(
        detail.contains("Smallest change that stops the second charge."),
        "{html}"
    );
}

#[test]
fn pairing_label_names_its_round_entrants_and_winner() {
    let html = render(complete_app);
    assert!(
        html.contains(
            "aria-label=\"Quarterfinal, Dedupe table against Outbox, winner Dedupe table\""
        ),
        "{html}"
    );
}

#[test]
fn judged_pairing_is_named_as_being_judged_and_the_status_names_it() {
    let html = render(in_progress_app);
    assert!(
        html.contains(
            "aria-label=\"Semifinal, Client retry against Lock per order, being judged\""
        ),
        "{html}"
    );
    assert!(
        html.contains("Judging Client retry against Lock per order"),
        "{html}"
    );
    assert!(!html.contains("kit-rb__adopt"), "{html}");
}
