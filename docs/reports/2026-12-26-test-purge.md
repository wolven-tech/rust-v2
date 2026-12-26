# Test purge

Audit of every test in the workspace on 2026-12-26 against `main` at `aa1ec5b`:
what the suite costs, which tests have caught real mistakes, and which can go.
The gate measured is `cargo xtask ci test`; there is no hosted CI here.

## Result

| | before (`aa1ec5b`) | after |
|---|---|---|
| tests (passed + ignored) | 3,572 (3,553 + 19) | 3,546 (3,527 + 19) |
| test executables | 86 | 47 |
| rustdoc passes per `cargo test` | 19, finding 0 doctests | 0 |
| `ci test` wall time, median of 4 interleaved pairs | 87.4 s | 30.4 s |
| summed test execution time, same runs, median | 34.6 s | 27.4 s |
| flake rate | 2 of 10 baseline runs failed with no defect | 0 of 4 runs |

The machine was shared with other sessions throughout (load 19 to 88 on 12
cores), so single runs vary by more than 2x. The before/after figures come from
runs interleaved `main`, branch, `main`, branch, each started only when fewer
than 6 `rustc` processes were running; the load at each start is in the tables
below. Four branch runs are too few to measure a flake rate; instead, the cause
of each baseline failure is named and removed under Flakes.

The owner's bet was that half the tests could go. They cannot: 113 of 3,596
tests were flagged by a first pass, 62 survived an adversarial second read, and
28 were deleted. The kit tests that make up 2,728 of the suite render real markup
and assert on it.

## Where the time went

1. **rustdoc on 19 crates with no doctests: 35.1 s.** `cargo test --doc
   --workspace` alone took 35.1 s and ran zero doctests. Every library now sets
   `[lib] doctest = false`, and `tooling/xtask/tests/suite/no_doctests.rs` fails
   if a doc comment opens a Rust fence, because such an example would never run.
2. **One process per test file.** 46 integration test files in six crates linked
   46 executables. They are now modules of one `tests/suite/main.rs` per crate
   (`rv2-ui`, `rv2-affect`, `rv2-a2ui`, `rv2-isa`, `xtask`, `api`). Kept apart:
   `xtask/tests/process.rs` (sets environment variables),
   `xtask/tests/process_signal.rs` (a process-wide stop request),
   `api/tests/vertical_slice.rs` (sets environment variables) and
   `api/tests/tenant_reads.rs` (its path is cited by `rv2-allsource`).
3. **Two scans of the real kit: 19.1 s and 12.5 s** run alone
   (`kit_reach::the_real_kit_reports_the_board`,
   `kit_reach::the_read_only_components_reach_no_eval`). Both guard the
   strict-CSP property and stay. Making them faster is a change to
   `tooling/xtask/src/kit_scan.rs`, outside this change.

## Runs

Baseline, `main` at `aa1ec5b`, ten runs (2a was a duplicate start of run 2 that
completed; it is kept):

| run | wall | result | load at start | rustc at start |
|---|---|---|---|---|
| 1 | 186.6 s | **failed**: `candidate_race_board::only_finished_rows_offer_a_choice_radio_and_scores_stay_on_them` | 19.4 | n/a |
| 2a | 66.2 s | pass | 39.1 | n/a |
| 2 | 55.1 s | pass | 20.9 | n/a |
| 3 | 92.3 s | pass | 25.5 | n/a |
| 4 | 285.7 s | **killed** by the 285 s step deadline during the doctest pass, no test failed | 37.1 | 3 |
| 5 | 137.6 s | pass | 88.5 | n/a |
| 6 | 78.3 s | pass | 22.5 | 4 |
| 7 | 81.3 s | pass | 23.5 | 2 |
| 8 | 93.5 s | pass | 38.3 | 4 |
| 9 | 97.9 s | pass | 44.9 | 5 |

Median 92.9 s, 2 failures in 10, neither a defect.

Interleaved pairs (each pair run back to back):

| pair | `main` | load | rustc | branch | load | rustc |
|---|---|---|---|---|---|---|
| 1 | 78.3 s | 22.5 | 4 | 28.1 s | 25.9 | 2 |
| 2 | 81.3 s | 23.5 | 2 | 26.8 s | 19.1 | 4 |
| 3 | 93.5 s | 38.3 | 4 | 32.7 s | 38.0 | 3 |
| 4 | 97.9 s | 44.9 | 5 | 48.9 s | 39.3 | 2 |

A first branch run failed `the_committed_index_is_what_the_kit_generates` before
the kit index was regenerated for the moved test paths; that run is excluded and
the index is regenerated in this change.

## Flakes

- **Instance-id collision.** `rv2_affect::dom::next_id` is one process-wide
  counter shared by 146 kit modules, so ids reach the thousands inside the
  1,032-test components binary, in an order that depends on thread scheduling.
  `candidate_race_board` asserted `!html.contains("55")` to prove a running
  row hides its score of 55; it failed whenever the board rendered as
  `kit-crb-55-title`. `policy_gate_funnel` asserted `!html.contains("4111")` the
  same way. Both now assert on the rendered text (`>55<`, `score 55`,
  `4111 1111`). Any negative assertion on a bare number in kit HTML carries the
  same hazard.
- **Deadline kill under contention.** Run 4 spent its budget in rustdoc with 3
  to 4 compilers from other sessions running; the doctest pass this change removes
  was the step that crossed 285 s.

