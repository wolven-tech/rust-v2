//! Policy rule table checks: the refund decision at rest, the cell notation and hit policies the table evaluates, and
//! the row, status and focus values the component renders from.

use dioxus::prelude::*;
use rv2_kit::components::policy_rule_table::{
    AgentRef, CellView, Check, HitPolicy, InputColumn, OutputCell, OutputColumn, Phase,
    PolicyRuleTable, Request, RowState, Rule, RuleStatus, Tone, Value, check_cell, evaluate_rules,
    matched_ids, row_views, status_line, step_focus,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn inputs() -> Vec<InputColumn> {
    vec![
        InputColumn::new("amount", "Amount").typed("number"),
        InputColumn::new("tier", "Tier").typed("text"),
        InputColumn::new("reason", "Reason").typed("text"),
        InputColumn::new("days", "Days").typed("number"),
    ]
}

fn outputs() -> Vec<OutputColumn> {
    vec![
        OutputColumn::new("decision", "Decision").weighted(1.2),
        OutputColumn::new("next", "Next step"),
    ]
}

fn rules() -> Vec<Rule> {
    vec![
        Rule::new("r1")
            .when("amount", "> 500")
            .then("decision", OutputCell::toned("Review", Tone::Warn))
            .then("next", OutputCell::text("#refunds"))
            .note("Large refunds need a manager"),
        Rule::new("r2")
            .when("amount", "<= 50")
            .when("days", "<= 30")
            .then("decision", OutputCell::toned("Approve", Tone::Ok))
            .then("next", OutputCell::text("Refund"))
            .note("Small and recent"),
        Rule::new("r3")
            .when("amount", "[50..500]")
            .when("tier", "\"Gold\", \"Platinum\"")
            .when("days", "<= 60")
            .then("decision", OutputCell::toned("Approve", Tone::Ok))
            .then("next", OutputCell::text("Refund"))
            .note("Loyal customers"),
        Rule::new("r4")
            .when("reason", "\"Damaged\", \"Lost\"")
            .when("days", "<= 30")
            .then("decision", OutputCell::toned("Approve", Tone::Ok))
            .then("next", OutputCell::text("Refund"))
            .note("Ask for a photo if damaged"),
        Rule::new("r5")
            .when("reason", "\"Changed mind\"")
            .when("days", "> 14")
            .then("decision", OutputCell::toned("Reject", Tone::Bad))
            .then("next", OutputCell::text("Reply"))
            .note("Outside the 14-day window"),
        Rule::new("r6")
            .when("days", "> 60")
            .then("decision", OutputCell::toned("Reject", Tone::Bad))
            .then("next", OutputCell::text("Reply"))
            .note("Too late for a refund"),
        Rule::new("r7")
            .then("decision", OutputCell::toned("Review", Tone::Warn))
            .then("next", OutputCell::text("Ticket"))
            .note("Anything else"),
    ]
}

fn sofia() -> Request {
    Request::new("sofia", "Sofia Marín")
        .source("Intercom")
        .detail("Order #4655")
        .value("amount", 120.0)
        .value("tier", "Basic")
        .value("reason", "Changed mind")
        .value("days", 20.0)
}

fn history() -> Vec<Request> {
    vec![
        Request::new("daniel", "Daniel Okafor")
            .source("Intercom")
            .detail("Order #4611")
            .value("amount", 480.0)
            .value("tier", "Gold")
            .value("reason", "Damaged")
            .value("days", 10.0),
        Request::new("priya", "Priya Raman")
            .source("Email")
            .detail("Order #4602")
            .value("amount", 900.0)
            .value("tier", "Platinum")
            .value("reason", "Lost")
            .value("days", 5.0),
        Request::new("tomas", "Tomás Ruiz")
            .source("Phone")
            .detail("Order #4590")
            .value("amount", 35.0)
            .value("tier", "Basic")
            .value("reason", "Damaged")
            .value("days", 12.0),
        Request::new("ilse", "Ilse Brandt")
            .source("Web form")
            .detail("Order #4577")
            .value("amount", 220.0)
            .value("tier", "Basic")
            .value("reason", "Changed mind")
            .value("days", 40.0),
    ]
}

fn agent() -> Option<AgentRef> {
    Some(AgentRef {
        id: "refund-agent".to_string(),
        name: "Refund agent".to_string(),
    })
}

fn refund_app() -> Element {
    rsx! {
        PolicyRuleTable {
            name: "Refund approval",
            inputs: inputs(),
            outputs: outputs(),
            rules: rules(),
            hit_policy: HitPolicy::First,
            request: sofia(),
            version: Some("v3".to_string()),
            history: history(),
            agent: agent(),
        }
    }
}

fn idle_app() -> Element {
    rsx! {
        PolicyRuleTable {
            name: "Refund approval",
            inputs: inputs(),
            outputs: outputs(),
            rules: rules(),
            request: sofia(),
            checked_on_mount: false,
        }
    }
}

fn empty_app() -> Element {
    rsx! {
        PolicyRuleTable {
            name: "Refund approval",
            inputs: inputs(),
            outputs: outputs(),
            rules: Vec::<Rule>::new(),
            request: sofia(),
        }
    }
}

fn position(html: &str, needle: &str) -> usize {
    html.find(needle)
        .unwrap_or_else(|| panic!("missing {needle}: {html}"))
}

#[test]
fn at_rest_stacks_head_request_table_and_foot_in_order() {
    let html = render(refund_app);
    let head = position(&html, "kit-prt__head");
    let request = position(&html, "kit-prt__request");
    let table = position(&html, "kit-prt__table");
    let foot = position(&html, "kit-prt__foot");
    assert!(head < request && request < table && table < foot, "{html}");
}

#[test]
fn at_rest_head_names_the_decision_rule_count_and_first_policy() {
    let html = render(refund_app);
    for text in [
        "Refund approval",
        "v3",
        "7 rules",
        "data-policy=\"F\"",
        ">First<",
    ] {
        assert!(html.contains(text), "missing {text}: {html}");
    }
    assert!(html.contains("Refund agent"), "{html}");
}

#[test]
fn at_rest_table_has_seven_rule_rows_and_the_catch_all_is_tagged() {
    let html = render(refund_app);
    assert_eq!(html.matches("class=\"kit-prt__row\"").count(), 7, "{html}");
    assert_eq!(html.matches("catch-all").count(), 1, "{html}");
}

#[test]
fn settled_status_names_rule_five_and_later_rules_are_not_evaluated() {
    let html = render(refund_app);
    assert!(html.contains("Settled: rule 5 matched"), "{html}");
    assert_eq!(html.matches("data-state=\"matched\"").count(), 1, "{html}");
    assert_eq!(html.matches("data-state=\"failed\"").count(), 4, "{html}");
    assert_eq!(html.matches("data-state=\"skipped\"").count(), 2, "{html}");
}

#[test]
fn history_faces_sit_in_the_foot_and_the_current_request_is_not_one() {
    let html = render(refund_app);
    assert_eq!(html.matches("class=\"kit-prt__face\"").count(), 4, "{html}");
    assert!(html.contains("Order #4611"), "{html}");
}

#[test]
fn desktop_markup_keeps_the_note_column_and_each_rule_note() {
    let html = render(refund_app);
    assert!(html.contains("kit-prt__note-col"), "{html}");
    assert!(html.contains("Large refunds need a manager"), "{html}");
}

#[test]
fn idle_table_shows_ready_line_and_no_marks() {
    let html = render(idle_app);
    assert!(html.contains("Ready to check Sofia Marín"), "{html}");
    assert_eq!(html.matches("data-state=\"pending\"").count(), 7, "{html}");
    assert!(!html.contains("data-state=\"matched\""), "{html}");
}

#[test]
fn empty_rules_show_the_empty_line_and_still_render_the_request_strip() {
    let html = render(empty_app);
    assert!(html.contains("No rules yet"), "{html}");
    assert!(html.contains("Sofia Marín"), "{html}");
    assert!(html.contains("No rules to check"), "{html}");
}

#[test]
fn cell_notation_matches_the_spec_examples() {
    assert_eq!(check_cell("> 500", Some(&Value::from(120.0))), Check::False);
    assert_eq!(check_cell("> 500", Some(&Value::from(900.0))), Check::True);
    assert_eq!(
        check_cell("[50..500]", Some(&Value::from(50.0))),
        Check::True
    );
    assert_eq!(
        check_cell("[50..500]", Some(&Value::from(500.0))),
        Check::True
    );
    assert_eq!(
        check_cell("[50..500]", Some(&Value::from(500.5))),
        Check::False
    );
    assert_eq!(
        check_cell("(50..500)", Some(&Value::from(50.0))),
        Check::False
    );
    assert_eq!(
        check_cell("\"Gold\", \"Platinum\"", Some(&Value::from("Gold"))),
        Check::True
    );
    assert_eq!(
        check_cell("\"Gold\", \"Platinum\"", Some(&Value::from("Basic"))),
        Check::False
    );
    assert_eq!(
        check_cell("not(\"Basic\")", Some(&Value::from("Gold"))),
        Check::True
    );
    assert_eq!(
        check_cell("not(\"Basic\")", Some(&Value::from("Basic"))),
        Check::False
    );
    assert_eq!(check_cell("-", None), Check::True);
    assert_eq!(check_cell("", Some(&Value::from(1.0))), Check::True);
}

#[test]
fn a_missing_or_unreadable_value_is_unknown_not_a_match() {
    assert_eq!(check_cell("> 500", None), Check::Unknown);
    assert_eq!(check_cell("> 500", Some(&Value::from("x"))), Check::Unknown);
    assert_eq!(check_cell("[oops", Some(&Value::from(1.0))), Check::Unknown);
}

#[test]
fn a_missing_input_id_in_when_is_any() {
    let rule = Rule::new("only-days").when("days", "> 60");
    let evals = evaluate_rules(&inputs(), &[rule], &sofia(), HitPolicy::First);
    assert_eq!(evals[0].cells[0], Some(Check::True));
    assert_eq!(evals[0].cells[1], Some(Check::True));
    assert_eq!(evals[0].cells[3], Some(Check::False));
}

#[test]
fn a_false_cell_stops_its_rule_and_leaves_the_rest_unevaluated() {
    let evals = evaluate_rules(&inputs(), &rules(), &sofia(), HitPolicy::First);
    assert_eq!(evals[0].cells[0], Some(Check::False));
    assert_eq!(evals[0].cells[1], None);
    assert_eq!(
        evals[2].cells,
        vec![Some(Check::True), Some(Check::False), None, None]
    );
}

#[test]
fn first_policy_settles_on_the_first_match_and_skips_the_rest() {
    let evals = evaluate_rules(&inputs(), &rules(), &sofia(), HitPolicy::First);
    let statuses: Vec<RuleStatus> = evals.iter().map(|eval| eval.status).collect();
    assert_eq!(
        statuses,
        vec![
            RuleStatus::Failed,
            RuleStatus::Failed,
            RuleStatus::Failed,
            RuleStatus::Failed,
            RuleStatus::Matched,
            RuleStatus::NotEvaluated,
            RuleStatus::NotEvaluated,
        ]
    );
    assert_eq!(matched_ids(&evals, &rules()), vec!["r5".to_string()]);
}

#[test]
fn any_policy_checks_every_rule_and_reports_each_match() {
    let evals = evaluate_rules(&inputs(), &rules(), &sofia(), HitPolicy::Any);
    assert!(
        evals
            .iter()
            .all(|eval| eval.status != RuleStatus::NotEvaluated)
    );
    assert_eq!(
        matched_ids(&evals, &rules()),
        vec!["r5".to_string(), "r7".to_string()]
    );
}

#[test]
fn a_rule_with_an_unknown_cell_is_not_treated_as_matched() {
    let mut request = sofia();
    request.values.retain(|(id, _)| id != "days");
    let evals = evaluate_rules(&inputs(), &rules(), &request, HitPolicy::First);
    assert_eq!(evals[4].status, RuleStatus::Unknown);
    assert_eq!(evals[6].status, RuleStatus::Matched);
    assert_eq!(matched_ids(&evals, &rules()), vec!["r7".to_string()]);
}

#[test]
fn chips_and_row_views_follow_a_check_in_progress() {
    let evals = evaluate_rules(&inputs(), &rules(), &sofia(), HitPolicy::First);
    let phase = Phase::Checking {
        rule: 2,
        revealed: 1,
        active: Some(0),
    };
    let views = row_views(&evals, phase);
    assert_eq!(views[0].state, RowState::Failed);
    assert_eq!(views[2].state, RowState::Checking);
    assert_eq!(views[2].cells[0], CellView::Checked(Check::True));
    assert_eq!(views[2].cells[1], CellView::Pending);
    assert_eq!(views[4].state, RowState::Pending);
    assert_eq!(
        status_line(phase, &evals, "Sofia Marín"),
        "Checking rule 3 of 7"
    );
}

#[test]
fn settled_rows_after_a_first_match_read_as_skipped() {
    let evals = evaluate_rules(&inputs(), &rules(), &sofia(), HitPolicy::First);
    let views = row_views(&evals, Phase::Settled);
    assert_eq!(views[4].state, RowState::Matched);
    assert_eq!(views[6].state, RowState::Skipped);
    assert_eq!(views[6].cells[0], CellView::Skipped);
}

#[test]
fn status_line_reads_the_settled_outcome_for_each_match_count() {
    let none = evaluate_rules(&inputs(), &rules()[..1], &sofia(), HitPolicy::First);
    assert_eq!(
        status_line(Phase::Settled, &none, "Sofia Marín"),
        "Settled: no rule matched"
    );
    let one = evaluate_rules(&inputs(), &rules(), &sofia(), HitPolicy::First);
    assert_eq!(
        status_line(Phase::Settled, &one, "Sofia Marín"),
        "Settled: rule 5 matched"
    );
    let two = evaluate_rules(&inputs(), &rules(), &sofia(), HitPolicy::Collect);
    assert_eq!(
        status_line(Phase::Settled, &two, "Sofia Marín"),
        "Settled: rules 5, 7 matched"
    );
}

#[test]
fn focus_steps_stay_inside_the_rule_list() {
    assert_eq!(step_focus(0, 7, &Key::ArrowDown), Some(1));
    assert_eq!(step_focus(6, 7, &Key::ArrowDown), None);
    assert_eq!(step_focus(0, 7, &Key::ArrowUp), None);
    assert_eq!(step_focus(3, 7, &Key::ArrowUp), Some(2));
    assert_eq!(step_focus(3, 7, &Key::Home), Some(0));
    assert_eq!(step_focus(3, 7, &Key::End), Some(6));
    assert_eq!(step_focus(3, 0, &Key::End), None);
    assert_eq!(step_focus(3, 7, &Key::Enter), None);
}

#[test]
fn hit_policy_codes_round_trip_and_default_to_first() {
    assert_eq!(HitPolicy::default(), HitPolicy::First);
    assert_eq!(HitPolicy::default().code(), "F");
    for policy in [
        HitPolicy::Unique,
        HitPolicy::First,
        HitPolicy::Priority,
        HitPolicy::Any,
        HitPolicy::Collect,
    ] {
        assert_eq!(HitPolicy::from_code(policy.code()), Some(policy));
    }
    assert_eq!(HitPolicy::from_code("X"), None);
}
