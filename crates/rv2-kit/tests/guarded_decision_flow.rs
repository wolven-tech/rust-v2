use dioxus::prelude::*;
use rv2_kit::components::guarded_decision_flow::{
    Check, Decision, DecisionModel, EventField, GuardedDecisionFlow, LoopAction, LoopEvent,
    LoopRule, ModelDetail, OptionScore, ReviewDest, Route, automatic_count, checks,
    clamp_threshold, format_count, outcome_hits, route, step_threshold, validate_events,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn count(html: &str, needle: &str) -> usize {
    html.matches(needle).count()
}

fn field(label: &str, value: &str) -> EventField {
    EventField {
        label: label.into(),
        value: value.into(),
    }
}

fn option(id: &str, label: &str, score: f64) -> OptionScore {
    OptionScore {
        id: id.into(),
        label: label.into(),
        score,
    }
}

fn event(
    id: &str,
    title: &str,
    fields: Vec<EventField>,
    choice: &str,
    scores: Vec<OptionScore>,
) -> LoopEvent {
    LoopEvent {
        id: id.into(),
        title: title.into(),
        text: None,
        source: None,
        fields,
        decision: Decision {
            choice: choice.into(),
            scores,
        },
        outcome: None,
    }
}

fn amount(event: &LoopEvent) -> f64 {
    event
        .fields
        .iter()
        .find(|f| f.label == "Amount")
        .and_then(|f| f.value.parse().ok())
        .unwrap_or(f64::INFINITY)
}

fn refunds(event: &LoopEvent) -> u32 {
    event
        .fields
        .iter()
        .find(|f| f.label == "Refunds")
        .and_then(|f| f.value.parse().ok())
        .unwrap_or(0)
}

fn amount_within_limit(event: &LoopEvent) -> bool {
    amount(event) <= 50.0
}

fn amount_operands(event: &LoopEvent) -> Vec<EventField> {
    vec![field("Amount", &format!("{}", amount(event)))]
}

fn refunds_below_two(event: &LoopEvent) -> bool {
    refunds(event) < 2
}

fn refunds_operands(event: &LoopEvent) -> Vec<EventField> {
    vec![field("Refunds", &refunds(event).to_string())]
}

fn rules() -> Vec<LoopRule> {
    vec![
        LoopRule {
            id: "limit".into(),
            code: "amount at most 50".into(),
            why: Some("Larger credits need a finance sign-off.".into()),
            test: amount_within_limit,
            operands: amount_operands,
        },
        LoopRule {
            id: "refunds".into(),
            code: "refunds issued below 2".into(),
            why: None,
            test: refunds_below_two,
            operands: refunds_operands,
        },
    ]
}

fn actions() -> Vec<LoopAction> {
    vec![
        LoopAction {
            id: "credit-account".into(),
            label: "Credit account".into(),
            via: Some("Billing ledger".into()),
            logo: None,
            count: Some(41),
        },
        LoopAction {
            id: "help-article".into(),
            label: "Send help article".into(),
            via: Some("Help centre".into()),
            logo: None,
            count: Some(128),
        },
        LoopAction {
            id: "open-bug-report".into(),
            label: "Open bug report".into(),
            via: Some("Issue tracker".into()),
            logo: None,
            count: Some(17),
        },
    ]
}

fn review() -> Option<ReviewDest> {
    Some(ReviewDest {
        label: "Finance review".into(),
        via: Some("Support team".into()),
        count: Some(23),
    })
}

fn model() -> DecisionModel {
    DecisionModel {
        id: "triage-b".into(),
        name: "Triage model".into(),
        subtitle: Some("Model B".into()),
        details: vec![
            ModelDetail {
                label: "Version".into(),
                value: "2026.11".into(),
                icon: None,
            },
            ModelDetail {
                label: "Calibration window".into(),
                value: "30 days".into(),
                icon: None,
            },
        ],
    }
}

fn dispute(
    id: &str,
    title: &str,
    amount: &str,
    refunds_issued: &str,
    choice: &str,
    scores: Vec<OptionScore>,
) -> LoopEvent {
    event(
        id,
        title,
        vec![field("Amount", amount), field("Refunds", refunds_issued)],
        choice,
        scores,
    )
}

fn first_event() -> LoopEvent {
    let mut e = event(
        "d-101",
        "Duplicate charge on my subscription",
        vec![field("Amount", "49"), field("Plan", "Team")],
        "credit-account",
        vec![
            option("credit-account", "Credit refund", 0.94),
            option("help-article", "Send help article", 0.11),
            option("open-bug-report", "Bug report", 0.07),
        ],
    );
    e.source = Some("Support inbox".into());
    e
}

fn events() -> Vec<LoopEvent> {
    let mut second = dispute(
        "d-102",
        "Charged after cancelling",
        "120",
        "0",
        "credit-account",
        vec![
            option("credit-account", "Credit refund", 0.71),
            option("review", "Ask a person", 0.22),
            option("help-article", "Send help article", 0.07),
        ],
    );
    second.outcome = Some("Credit account".into());
    vec![
        first_event(),
        second,
        dispute(
            "d-103",
            "How do I download past invoices",
            "0",
            "0",
            "help-article",
            vec![
                option("help-article", "Send help article", 0.96),
                option("credit-account", "Credit refund", 0.03),
                option("open-bug-report", "Bug report", 0.01),
            ],
        ),
        dispute(
            "d-104",
            "Refund for a removed team seat",
            "240",
            "0",
            "credit-account",
            vec![
                option("credit-account", "Credit refund", 0.90),
                option("help-article", "Send help article", 0.06),
                option("open-bug-report", "Bug report", 0.04),
            ],
        ),
        dispute(
            "d-105",
            "Card charged twice, third time",
            "49",
            "2",
            "credit-account",
            vec![
                option("credit-account", "Credit refund", 0.93),
                option("help-article", "Send help article", 0.05),
                option("open-bug-report", "Bug report", 0.02),
            ],
        ),
        dispute(
            "d-106",
            "Tax region shown wrong on invoice",
            "36",
            "0",
            "open-bug-report",
            vec![
                option("open-bug-report", "Bug report", 0.88),
                option("help-article", "Send help article", 0.09),
                option("credit-account", "Credit refund", 0.03),
            ],
        ),
    ]
}

fn flow(events: Vec<LoopEvent>, auto_play: bool, threshold: Option<f64>) -> Element {
    rsx! {
        GuardedDecisionFlow {
            events: events,
            actions: actions(),
            rules: rules(),
            model: model(),
            review: review(),
            threshold: threshold,
            auto_play: auto_play,
        }
    }
}

fn at_rest() -> Element {
    flow(events(), true, None)
}

fn empty() -> Element {
    flow(Vec::new(), true, None)
}

fn single() -> Element {
    flow(vec![first_event()], true, None)
}

fn paused() -> Element {
    flow(events(), false, None)
}

fn threshold_at_top() -> Element {
    flow(events(), true, Some(0.95))
}

fn invalid() -> Element {
    let bad = event(
        "d-999",
        "Unscored choice",
        vec![field("Amount", "10")],
        "refund-later",
        vec![option("credit-account", "Credit refund", 0.9)],
    );
    flow(vec![bad], true, None)
}

#[test]
fn four_stations_render_in_reading_order() {
    let html = render(at_rest);
    let input = html.find("aria-label=\"Input\"").expect("input station");
    let model = html.find("aria-label=\"Model\"").expect("model station");
    let rules = html.find("aria-label=\"Rules\"").expect("rules station");
    let actions = html
        .find("aria-label=\"Actions\"")
        .expect("actions station");
    assert!(input < model && model < rules && rules < actions);
}

#[test]
fn pager_reads_one_of_six_at_rest_and_is_announced_as_n_of_m() {
    let html = render(at_rest);
    assert!(html.contains("1 / 6"));
    assert!(html.contains("1 of 6"));
    assert!(html.contains("aria-label=\"Previous event\""));
    assert!(html.contains("aria-label=\"Next event\""));
}

#[test]
fn credit_account_row_is_last_decision_with_count_one_above_rest() {
    let html = render(at_rest);
    assert_eq!(count(&html, "data-marked=\"true\""), 1);
    assert_eq!(count(&html, "Last decision"), 1);
    assert!(html.contains(">42<"));
    assert!(!html.contains(">41<"));
}

#[test]
fn review_row_is_unmarked_and_keeps_its_resting_count() {
    let html = render(at_rest);
    assert!(html.contains("Finance review"));
    assert!(html.contains(">23<"));
    assert!(html.contains("Acts alone on 3 of 6 events"));
}

#[test]
fn three_rules_hold_at_rest_and_consequence_reads_then_and_else() {
    let html = render(at_rest);
    assert_eq!(count(&html, "data-state=\"holds\""), 3);
    assert_eq!(count(&html, "data-state=\"fails\""), 0);
    assert!(html.contains("Holds"));
    assert!(html.contains("kit-gdf__kw\">then<"));
    assert!(html.contains("kit-gdf__kw\">else<"));
    assert!(html.contains("Credit account"));
    assert!(html.contains("Finance review"));
}

#[test]
fn score_bars_name_each_option_and_score() {
    let html = render(at_rest);
    assert!(html.contains("Credit refund 0.94"));
    assert!(html.contains("Send help article 0.11"));
    assert!(html.contains("Bug report 0.07"));
    assert_eq!(count(&html, "data-chosen=\"true\""), 1);
}

#[test]
fn no_info_card_is_open_at_rest() {
    let html = render(at_rest);
    assert!(!html.contains("class=\"kit-gdf__card\""));
    assert!(html.contains("aria-expanded=\"false\""));
}

#[test]
fn threshold_controls_are_named_and_show_the_default() {
    let html = render(at_rest);
    assert!(html.contains("aria-label=\"Lower the threshold\""));
    assert!(html.contains("aria-label=\"Raise the threshold\""));
    assert!(html.contains(">0.85<"));
    assert!(html.contains("Acts alone at 0.85 to 1.00"));
}

#[test]
fn raise_control_reports_disabled_at_the_top_of_the_range_and_stays_rendered() {
    let html = render(threshold_at_top);
    let at = html
        .find("aria-label=\"Raise the threshold\"")
        .expect("raise control rendered");
    assert!(html[at..at + 120].contains("aria-disabled=\"true\""));
    assert!(html.contains(">0.95<"));
}

#[test]
fn autoplay_on_shows_pause_control_pressed_and_paused_shows_play() {
    let running = render(at_rest);
    assert!(running.contains("Pause"));
    assert!(running.contains("aria-pressed=\"true\""));
    let stopped = render(paused);
    assert!(stopped.contains("Play"));
    assert!(stopped.contains("aria-pressed=\"false\""));
}

#[test]
fn single_event_hides_the_pager() {
    let html = render(single);
    assert!(!html.contains("kit-gdf__pager"));
    assert!(!html.contains("Next event"));
}

#[test]
fn empty_events_show_structure_with_zero_counts_and_no_decision() {
    let html = render(empty);
    assert!(html.contains("No events to decide yet."));
    assert!(html.contains("No decision"));
    assert!(!html.contains("kit-gdf__pager"));
    assert!(html.contains("aria-label=\"Rules, in order\""));
    assert!(html.contains("Acts alone on 0 of 0 events"));
    assert!(!html.contains("data-marked=\"true\""));
}

#[test]
fn undecodable_decision_is_rejected_with_a_message_and_no_flow() {
    let html = render(invalid);
    assert!(html.contains("role=\"alert\""));
    assert!(html.contains("is not among the scored options"));
    assert!(!html.contains("kit-gdf__stations"));
}

#[test]
fn credit_account_at_085_routes_to_the_action_when_all_rules_hold() {
    let e = first_event();
    assert_eq!(
        route(&e, 0.85, &rules()),
        Route::Action("credit-account".into())
    );
}

#[test]
fn lowering_threshold_keeps_routing_and_raising_above_score_sends_to_review() {
    let e = first_event();
    assert_eq!(
        route(&e, 0.50, &rules()),
        Route::Action("credit-account".into())
    );
    assert_eq!(route(&e, 0.95, &rules()), Route::Review);
}

#[test]
fn a_failing_rule_routes_to_review_and_later_rules_are_not_checked() {
    let over_limit = dispute(
        "d-200",
        "Large credit",
        "240",
        "0",
        "credit-account",
        vec![
            option("credit-account", "Credit refund", 0.93),
            option("review", "Ask a person", 0.07),
        ],
    );
    assert_eq!(route(&over_limit, 0.85, &rules()), Route::Review);
    assert_eq!(
        checks(&over_limit, 0.85, &rules()),
        vec![Check::Holds, Check::Fails, Check::NotChecked]
    );
}

#[test]
fn choice_review_always_routes_to_review() {
    let e = event(
        "d-300",
        "Unclear",
        vec![field("Amount", "10")],
        "review",
        vec![
            option("review", "Ask a person", 0.9),
            option("help-article", "Help", 0.1),
        ],
    );
    assert_eq!(route(&e, 0.5, &rules()), Route::Review);
    assert_eq!(Route::Review.id(), "review");
}

#[test]
fn threshold_is_clamped_and_steps_by_one_increment() {
    assert_eq!(clamp_threshold(0.10), 0.50);
    assert_eq!(clamp_threshold(0.99), 0.95);
    assert_eq!(step_threshold(0.85, -1), 0.80);
    assert_eq!(step_threshold(0.85, 1), 0.90);
    assert_eq!(step_threshold(0.50, -1), 0.50);
    assert_eq!(step_threshold(0.95, 1), 0.95);
}

#[test]
fn validation_rejects_unscored_choice_non_top_choice_and_out_of_range_scores() {
    let acts = actions();
    let unscored = event(
        "a",
        "A",
        vec![],
        "missing",
        vec![option("credit-account", "C", 0.5)],
    );
    assert!(
        validate_events(&[unscored], &acts)
            .unwrap_err()
            .contains("not among the scored options")
    );

    let not_top = event(
        "b",
        "B",
        vec![],
        "credit-account",
        vec![
            option("credit-account", "C", 0.4),
            option("help-article", "H", 0.6),
        ],
    );
    assert!(
        validate_events(&[not_top], &acts)
            .unwrap_err()
            .contains("not the highest score")
    );

    let out_of_range = event(
        "c",
        "C",
        vec![],
        "credit-account",
        vec![option("credit-account", "C", 1.4)],
    );
    assert!(
        validate_events(&[out_of_range], &acts)
            .unwrap_err()
            .contains("outside 0 to 1")
    );

    let not_action = event("d", "D", vec![], "ghost", vec![option("ghost", "G", 0.9)]);
    assert!(
        validate_events(&[not_action], &acts)
            .unwrap_err()
            .contains("is not an action")
    );

    assert!(validate_events(&events(), &acts).is_ok());
}

#[test]
fn counts_group_thousands_and_abbreviate_above_the_compact_threshold() {
    assert_eq!(format_count(41), "41");
    assert_eq!(format_count(1_234), "1,234");
    assert_eq!(format_count(12_345), "12.3K");
    assert_eq!(format_count(2_500_000), "2.5M");
}

#[test]
fn automatic_path_and_outcome_hits_follow_the_current_threshold() {
    let evs = events();
    let rules = rules();
    assert_eq!(automatic_count(&evs, 0.85, &rules), 3);
    let (hits, recorded) = outcome_hits(&evs, 0.85, &rules, &actions(), "Finance review");
    assert_eq!((hits, recorded), (0, 1));
}

#[test]
fn checks_are_ordered_threshold_first() {
    let e = first_event();
    assert_eq!(
        checks(&e, 0.85, &rules()),
        vec![Check::Holds, Check::Holds, Check::Holds]
    );
}