## Tests that caught real mistakes

From the Claude Code transcripts of this repository, 2026-11-26 to 2026-12-26:
27 sessions show a failing test run. A failure counted as a catch when the next
change was to non-test code or to a committed generated file. Tests still on
`main` that qualified, none of which this change touches beyond moving the file:

| test | file on `main` | what it caught |
|---|---|---|
| `the_committed_index_is_what_the_kit_generates` | `tooling/isa/tests/index.rs` | stale `kit-index` 11 times; each fix was a regeneration |
| `the_shared_helpers_stay_free_of_eval` | `tooling/xtask/tests/kit_eval.rs` | `rv2-kit/src/internal.rs` still calling `document::eval`; a scanner false positive on JSON-LD |
| `a_json_ld_script_is_a_data_block_not_an_eval` | `tooling/xtask/tests/kit_reach.rs` | the scanner fix above |
| `future_handoffs_are_absent_at_rest` | `crates/rv2-kit/tests/screens/run_handoff_review.rs` | a post-approval hand-off shown at rest |
| `an_approval_decision_turns_the_flagged_row_into_handed_over` | same | same defect |
| `rows_are_newest_first_and_only_the_newest_waiting_row_is_flagged` | same | same defect |
| `at_rest_header_reads_zero_cost_and_zero_elapsed` | `crates/rv2-kit/tests/components/task_relay_playback.rs` | `Cost <$0.01` shown at rest |
| `field_and_fade_are_hidden_from_assistive_tech_and_out_of_the_tab_order` | `crates/rv2-kit/tests/motion/folded_warm_backdrop.rs` | `inert` dropped in SSR |
| `single_hour_range_is_its_own_p50_and_p95` | `crates/rv2-kit/tests/components/hourly_latency_band.rs` | hour labels; the failing assertion itself was not the defect |

Six more qualified on branches not on `main` (`rv2-shadcn`, `apps/web` surfaces,
`isa` graph); they are out of scope here.

Gate history over the same window: 307 Bash calls mention `xtask ci`. Of the 167
run in the background, 54 failed: 28 were killed by `timeout` (exit 124), 4 were
environment (stale shared target directory, full disk, wrong manifest), and 12
were real signal (5 stale index, 2 code defects, 1 merge defect, 3 clippy, 1
fmt). Ten were not classified.

## Ledger

Method: eight agents on a small model each read about 9,500 lines of test code
and flagged a test only for one of six reasons. A second agent per chunk, on a
larger model, read each flagged test with its helpers and tried to show it could
catch a regression in our code; a flag it refuted was dropped. Never flagged:
golden payload tests, `#[ignore]` live tests, generated-file checks,
security, auth, tenant and rate-limit tests, and the scans. No test from the list
above was flagged.

Outcomes: 28 deleted, 34 trimmed, 51 kept because the second read refuted the
flag. Upheld reasons: 20 the types already prove it, 15 duplicates another test,
12 cannot fail, 8 over-specified, 5 checks that a removed feature is still gone,
2 test the framework. Four more `let _ = Variant;` lines that only proved a name
compiles were cut in `agent_memory_manager`, `agent_task_list`, `agent_roster`
and `agent_schedule_board`.

The 19 `#[ignore]` tests run only under `cargo xtask live`; none was changed.

Paths are as on `main` before the move into `tests/suite/`.

