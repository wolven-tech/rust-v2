//! Amendment 9 (dark theme and narrow widths) for the second batch of kit components.

use dioxus::prelude::*;
use rv2_kit::components::multi_select_lookup::{LookupOption, MultiSelectLookup};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

/// The stylesheet's declarations for one selector, joined onto one line so a check can read them whole.
fn rule_body(css: &str, selector: &str) -> String {
    let start = css
        .find(selector)
        .unwrap_or_else(|| panic!("no rule for {selector}"));
    let open = start + css[start..].find('{').expect("rule opens");
    let close = open + css[open..].find('}').expect("rule closes");
    css[open + 1..close]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn approvers() -> Vec<LookupOption> {
    let person = |value: &str, label: &str, group: &str| LookupOption {
        option_hint: Some("Role".into()),
        option_group: Some(group.into()),
        ..LookupOption::new(value, label)
    };
    vec![
        person("ada", "Ada Lovelace", "Platform"),
        person("ben", "Ben Carter", "Platform"),
        person("dana", "Dana Ruiz", "Support"),
        person("farah", "Farah Nasser", "Operations"),
    ]
}

fn open_lookup() -> String {
    render(|| {
        rsx! {
            MultiSelectLookup {
                option_list: approvers(),
                selected_values: Some(vec!["ben".to_string(), "dana".to_string()]),
                field_caption: Some("Approvers".to_string()),
                empty_hint: "Add approvers",
                start_open: true,
            }
        }
    })
}

fn closed_lookup() -> String {
    render(|| {
        rsx! {
            MultiSelectLookup {
                option_list: approvers(),
                field_caption: Some("Approvers".to_string()),
                empty_hint: "Add approvers",
            }
        }
    })
}

#[test]
fn open_trigger_carries_its_disclosure_and_the_popover_follows_the_field() {
    let html = open_lookup();
    assert!(html.contains("data-open=\"true\""));
    let field = html.find("class=\"kit-msl__field\"").expect("field");
    let disclosure = html
        .find("class=\"kit-msl__disclosure\"")
        .expect("disclosure");
    let list = html.find("class=\"kit-msl__list\"").expect("popover");
    assert!(field < disclosure && disclosure < list);
    assert_eq!(html.matches("class=\"kit-msl__disclosure\"").count(), 1);
}

#[test]
fn closed_trigger_renders_no_popover_and_the_placeholder_names_the_pick() {
    let html = closed_lookup();
    assert!(!html.contains("class=\"kit-msl__list\""));
    assert!(html.contains("placeholder=\"Add approvers\""));
}

#[test]
fn foot_bar_sits_inside_the_popover_with_count_and_both_key_hints() {
    let html = open_lookup();
    let list = html.find("class=\"kit-msl__list\"").expect("popover");
    let foot = html.find("class=\"kit-msl__foot\"").expect("foot bar");
    assert!(foot > list);
    let foot_html = &html[foot..];
    assert!(foot_html.contains("2 selected"));
    assert!(foot_html.contains("↑↓"));
    assert!(foot_html.contains("Enter"));
}

#[test]
fn lookup_styles_draw_every_edge_and_placeholder_from_a_token() {
    let css = include_str!("../assets/multi-select-lookup.css");
    assert!(!css.contains('#'));
    assert!(!css.contains("rgb("));
    assert!(!css.contains("hsl("));
    assert!(
        rule_body(css, "\n.kit-msl__field {").contains("border: 1px solid var(--kit-msl-edge)")
    );
    assert!(rule_body(css, "\n.kit-msl__list {").contains("border: 1px solid var(--kit-msl-edge)"));
    assert!(rule_body(css, "\n.kit-msl__key {").contains("border: 1px solid var(--kit-msl-edge)"));
}

#[test]
fn dark_edge_token_is_the_stronger_rule_so_edges_leave_the_card_surface() {
    let css = include_str!("../assets/multi-select-lookup.css");
    assert!(
        rule_body(css, ":is([data-theme=\"dark\"], .dark) .kit-msl {")
            .contains("--kit-msl-edge: var(--kit-rule)")
    );
    assert!(rule_body(css, ".kit-msl {").contains("--kit-msl-edge: var(--kit-rule-soft)"));
}

#[test]
fn dark_placeholder_uses_the_muted_ink_token_at_full_opacity() {
    let css = include_str!("../assets/multi-select-lookup.css");
    let body = rule_body(css, "kit-msl__input::placeholder");
    assert!(body.contains("color: var(--kit-ink-muted)"));
    assert!(body.contains("opacity: 1"));
}

#[test]
fn popover_width_leaves_a_gutter_on_a_phone_screen() {
    let css = include_str!("../assets/background-jobs-popover.css");
    assert!(rule_body(css, ".kit-jobs__panel {").contains("width: min(27rem, calc(100vw - 32px))"));
}

#[test]
fn phone_rows_truncate_the_title_and_step_on_one_line() {
    let css = include_str!("../assets/background-jobs-popover.css");
    let phone = &css[css.find("(max-width: 480px)").expect("phone block")..];
    assert!(phone.contains(".kit-jobs__title, .kit-jobs__step { white-space: nowrap; overflow: hidden; text-overflow: ellipsis;"));
    assert!(phone.contains(".kit-jobs__text { flex: 1 1 0; min-width: 0; }"));
}

#[test]
fn needs_you_badge_keeps_its_full_label_and_the_control_follows_the_open_button() {
    use rv2_kit::components::background_jobs_popover::{
        BackgroundJob, BackgroundJobsPopover, JobState,
    };
    fn app() -> Element {
        rsx! {
            BackgroundJobsPopover {
                job_list: vec![BackgroundJob {
                    job_id: "j1".into(),
                    job_title: "Quarterly reconciliation export for the finance team".into(),
                    current_step: "Matching ledger rows".into(),
                    steps_done: 3,
                    steps_total: 5,
                    job_state: JobState::NeedsYou,
                }],
                default_open: true,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("kit-jobs__badge\">Needs you<"));
    let open = html
        .find("class=\"kit-jobs__open\"")
        .expect("row open control");
    let control = html.find("class=\"kit-jobs__icon\"").expect("row control");
    assert!(open < control);
}

#[test]
fn phone_actions_take_a_full_line_under_the_switch() {
    let css = include_str!("../assets/invoice-credit-pair.css");
    let phone = &css[css.find("(max-width: 640px)").expect("phone block")..];
    assert!(phone.contains(".kit-inv__bar { padding: 0 15px; }"));
    assert!(phone.contains(".kit-inv__actions { flex: 1 1 100%; }"));
    assert!(phone.contains(".kit-inv__actions button { flex: 1 1 auto; }"));
}

#[test]
fn header_lists_the_switch_before_both_actions_with_the_credit_label_in_full() {
    use rv2_kit::blocks::invoice_credit_pair::{Invoice, InvoiceCreditPair, InvoiceStatus, Party};
    fn app() -> Element {
        let party = |name: &str| Party {
            name: name.into(),
            address: vec!["12 Harbour Road".into()],
            registration_id: None,
        };
        rsx! {
            InvoiceCreditPair {
                invoice: Invoice {
                    number: "INV-2107".into(),
                    issued_on: "1 Oct 2026".into(),
                    due_on: "31 Oct 2026".into(),
                    period_from: "1 Sep 2026".into(),
                    period_to: "30 Sep 2026".into(),
                    currency: "EUR".into(),
                    issuer: party("Marlow Works Ltd"),
                    recipient: party("Larch & Co Ltd"),
                    lines: vec![],
                    tax_percent: Some(20.0),
                    status: InvoiceStatus::Open,
                },
            }
        }
    }
    let html = render(app);
    let bar = html.find("class=\"kit-inv__bar\"").expect("header row");
    let actions = html.find("class=\"kit-inv__actions\"").expect("actions");
    assert!(bar < actions);
    assert!(html.contains("↺ Credit invoice"));
    assert!(html.contains(">PDF<"));
}

#[test]
fn tag_column_minimum_width_holds_the_widest_chip() {
    use rv2_kit::components::sheet_grid::{Column, ColumnKind, GridRow, SheetGrid, tag_min_width};
    assert_eq!(
        tag_min_width(&["Due".to_string(), "Needs review".to_string()]),
        12 * 7 + 16
    );
    fn app() -> Element {
        let mut tag = Column::new("status", "Status", ColumnKind::Tag);
        tag.column_width = Some(80);
        tag.tag_choices = vec!["Needs review".to_string()];
        let row = GridRow {
            row_id: "r1".into(),
            ..GridRow::default()
        };
        rsx! {
            SheetGrid { grid_heading: "Renewals", grid_columns: vec![tag], grid_rows: vec![row], read_only: true }
        }
    }
    let html = render(app);
    assert!(html.contains(&format!("min-width: {}px", 12 * 7 + 16)));
}

#[test]
fn footer_count_and_hint_sit_in_one_status_group_after_add_row() {
    use rv2_kit::components::sheet_grid::{Column, ColumnKind, SheetGrid};
    fn app() -> Element {
        rsx! {
            SheetGrid { grid_heading: "Renewals", grid_columns: vec![Column::new("name", "Name", ColumnKind::Text)] }
        }
    }
    let html = render(app);
    let add = html.find("class=\"kit-sg__add\"").expect("add row");
    let status = html.find("class=\"kit-sg__status\"").expect("status group");
    let count = html.find("class=\"kit-sg__count\"").expect("count");
    let hint = html.find("class=\"kit-sg__hint\"").expect("hint");
    assert!(add < status && status < count && count < hint);
}

#[test]
fn sheet_chips_stay_whole_and_the_status_group_takes_its_own_phone_row() {
    let css = include_str!("../assets/sheet-grid.css");
    assert!(rule_body(css, ".kit-sg__chip {").contains("white-space: nowrap"));
    assert!(css.contains(".kit-sg__status { flex: 1 1 100%; margin-left: 0; }"));
}

#[test]
fn phone_region_list_opens_as_a_bottom_sheet_only_when_drawn() {
    let css = include_str!("../assets/continent-highlight-map.css");
    let phone = &css[css.find("(max-width: 640px)").expect("phone block")..];
    assert!(phone.contains("position: fixed;"));
    assert!(phone.contains("bottom: 0;"));
    assert!(css.contains(".kit-map__list {\n  position: absolute;"));
}

#[test]
fn answer_card_sets_no_height_and_no_overflow_clip() {
    let css = include_str!("../assets/source-linked-answer.css");
    let body = rule_body(css, ".kit-sla {");
    let fixed = body.split(';').map(str::trim).any(|decl| {
        decl.starts_with("height:")
            || decl.starts_with("max-height:")
            || decl.starts_with("overflow")
    });
    assert!(!fixed, "{body}");
}

#[test]
fn phone_footer_gives_the_status_line_its_own_row() {
    let css = include_str!("../assets/source-linked-answer.css");
    assert!(css.contains(".kit-sla__status { flex: 1 1 100%; }"));
    assert!(css.contains(".kit-sla__foot { flex-wrap: wrap; }"));
}

#[test]
fn chart_carries_its_height_setting_to_the_phone_plot() {
    fn app() -> Element {
        rsx! {
            rv2_kit::components::series_trend_chart::SeriesTrendBlock {
                title: "Completed",
                label: "Weekly completions",
                x_labels: vec!["W1".to_string(), "W2".to_string(), "W3".to_string(), "W4".to_string()],
                series: vec![rv2_kit::components::series_trend_chart::TrendSeries {
                    name: "This period".into(),
                    values: vec![Some(3.0), Some(5.0), Some(4.0), None],
                    tone: rv2_kit::components::series_trend_chart::SeriesTone::Series1,
                    emphasis: true,
                    is_earlier: false,
                }],
                sparklines: vec![],
            }
        }
    }
    let html = render(app);
    assert!(html.contains("--kit-trend-height: 220px"));
    assert!(html.contains("preserveAspectRatio=\"none\""));
    let css = include_str!("../assets/series-trend-chart.css");
    assert!(css.contains("height: var(--kit-trend-height);"));
}

#[test]
fn phone_mode_control_takes_its_own_line_with_full_labels() {
    let css = include_str!("../assets/series-trend-chart.css");
    assert!(css.contains(".kit-series-block__modes {\n    flex: 1 1 100%;\n  }"));
    assert!(css.contains(".kit-series-block__mode {\n    white-space: nowrap;"));
}

#[test]
fn queue_header_carries_a_progress_bar_from_the_reviewed_count() {
    use rv2_kit::components::decision_review_queue::{DecisionReviewQueue, progress};
    assert_eq!(progress(3, 0, 5), (3, 8));
    fn app() -> Element {
        rsx! {
            DecisionReviewQueue { review_items: vec![], reviewed_before: 2 }
        }
    }
    let html = render(app);
    assert!(html.contains("aria-valuenow=\"2\""));
    assert!(html.contains("aria-valuemax=\"2\""));
    assert!(html.contains("2 of 2 reviewed"));
}

#[test]
fn phone_queue_stays_above_the_pane_with_no_pane_toggle() {
    let css = include_str!("../assets/decision-review-queue.css");
    assert!(css.contains("grid-template-rows: minmax(0, 12rem) minmax(0, 1fr);"));
    assert!(!css.contains("data-pane=\"list\""));
    assert!(!css.contains("data-pane=\"open\""));
}

#[test]
fn work_sheet_at_phone_width_is_a_sheet_and_on_desktop_a_column() {
    use rv2_kit::screens::assistant_chat_sidebars::sheet_presented;
    assert!(sheet_presented(true, None));
    assert!(sheet_presented(true, Some((0.0, 390.0))));
    assert!(!sheet_presented(true, Some((0.0, 1280.0))));
    assert!(!sheet_presented(false, Some((0.0, 390.0))));
}

#[test]
fn long_output_name_keeps_its_extension_and_cuts_the_middle() {
    use rv2_kit::screens::assistant_chat_sidebars::middle_truncate;
    let short = middle_truncate("quarterly-revenue-forecast-final-v2.xlsx", 26);
    assert_eq!(short.chars().count(), 26);
    assert!(short.starts_with("quarterly-"));
    assert!(short.ends_with(".xlsx"));
    assert!(short.contains('…'));
    assert_eq!(middle_truncate("notes.md", 26), "notes.md");
}

#[test]
fn open_work_sheet_puts_close_first_and_marks_the_rail_list_and_conversation_inert() {
    use rv2_kit::screens::assistant_chat_sidebars::{
        AssistantChatSidebars, OutputFile, OutputKind,
    };
    fn app() -> Element {
        rsx! {
            AssistantChatSidebars {
                workspace_name: "Ledger",
                output_list: vec![OutputFile {
                    entry_name: "Q3 report.xlsx".into(),
                    output_kind: OutputKind::Sheet,
                    content: "region,total\nNorth,12".into(),
                }],
                open_tab_list: vec!["Q3 report.xlsx".to_string()],
                on_send: |_: String| {},
            }
        }
    }
    let html = render(app);
    assert_eq!(html.matches("inert=\"true\"").count(), 3);
    assert!(html.contains("kit-sb__scrim"));
    let close = html.find("kit-sb__sheet-close").expect("close control");
    let tabs = html.find("kit-sb__tabs").expect("tab row");
    assert!(close < tabs);
}

#[test]
fn canvas_node_name_truncates_before_the_state_badge_is_shortened() {
    let css = include_str!("../assets/multi-agent-run-canvas.css");
    assert!(rule_body(css, ".kit-amc__node-name {").contains("text-overflow: ellipsis"));
    assert!(rule_body(css, ".kit-amc__badge {").contains("justify-self: end"));
}