| file | test | proposed | reason | outcome | evidence |
|---|---|---|---|---|---|
| `apps/api/src/infrastructure/auth/oauth_glue.rs` | `an_origin_removed_after_sealing_is_refused_at_the_callback` | delete | duplicate_of_other_test | deleted | admit(list without origin, Some(origin), Some(path)) -> UnknownOrigin; same input shape and result as an_origin_off_the_allowlist_is_refused (oauth_glue.rs:434) |
| `crates/rv2-affect/tests/inputs.rs` | `text_area_accepts_change_focus_blur_and_key_handlers_and_still_renders` | delete | types_prove_it | deleted | no-op handlers never fired; render asserts duplicate text_area_counter/hint tests |
| `crates/rv2-affect/tests/inputs.rs` | `text_field_accepts_change_focus_blur_and_key_handlers_and_still_renders` | delete | types_prove_it | deleted | handlers are no-op closures never invoked; only compile-time prop acceptance is new, render asserts duplicate text_field_* tests |
| `crates/rv2-affect/tests/inputs.rs` | `toggle_group_accepts_a_key_handler_and_still_renders` | delete | types_prove_it | deleted | single no-op onkeydown; asserts duplicate toggle_group_marks_the_default_item_as_pressed |
| `crates/rv2-affect/tests/navigation.rs` | `resizable_handle_accepts_focus_blur_and_key_handlers_and_still_renders` | delete | types_prove_it | deleted | no-op handlers never fired; assert on role=separator and grip class duplicates resizable_group_renders_panes_and_a_separator_handle |
| `crates/rv2-affect/tests/primitives.rs` | `button_accepts_focus_blur_and_key_handlers_and_still_renders` | delete | types_prove_it | deleted | no-op handlers never fired; asserts duplicate button_renders_variant_size test |
| `crates/rv2-affect/tests/primitives.rs` | `card_accepts_click_and_key_handlers_on_its_root` | delete | types_prove_it | deleted | no-op handlers never fired; asserts duplicate card_sets_its_footer_after_the_content |
| `crates/rv2-affect/tests/primitives.rs` | `checkbox_accepts_change_input_focus_blur_and_key_handlers_and_still_renders` | delete | types_prove_it | deleted | no-op handlers never fired; asserts duplicate checkbox_children / checkbox_error tests |
| `crates/rv2-affect/tests/primitives.rs` | `switch_accepts_change_input_focus_blur_and_key_handlers_and_still_renders` | delete | types_prove_it | deleted | no-op handlers never fired; asserts duplicate switch test |
| `crates/rv2-affect/tests/visuals.rs` | `beam_tools_and_cover_items_keep_their_names` | delete | cannot_fail | deleted | asserts item.title and tool.name equal the values the test itself just constructed (visuals.rs:234-242) |
| `crates/rv2-allsource/src/folders.rs` | `domain_time_comes_from_the_payload_not_the_envelope` | delete | duplicate_of_other_test | deleted | folds_create_then_edit (folders.rs:221) already asserts post.created_at == 2024-03-01 payload time on the same sdk_event fixture; this test asserts a strict subset |
| `crates/rv2-api-types/src/lib.rs` | `read_models_round_trip` | delete | tests_framework | deleted | serde_json round-trip of PostView (lib.rs:32) which is a plain derive with no serde attrs; checks serde, not our code |
| `crates/rv2-kit/tests/blocks/kanban_task_board.rs` | `ssr_kanban_has_no_drop_line_without_a_drag` | delete | duplicate_of_other_test | deleted | same `!contains(kit-kb__drop)` on a one-card board as ssr_kanban_columns_and_no_drop_line_at_rest |
| `crates/rv2-kit/tests/components/agent_context_map_graphs.rs` | `item_kind_is_comparable_for_callbacks` | delete | types_prove_it | deleted | only asserts assert_ne!(ItemKind::Memory, ItemKind::Tool); derived PartialEq on enum variants, compiler-guaranteed distinct variants |
| `crates/rv2-kit/tests/components/model_selector.rs` | `ranks_outside_the_scale_fill_no_more_than_five_bars` | delete | duplicate_of_other_test | deleted | L178-179 bars_filled(None)==0 and bars_filled(Some(9))==5 already asserted in model_bars_clamp_and_router_text L46-47. |
| `crates/rv2-kit/tests/components/prompt_input_bar.rs` | `submission_type_is_reachable_from_the_composer` | delete | types_prove_it | deleted | builds Submission{text,model_id} and asserts submission.text == the value it just set. Compiler-guaranteed struct field. |
| `crates/rv2-kit/tests/components/schedule_variance_timeline.rs` | `variance_timeline_renders_rows_with_state` | delete | duplicate_of_other_test | deleted | asserts 'fetch' and 'done' substrings; schedule_demo_at_rest_has_one_early... L135 asserts data-state=done count on same render path with stronger check. |
| `crates/rv2-kit/tests/components/session_packing_planner.rs` | `packing_renders_grid_headers` | delete | duplicate_of_other_test | deleted | asserts Mon and 09:00 present; gallery_at_rest_shows_split_pair_pinned_card L259 asserts Mon/Tue/Wed/Thu and 07:00/12:00/17:00 on the same planner. |
| `crates/rv2-kit/tests/components/sheet_grid.rs` | `footer_holds_add_row_then_count_and_editing_hint` | delete | duplicate_of_other_test | deleted | asserts add<count<hint order; footer_count_and_hint_sit_in_one_status_group L33-45 asserts the same DOM order. |
| `crates/rv2-kit/tests/components/source_linked_answer.rs` | `citing_text_joins_segments_that_cite_the_reference` | delete | duplicate_of_other_test | deleted | citing_text join behaviour already asserted in source_is_quoted_by_every_sentence_that_cites_it L59-65. |
| `crates/rv2-kit/tests/components/task_assignment_board_timelines.rs` | `board_renders_overflow_chip_after_three_items` | delete | duplicate_of_other_test | deleted | asserts '+2' only; overflow_chip_follows_third_card_of_a_long_queue in task_assignment_board.rs L175-192 asserts the same chip with more. |
| `crates/rv2-kit/tests/components/working_trail_panel.rs` | `working_trail_at_rest_is_working_with_no_completion_row` | delete | duplicate_of_other_test | deleted | asserts status Working and kit-trail__done count 0; working_trail_at_rest_marks_the_active_step L46-48 asserts the same on a superset fixture. |
| `crates/rv2-kit/tests/internal_helpers.rs` | `focus_on_mount_lives_with_the_shared_helpers` | delete | types_prove_it | deleted | internal_helpers.rs:~37-40 binds internal::focus_on_mount to a fn pointer type and discards it; only proves the fn exists with that signature, which the compiler already checks |
| `crates/rv2-kit/tests/screens/file_library.rs` | `rest_template_names_are_the_four_demo_names` | delete | cannot_fail | deleted | builds rest_templates() literal then asserts its own names equal a literal vec. No product fn called. |
| `crates/rv2-kit/tests/screens/multi_agent_run_canvas.rs` | `canvas_at_rest_has_fourteen_trace_rows_with_the_retry_directly_beneath_its_failure` | delete | cannot_fail | deleted | asserts length and row order of its own fixture_trace(). No product code. |
| `crates/rv2-kit/tests/screens/multi_agent_run_canvas.rs` | `canvas_at_rest_shows_eleven_done_two_running_one_needs_you_one_failed_one_queued` | delete | cannot_fail | deleted | counts states in its own fixture_nodes() via a local closure. No product code. |
| `crates/rv2-kit/tests/screens/multi_agent_run_canvas.rs` | `canvas_elapsed_equals_the_end_of_the_last_trace_row_while_live` | delete | cannot_fail | deleted | folds fixture_trace() end times and compares to fixture_run().elapsed_seconds. No product fn called. |
| `crates/rv2-ui/src/primitives.rs` | `step_markers_are_zero_padded_to_two_digits` | delete | tests_framework | deleted | asserts std format!("{:02}") only, primitives.rs:427-430; no rv2 code under test |
| `apps/api/tests/google_sign_in.rs` | `a_trailing_slash_on_sign_up_is_normalised_or_refused` | trim | over_specified | kept (refuted) | Disjunction deliberate: either branch ok, key assert is no mixed-case account stored (:1277). Observed status unknown, pinning brittle on lib upgrade. Keep. |
| `crates/rv2-affect/tests/inputs.rs` | `color_picker_trigger_accepts_click_focus_blur_and_key_handlers_and_still_renders` | delete | types_prove_it | kept (refuted) | Only ColorPicker test in crate tests; sole ui-clpc__trigger assert (inputs.rs:760). No other color tests exist. Delete drops all ColorPicker render coverage. |
| `crates/rv2-affect/tests/inputs.rs` | `number_input_accepts_change_input_focus_blur_and_key_handlers_and_still_renders` | delete | types_prove_it | kept (refuted) | Only test asserting role=spinbutton (grep: inputs.rs:729 sole hit). Twin number_input_draws_* asserts data-side/prefix, not role. Delete loses coverage. |
| `crates/rv2-affect/tests/internal_helpers.rs` | `copying_does_nothing_without_a_browser` | delete | cannot_fail | kept (refuted) | Can fail: panic if non-wasm cfg branch regresses to web_sys unwrap. Panic guard, sibling sleep test same style. Keep. |
| `crates/rv2-affect/tests/overlays.rs` | `the_page_layout_script_reads_the_viewport_and_direction_and_the_named_areas_first_element` | trim | over_specified | kept (refuted) | Return-array order is contract with page_layout() parser indices (context_menu.rs:83-86: [w,h,rtl,left,top]). Dropping return-string assert loses order check; reorder would break silently. Keep. |
| `crates/rv2-affect/tests/primitives.rs` | `icon_button_accepts_click_focus_blur_and_key_handlers_and_still_renders` | delete | types_prove_it | kept (refuted) | ui-icbc__icon (icon span markup, icon_button.rs:105) asserted only here. Twins at :409,:419 check aria-label/title/variant, not icon span. Delete loses it. |
| `crates/rv2-kit/tests/agents/reversible_change_log.rs` | `ledger_controls_appear_on_hover_or_focus_and_on_touch` | trim | over_specified | kept (refuted) | Trim drops `opacity: 0` pin = hidden-at-rest state. Real behaviour, regress-able. Only drop newline/indent form. |
| `crates/rv2-kit/tests/agents/run_timeline_rows_run_timeline_rows_structure.rs` | `time_pill_is_centred_on_the_playhead_and_reads_the_clock` | trim | over_specified | kept (refuted) | 86.6667% = 52/60 is the pill position, our layout code. Trim to bare 'left:' lets wrong-position regression pass (wrong divisor, off-by-offset). Value is the behaviour, not incidental. Keep. |
| `crates/rv2-kit/tests/agents/tool_call_network.rs` | `narrow_node_positions_are_clamped_inside_the_canvas` | trim | over_specified | kept (refuted) | Full lines ARE the clamp math (calc w/2 .. 100% - w/2). Keeping only `clamp(` + var names lets wrong bounds pass. |
| `crates/rv2-kit/tests/agents/transit_route_map.rs` | `the_canvas_scales_to_its_container_through_one_unit_variable` | trim | over_specified | kept (refuted) | Trim leaves only frame class; test name = unit variable. Drops the one thing tested. Loosen literal, not delete. |
| `crates/rv2-kit/tests/agents/transit_route_map.rs` | `the_legend_wraps_and_the_map_has_no_fixed_page_width` | trim | over_specified | kept (refuted) | aspect-ratio/max-width is the no-fixed-width assertion. Trim leaves class check only. Regress-able. |
| `crates/rv2-kit/tests/agents/worker_fleet_panel_worker_fleet_panel.rs` | `open_tree_has_no_panel_or_subtotal_heading_around_it` | delete | removed_feature_absent | kept (refuted) | Guards markup (tree-head) + CSS (border/background on .kit-wfp__tree). Plausible re-add regression; design contract. Not duplicated. |
| `crates/rv2-kit/tests/blocks/chart_answer_chat.rs` | `chart_stage_is_one_point_one_five_to_one_and_the_column_spans_nine_to_ninety_one_percent` | trim | over_specified | kept (refuted) | Aspect ratio is named subject of test; dropping it guts it. Wrong ratio would pass. |
| `crates/rv2-kit/tests/blocks/chart_answer_chat.rs` | `chart_trend_card_is_36_point_2_cqh_tall_and_has_its_legend_at_the_top_right` | trim | over_specified | kept (refuted) | Trim drops height 36.2cqh, named subject. Layout regression slips through. |
| `crates/rv2-kit/tests/blocks/integration_catalog.rs` | `catalog_category_strip_scrolls_alone_with_edge_cues_and_dark_card_edges` | trim | over_specified | kept (refuted) | Gradient literal is the edge-cue assertion; without it `edge cues` untested. |
| `crates/rv2-kit/tests/blocks/invoice_credit_pair.rs` | `phone_actions_take_a_full_line_under_the_switch` | trim | over_specified | kept (refuted) | Padding and button flex rules are phone layout; drop = regression undetected. Unsure, default false. |
| `crates/rv2-kit/tests/components/assistant_memory_manager.rs` | `the_list_is_a_scroll_region_with_a_scroll_cue` | trim | over_specified | kept (refuted) | background-attachment line is the only guard for the 'scroll cue' in test name. Dropping loses it. |
| `crates/rv2-kit/tests/components/background_jobs_popover.rs` | `phone_rows_truncate_the_title_and_step_on_one_line` | trim | over_specified | kept (refuted) | flex 1 1 0 + min-width: 0 is what makes ellipsis work in flex row. Dropping it loses real truncation regression guard. |
| `crates/rv2-kit/tests/components/charge_phase_builder.rs` | `remove_action_hidden_until_its_row_is_hovered_or_focused` | trim | over_specified | kept (refuted) | Test is remove_action_is_hidden_until_its_row_is_hovered_or_focused (line 150). min-height: 30px is the only tap-target-size guard in the rule. Unsure, keep. |
| `crates/rv2-kit/tests/components/charge_phase_builder.rs` | `summary_band_shows_first_invoice_then_phase_total_and_no_end_date` | trim | removed_feature_absent | kept (refuted) | Absence asserts are the only guard for 'no end date' in test name. No other check catches a re-added Phase end row. |
| `crates/rv2-kit/tests/components/decision_review_queue.rs` | `phone_queue_stays_above_the_pane_with_no_pane_toggle` | trim | removed_feature_absent | kept (refuted) | Absence of data-pane selectors is the 'no pane toggle' behavior in the name. Only guard against reintroduction. |
| `crates/rv2-kit/tests/components/deliberation_digest.rs` | `digest_renders_working_header_while_running` | delete | duplicate_of_other_test | kept (refuted) | Not true twin. Twin (line 106) uses at_rest_digest with steps/models; this one renders empty step_list with is_reasoning true (line 240). Different input, empty-steps branch could regress independently. |
| `crates/rv2-kit/tests/components/grounded_field_extraction_map.rs` | `a_connector_leaves_the_span_and_enters_the_row_horizontally` | trim | over_specified | kept (refuted) | Only assert in test. Control points 2.0 2.0 / 2.0 4.0 are the horizontal exit/entry. starts_with/ends_with would pass a wrong curve. Test name is about that shape. |
| `crates/rv2-kit/tests/components/main.rs` | `best_marker_and_in_use_state_render_in_words` | delete | duplicate_of_other_test | kept (refuted) | Twin race_marks_the_highest_finished_row_best_and_in_use uses mixed_app and lacks the 'Best of 2' title assertion. Unique coverage (line 928) and different fixture. |
| `crates/rv2-kit/tests/components/metric_trend_card.rs` | `trend_card_negative_change_is_signed_and_toned` | delete | duplicate_of_other_test | kept (refuted) | Twin uses '%' suffix and 3.2. This one: empty change_suffix, integer 4.0 format_value. Different branch, unique. |
| `crates/rv2-kit/tests/components/onboarding_checklist_panel.rs` | `checklist_open_groups_render_five_toggle_rows` | delete | duplicate_of_other_test | kept (refuted) | Only test pinning aria-pressed attr on rows. Twin checks class only. Drop of aria-pressed would pass twin. |
| `crates/rv2-kit/tests/components/per_run_token_ceiling.rs` | `average_leads_and_overruns_are_counted_in_words` | trim | duplicate_of_other_test | kept (refuted) | Twin tests pure chart_name fn. This asserts render wires it into aria-label. Wiring regression undetected otherwise. |
| `crates/rv2-kit/tests/components/provider_usage_chart.rs` | `provider_chart_renders_columns_and_measure_switch` | delete | duplicate_of_other_test | kept (refuted) | aria-pressed=true (measure switch) not asserted in twin L301-309. Unique. |
| `crates/rv2-kit/tests/components/quota_load_scheduler.rs` | `quota_index_bar_starts_on_the_thirteen_hundred_guide` | trim | over_specified | kept (refuted) | L171 pins guide calc() at src L353 (* 0.29187), distinct code path from L172 index bar style (src L664). Not incidental. |
| `crates/rv2-kit/tests/components/series_trend_chart_series_trend_chart_amendment.rs` | `resting_sparkline_has_no_axis_and_no_tag` | trim | duplicate_of_other_test | kept (refuted) | Different fixture (gallery_series, initial_active Some(6)). Active state could leak axis ticks/date. Twin fixture has no active point. |
| `crates/rv2-kit/tests/components/series_trend_chart.rs` | `provider_model_under_one_percent_reads_less_than_one` | delete | duplicate_of_other_test | kept (refuted) | Exercises share() division composed with share_label. Twin only share_label(0.004). share() regression undetected. |
| `crates/rv2-kit/tests/components/session_packing_planner.rs` | `gallery_at_rest_shows_split_pair_pinned_card_and_unplaceable_backlog` | trim | over_specified | kept (refuted) | L292-293 only check that Auto is the checked radio (initial_mode Auto). Count==1 alone misses wrong radio checked. |
| `crates/rv2-kit/tests/illustrations/dictation_capture_panel.rs` | `status_row_holds_time_and_both_actions_with_no_visible_state_label` | trim | removed_feature_absent | kept (refuted) | Test name states spec: no visible state label. Line 42 only guard vs re-adding kit-dict__state; sr-only class asserted next to it. Keep. |
| `crates/rv2-kit/tests/illustrations/outreach_fanout_lines_illustrations.rs` | `fanout_has_a_bare_junction_no_trunk_and_one_centre_light` | trim | removed_feature_absent | kept (refuted) | Name says no trunk. Line 74 only assert for that spec; junction count does not detect a trunk element. Keep. |
| `crates/rv2-kit/tests/screens/agent_spend_overview_amendment7_agent_spend_overview.rs` | `chart_has_no_y_axis_labels_and_the_budget_is_text_not_a_progress_bar` | trim | removed_feature_absent | kept (refuted) | Name says no y-axis labels. Line 81 sole assert for it; xlabel count==5 does not cover ylabel. Keep. |
| `crates/rv2-kit/tests/screens/assistant_persona_step.rs` | `persona_step_defaults_to_neutral_balanced_and_handover_on` | trim | over_specified | kept (refuted) | OR line is only check that name derives from website_domain (harbor-lane.com); no src hit for literal Harbor so derivation is logic. Deleting loses it. Tighten to one name, do not delete. |
| `crates/rv2-kit/tests/screens/company_register.rs` | `company_register_at_rest_shows_seven_headed_columns_and_ten_rows` | delete | duplicate_of_other_test | kept (refuted) | Different fixture register_at_rest: no nav sections, uses default. Twin uses rest_app with nav. Covers table-without-sidebar path. Not true dup. |
| `crates/rv2-kit/tests/screens/delegated_run_chat.rs` | `blank_prompts_do_not_send` | trim | duplicate_of_other_test | kept (refuted) | Twin steps_summary is different fn (workspace_chat.rs:190 vs delegated_run_chat/logic.rs:219). Not duplicate. Asserts real. |
| `crates/rv2-kit/tests/screens/file_library.rs` | `toolbar_stays_on_one_line_above_phone_width` | trim | over_specified | kept (refuted) | Trim to bare `flex-wrap: wrap;` always true: file-library.css has 5 other flex-wrap: wrap lines. Kills media-query check. Needs selector-scoped check instead. |
| `crates/rv2-kit/tests/screens/orchestrator_thread.rs` | `docked_decision_puts_one_option_in_the_tab_order_and_names_the_recommended_one` | trim | removed_feature_absent | kept (refuted) | "Recording voice note" is live string at src orchestrator_thread.rs:1008, conditional render. Absence assert guards that branch. |
| `crates/rv2-kit/tests/screens/settings_model_access.rs` | `model_access_renders_auto_explainer_and_key_masking_markup` | delete | duplicate_of_other_test | kept (refuted) | models_app only used here; feeds UNSORTED providers (custom first) and checks render puts Eurocloud before Lab endpoint. Twins use rest_providers/pure ordered(). Unique render-sort coverage. |
| `crates/rv2-kit/tests/screens/settings_model_access.rs` | `preferences_memory_off_and_empty_states_render` | trim | removed_feature_absent | kept (refuted) | "Switch to Auto" is live conditional string at settings_personal_preferences.rs:227. Absence = branch check with default_model auto. |
| `crates/rv2-kit/tests/screens/settings_workspace_security.rs` | `security_values_roundtrip_through_its_struct` | delete | cannot_fail | kept (refuted) | Calls product SessionLength::parse and as_str; only test of parse mapping in file. Can fail on parse regression. |
| `crates/rv2-kit/tests/screens/step_item_review.rs` | `sidebar_starts_folded_and_the_steps_stay_in_one_tablist` | trim | removed_feature_absent | kept (refuted) | "Main menu" is live aria-label at step_item_review.rs:541, conditional on sidebar open. Absence = folded check. |
| `crates/rv2-kit/tests/screens/workspace_chat.rs` | `the_dark_theme_draws_radios_and_checkboxes_without_native_appearance` | trim | over_specified | kept (refuted) | Selector text is only dark-theme-specific assert; appearance:none count>=3 matches anywhere. Dropping it loses the dark scoping. |
| `crates/rv2-kit/tests/screens/workspace_chat.rs` | `the_dark_theme_gives_every_control_edge_the_boundary_token` | trim | over_specified | kept (refuted) | Selector-list contains is only dark-scoped assert; other two match anywhere. Dropping it makes test not about dark theme. |
| `crates/rv2-kit/tests/screens/workspace_chat.rs` | `the_phone_work_area_is_out_of_the_layout_until_the_sheet_is_open` | trim | over_specified | kept (refuted) | css_block finds first `.kit-wc__work {` = base rule css:149, not phone media rule css:511. Proposed trim tests wrong block. |
| `crates/rv2-kit/tests/screens/workspace_chat.rs` | `workspace_brief_at_rest_lists_product_then_eight_fields_in_order_and_no_goal_field` | trim | removed_feature_absent | kept (refuted) | No-goal-field is in test name/claim; "Goal" label exists elsewhere in kit. Unsure, default keep. |
| `crates/rv2-ui/tests/catalogue.rs` | `a_ledger_names_its_rows_says_voided_in_words_and_foots_its_total` | trim | over_specified | kept (refuted) | th line 274 only place pinning figure-column text-end tabular-nums whitespace-nowrap (grep: no other hit). Cutting class loses figure alignment guard. Trim only if replaced w/ contains text-end/tabular-nums. |
| `tooling/xtask/tests/dockerfile.rs` | `the_dockerfile_keeps_no_hand_kept_manifest_list` | delete | removed_feature_absent | kept (refuted) | dockerfile::check (src/dockerfile.rs:20-38) only checks dockerignore reach + COPY . . before build; does not forbid per-member COPY .../Cargo.toml. Named twin does not cover. Only guard against manifest-list drift. |
| `tooling/xtask/tests/kit_reach.rs` | `the_real_kit_reports_the_board` | trim | over_specified | kept (refuted) | starts_with is only check that report resolves mount path against real kit and puts mount line first. Synthetic test (l.476) uses fixture, not real kit. kit_line checks cover kit lines not mount line/ordering. |
| `crates/rv2-a2ui-dioxus/tests/render.rs` | `many_bound_leaves_render_without_exposing_unreferenced_data` | trim | over_specified | trimmed | 10-iteration timing loop and println of full html; timings are printed never asserted, so the loop measures nothing that can fail |
| `crates/rv2-affect/tests/content.rs` | `successful_card_shows_its_result_block` | trim | over_specified | trimmed | assert!(html.contains("0.4s") \|\| html.contains("400ms")) is a disjunction: passes whichever unit appears |
| `crates/rv2-kit/tests/agents/run_checkpoint_rail.rs` | `current_node_is_filled_and_done_nodes_are_not` | trim | over_specified | trimmed | asserts exact `{\\n  background: var(--kit-accent);` formatting of the CSS rule |
| `crates/rv2-kit/tests/agents/tool_call_network_amendment10.rs` | `one_shape_rule_styles_the_pulse_and_the_mark_of_each_kind` | trim | over_specified | trimmed | pins selector newline form `.kit-tcn__pulse,\\n.kit-tcn__mark {` and `{` placement in format! |
| `crates/rv2-kit/tests/blocks/sales_metrics_panel.rs` | `ssr_sales_breakdowns_are_tables_with_name_and_value_columns` | trim | removed_feature_absent | trimmed | `!html.contains("kit-part")` guards 'breakdowns no longer render as part cards'; table and bar asserts are the real check |
| `crates/rv2-kit/tests/blocks/single_agent_dashboard.rs` | `each_card_shows_its_title_then_its_figures_then_its_open_control` | trim | cannot_fail | trimmed | `assert!(open > 0)` always holds: html[at..] starts with `<h3`, so aria-label cannot sit at offset 0 |
| `crates/rv2-kit/tests/components/agent_context_map_graphs.rs` | `active_contributors_are_counted_in_the_status_word` | trim | types_prove_it | trimmed | ends with let _ = ConflictOption{..} construction, no assertion; exists only to use an import |
| `crates/rv2-kit/tests/components/charge_phase_builder.rs` | `charge_totals_apply_discount_minimum_and_floor` | trim | types_prove_it | trimmed | final line let _ = Recurrence::Once; no assertion |
| `crates/rv2-kit/tests/components/charge_phase_builder.rs` | `line_table_header_reads_name_recurrence_amount_with_no_timing_head` | trim | removed_feature_absent | trimmed | !html.contains(">Timing<") asserts removed timing header stays gone |
| `crates/rv2-kit/tests/components/connector_picker.rs` | `connectors_count_and_group_the_sample` | trim | types_prove_it | trimmed | final line let _: Option<&Connector> = list.first(); type annotation only |
| `crates/rv2-kit/tests/components/connector_settings_card.rs` | `settings_validates_scheme_and_host` | trim | types_prove_it | trimmed | let _ = ConnectorValues::default(); constructs default, asserts nothing |
| `crates/rv2-kit/tests/components/decision_review_queue.rs` | `decision_queue_body_fills_the_card_so_each_region_scrolls_inside_it` | trim | over_specified | trimmed | pins calc(var(--kit-space-6) + var(--kit-space-1)) literal padding token inside .kit-drq__content |
| `crates/rv2-kit/tests/components/file_drop_area.rs` | `file_rejection_checks_type_then_size` | trim | types_prove_it | trimmed | final line let _ = ItemState::Queued; no assertion |
| `crates/rv2-kit/tests/components/fill_in_prompt_templates.rs` | `prompt_blanks_parse_repeat_and_substitute` | trim | types_prove_it | trimmed | let _ = Template{..} struct literal with no assertion |
| `crates/rv2-kit/tests/components/main.rs` | `two_agents_editing_one_file_is_a_conflict_until_one_moves_on` | trim | types_prove_it | trimmed | trailing let _ = Change{..} construction, no assertion; in mod territory |
| `crates/rv2-kit/tests/components/metric_trend_card.rs` | `trend_card_ranks_and_signs` | trim | duplicate_of_other_test | trimmed | L11-12 change_chip(-3.0)/(3.0) asserts duplicate change_chip_signs_the_change_and_picks_its_tone L239-243; ranked_indices part is unique. Cut L11-12. |
| `crates/rv2-kit/tests/components/model_selector.rs` | `model_bars_clamp_and_router_text` | trim | duplicate_of_other_test | trimmed | L49-56 first_token_text asserts identical to effort_scales_the_first_token_estimate_only_while_thinking L165-174. Cut L49-56, keep bars_filled and price_text. |
| `crates/rv2-kit/tests/components/multi_select_lookup_multi_select_lookup_list.rs` | `approver_list_scrolls_inside_a_fixed_maximum_height` | trim | duplicate_of_other_test | trimmed | max-height part duplicates multi_select_list_is_a_grid_of_whole_rows_that_snaps_between_them (multi_select_lookup.rs:165-172, asserts exact max-height calc). Keep overflow: auto check only. |
| `crates/rv2-kit/tests/components/run_control_composer.rs` | `run_control_marks_the_first_queued_message_as_next` | trim | over_specified | trimmed | L24 'Stop</button>' \|\| 'kit-rcc__stop' disjunction passes on either; pin one selector. |
| `crates/rv2-kit/tests/components/run_time_window.rs` | `identity_index_is_stable_and_within_six_marks` | trim | cannot_fail | trimmed | L419 assert_eq!(index, identity_index(same input)) compares a call to itself. Keep range check L420. |
| `crates/rv2-kit/tests/components/sheet_grid.rs` | `sheet_renders_grid_roles` | trim | duplicate_of_other_test | trimmed | L131 !contains('Add row') duplicates read_only_grid_drops_add_row L325. Keep role=grid. |
| `crates/rv2-kit/tests/components/source_linked_answer.rs` | `passage_marks_shared_words_and_exact_phrase_wins` | trim | duplicate_of_other_test | trimmed | L193-195 exact-phrase case duplicates explicit_exact_phrase_is_the_only_marked_text L44-56. Keep shared-words assert. |
| `crates/rv2-kit/tests/components/task_relay_playback.rs` | `identity_mark_shape_is_stable_and_in_range` | trim | cannot_fail | trimmed | L385 assert_eq!(mark_shape(x), mark_shape(x)) compares a call to itself. Keep L386 range check. |
| `crates/rv2-kit/tests/illustrations/agent_handover_scene.rs` | `the_mark_is_stable_for_an_id_and_stays_in_range` | trim | cannot_fail | trimmed | L20 assert_eq!(mark, agent_mark(same id)) compares a call to itself. Keep range asserts L21-22. |
| `crates/rv2-kit/tests/illustrations/frosted_folder_mark.rs` | `folder_at_rest_draws_one_folder_with_a_shadow_and_no_neutral_dark_shape` | trim | removed_feature_absent | trimmed | frosted_folder_mark.rs:43 assert!(!html.contains("--kit-folder-size")); CSS var absent from src (grep 0 hits) |
| `crates/rv2-kit/tests/illustrations/task_branch_scene.rs` | `branch_scene_only_the_role_split_chip_sits_on_a_connector` | trim | removed_feature_absent | trimmed | task_branch_scene.rs:113 assert!(!html.contains("kit-branch__link--split-")); prefix absent from src (grep 0 hits) |
| `crates/rv2-kit/tests/motion/glow_floor_backdrop.rs` | `glow_at_rest_draws_one_field_in_two_layers_and_no_content` | trim | removed_feature_absent | trimmed | glow_floor_backdrop.rs:110 assert!(!html.contains("kit-glow__blob")); class absent from src (grep 0 hits) |
| `crates/rv2-kit/tests/screens/file_library.rs` | `rest_page_shows_four_folder_cards_and_four_template_cards` | trim | cannot_fail | trimmed | assert_eq!(rest_folders().len(),4) and rest_templates().len(),4 check the fixture, not product code. |
| `crates/rv2-kit/tests/screens/knowledge_source_step.rs` | `knowledge_count_line_and_steps` | trim | types_prove_it | trimmed | `let _row = PreviewSource { domain, status }` only constructs the struct to compile. Other asserts (count_line, step_state, label) are real. |
| `crates/rv2-kit/tests/screens/orchestrator_thread.rs` | `option_keys_map_digits_to_options_in_range` | trim | types_prove_it | trimmed | `let _ = Connection::Online;` is a compile-only line. |
| `crates/rv2-kit/tests/screens/orchestrator_thread.rs` | `thread_column_is_fifty_eight_percent_wide_and_centred` | trim | over_specified | trimmed | css.contains(".kit-ot__col {\\n  width: 58%;\\n  margin-inline: auto;\\n}") pins a full multi-line block including whitespace. |
| `crates/rv2-kit/tests/screens/step_item_review.rs` | `flagged_row_carries_the_badge_and_is_the_selected_row` | trim | cannot_fail | trimmed | assert!(row > 0) on a find() result that expect() already guarantees; passes unless match is at byte 0, which the preceding text makes impossible. |
| `crates/rv2-ui/tests/catalogue.rs` | `a_tally_keeps_the_exact_number_as_text_and_hides_the_counter` | trim | over_specified | trimmed | pins full <span class="rv2-tally-text"> markup, catalogue.rs:22 |
| `crates/rv2-ui/tests/consent_footer.rs` | `multiple_component_mounts_load_one_canonical_script_and_stylesheet` | trim | cannot_fail | trimmed | consent_footer.rs:44-45 assert !CONSENT_FOOTER_JS/CSS.is_empty() on include_str constants; no behaviour under test |
