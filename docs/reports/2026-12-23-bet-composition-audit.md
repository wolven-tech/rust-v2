# Bet composition audit

Date: 2026-12-23 (run 2026-12-24). Scope: the eight product bets started from
rust-v2, audited against the composition gate in
[ADR 006](../architecture/006-rv2-shadcn-and-library-index.md) ("Retrofit").

## Summary

No routed page in any bet mounts a prebuilt rv2-kit, rv2-shadcn or
rv2-affect screen or block: 139 pages across 8 bets, every one with prebuilt
count 0, so every one fails condition 1. None of the bets has the compose
checks or `.husky/pre-push`. Five lack rv2-kit, rv2-affect and `tooling/isa`
as well; all eight lack rv2-shadcn.

| bet | ref | pages | adopt beads | waive beads | missing foundation |
|---|---|---|---|---|---|
| aplaceahead | `origin/main@a32a0e2d826b9e5add38f69f0a0e49579be36779` | 34 | 33 | 1 | rv2-kit, rv2-affect, rv2-shadcn, tooling/isa, compose checks, .husky/pre-push |
| edit-scope-ledger-uk | `origin/main@51eb7e043730dc6ec9f781e59b71b201cc35cc54` | 16 | 14 | 2 | rv2-kit, rv2-affect, rv2-shadcn, tooling/isa, compose checks, .husky/pre-push |
| sponsor-ledger-uk | `origin/main@69c041fc46e67a8e4a077b7dae03f7a5ba2e5601` | 10 | 9 | 1 | rv2-kit, rv2-affect, rv2-shadcn, tooling/isa, compose checks, .husky/pre-push |
| ready-play-days | `ready-play-days/main@bcd663929702a39222d6519f04911011032b2ae7` | 22 | 20 | 2 | rv2-kit, rv2-affect, rv2-shadcn, tooling/isa, compose checks, .husky/pre-push |
| signoff-cms | `origin/main@7cba4cf0bdc6ff1042e326a15c5b1dd4911a5e2d` | 17 | 17 | 0 | rv2-shadcn, compose checks, .husky/pre-push |
| huddleboard | `origin/main@9be1677ba06a03dfa02cdf04938d6eb5e8b8cc84` | 20 | 20 | 0 | rv2-shadcn, compose checks, .husky/pre-push |
| wolventech-property | `origin/main@7a778fe68f676928c83e88144134207acae48139` | 13 | 12 | 1 | rv2-shadcn, compose checks, .husky/pre-push |
| property-offer-evidence | `origin/main@8eda24c8d3a2fac07f75f3a7b1bff0fb156cf351` | 7 | 7 | 0 | rv2-kit, rv2-affect, rv2-shadcn, tooling/isa, compose checks, .husky/pre-push |

Each bet also has one `<bet>: sync rust-v2 foundation` bead, which blocks all
of that bet's page beads: 147 open beads in all. No app in any bet printed
`no router`, and no bet was skipped.

## Method

- Each bet is its main checkout under `founder-mode/` (`git rev-parse
  --git-common-dir` equals `--git-dir`), not the `-uk-park` or `-site`
  worktrees. `timeout 300 git fetch` ran against the remote audited.
- **Which remote.** Seven bets push the product to `origin`, so they are
  audited at `origin/main`. ready-play-days keeps rust-v2 itself as `origin`
  (`git@github.com:wolven-tech/rust-v2.git`) and pushes the product to a
  remote named `ready-play-days`, so it is audited at
  `ready-play-days/main`. Its `origin/main` is rust-v2's own main, which
  `compose --report` refuses, naming the other remotes. The default
  branch is `main` for every audited remote, from
  `git ls-remote --symref <remote> HEAD`.
- `rv2-isa compose --report <bet> --rev <remote>/main` read each tree
  through `git ls-tree` and `git show`, never the working tree, with the
  binary built from `feat/ui-library-index`. The module walk honours
  `#[path]`, which aplaceahead's `apps/app/src/workboard/migration/model.rs`
  uses, and a repository with `foundation.toml` is a fork whatever its
  origin.
- The missing-foundation lists come from the report's first line, computed
  by the tool.
- Beads were created from the reports, deduped by exact title against
  `cn list --toon --all` of each store. `cn sync` was never run.
  ready-play-days's `.chronis` links to the shared `founder-mode/.chronis`,
  so its beads are in that store, told apart by the `ready-play-days:`
  prefix. A read-only rerun of the dedupe against every store reported 0
  left to create.
- **Replaced beads.** ready-play-days was first audited at `origin/main`
  (`aa1ec5b`, rust-v2's main). The 13 page beads made from that report are
  closed with the reason "audited rust-v2 main by mistake; replaced" and
  stay in the store. The dedupe ignores them, so a page with the same title
  in the product report got a new bead. The sync bead was kept, with its
  description rewritten for the product ref.

## Reading the beads

- **The key in an adopt bead is a suggestion.** It is the top
  `Library::search` candidate for a query made of the page's doc sentence,
  its route's static segments and the words of its component name, to be
  confirmed or replaced at adopt time with `rv2-isa find`. Several were poor
  fits with the ranking the audit ran on: `/login` ranked rv2-kit's
  `SettingsProfile` above the shadcn login blocks, and `/kit` ranked
  `SettingsProfile` too. The ranking now puts exact root names first and a
  login block in the top three for "sign in". A page with no candidate gets
  `adopt a prebuilt screen or block on <route>`.
- **Gallery pages copied from rust-v2.** `/kit`, `/motion`, `/a2ui`,
  `/components` and `/components/:slug` in huddleboard and signoff-cms (and
  `/motion` elsewhere) are rust-v2's own gallery. The `gallery` waiver holds
  only in rust-v2 itself (origin rust-v2 and no `foundation.toml`), so in a
  bet these pages are either removed during the sync or made to adopt a
  screen. That call belongs to the sync bead.
- **Waive beads.** A route that qualifies for a waiver by path alone gets
  `waive <kind> on <route>` instead of an adopt bead: `/privacy` and `/terms`
  (`legal`) and the catch-all `/:..segments` (`not-found`). The `legal`
  waiver also requires that the page mounts no interactive rv2 component.
  The report does not show that, so the bead's first criterion is to check
  it. `/terms/draft-2026-09-11` in sponsor-ledger-uk is not a legal path and
  gets an adopt bead.
- **The sync bead's first criterion** is the founder's authorisation to
  migrate an existing repository, which
  `place-product-bets/references/rust-v2-starter.md` requires.

## Per bet

Each section lists the report row for every routed page, then the store's
beads for that bet as `cn list --toon --all` printed them after creation.
`|` in a cell is escaped.

### aplaceahead

Ref `origin/main@a32a0e2d826b9e5add38f69f0a0e49579be36779`. Missing foundation: rv2-kit, rv2-affect, rv2-shadcn, tooling/isa, compose checks, .husky/pre-push.

| app | route | page | closure | prebuilt | raw | top 3 candidates |
|---|---|---|---|---|---|---|
| apps/app | `/` | Dashboard | Dashboard | 0 | 3 | rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-shadcn::blocks::dashboard_01::Dashboard01 |
| apps/app | `/posts` | Posts | Posts, PostCard | 0 | 8 | rv2-kit::screens::agent_memory_manager::AgentMemoryManager, rv2-kit::screens::agent_roster::AgentRoster, rv2-kit::screens::decision_queue::DecisionQueue |
| apps/app | `/posts/:id` | PostDetail | PostDetail, PostBody | 0 | 1 | rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-kit::screens::agent_memory_manager::AgentMemoryManager, rv2-kit::screens::agent_run_timeline::AgentRunTimeline |
| apps/app | `/login` | Login | Login | 0 | 3 | rv2-kit::screens::settings_profile::SettingsProfile, rv2-shadcn::blocks::login_01::Login01, rv2-shadcn::blocks::login_02::Login02 |
| apps/hiring | `/` | Shell | Shell, App, Colophon, Masthead, Rail, Results, DashboardView, Empty, Entry, Legend, Table, Toolbar, ExportButton, TableRow, Mark, Actions, Chips, Depth, Openings, RoleLine, PanelCard, BreakdownPanel, CountPanel, ListPanel, OpenInRegister, Essentials, Litmus, Register_Facets, Toggles, Facet, FacetBox, AxisBlock, FreeText | 0 | 166 | rv2-shadcn::blocks::sidebar_07::Sidebar07, rv2-shadcn::blocks::sidebar_08::Sidebar08, rv2-shadcn::blocks::sidebar_16::Sidebar16 |
| apps/web | `/hmo-deal-appraisal` | HmoGuide | HmoGuide, Seo | 0 | 87 | — |
| apps/web | `/guides` | Guides | Guides, GuideSeo | 0 | 54 | — |
| apps/web | `/market-view` | MarketView | MarketView | 0 | 91 | rv2-kit::screens::company_register::CompanyRegister, rv2-kit::screens::run_handoff_review::RunHandoffReview |
| apps/web | `/guides/choosing-estate-agents` | EstateAgentGuide | EstateAgentGuide, GuidePage, GuideSeo | 0 | 56 | rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-kit::screens::agent_action_log::AgentActionLog, rv2-kit::screens::agent_roster::AgentRoster |
| apps/web | `/guides/new-build-developers` | DeveloperGuide | DeveloperGuide, GuidePage, GuideSeo | 0 | 56 | rv2-kit::screens::agent_roster::AgentRoster, rv2-kit::screens::agent_skill_library::AgentSkillLibrary, rv2-kit::screens::agent_task_list::AgentTaskList |
| apps/web | `/guides/mortgage-brokers` | MortgageGuide | MortgageGuide, GuidePage, GuideSeo | 0 | 56 | — |
| apps/web | `/guides/bridging-finance` | BridgingGuide | BridgingGuide, GuidePage, GuideSeo | 0 | 56 | — |
| apps/web | `/guides/total-property-costs` | CostGuide | CostGuide, GuidePage, GuideSeo | 0 | 56 | — |
| apps/web | `/guides/buy-rent-purchase-options` | AcquisitionGuide | AcquisitionGuide, GuidePage, GuideSeo | 0 | 56 | — |
| apps/web | `/guides/property-data-and-privacy` | DataGuide | DataGuide, GuidePage, GuideSeo | 0 | 56 | rv2-kit::screens::settings_privacy_controls::SettingsPrivacyControls, rv2-kit::screens::agent_memory_manager::AgentMemoryManager, rv2-kit::screens::agent_roster::AgentRoster |
| apps/web | `/guides/listing-pages-for-professionals` | ProfessionalGuide | ProfessionalGuide, GuidePage, GuideSeo | 0 | 56 | rv2-kit::screens::agent_task_list::AgentTaskList, rv2-kit::screens::agent_memory_manager::AgentMemoryManager, rv2-kit::screens::agent_roster::AgentRoster |
| apps/web | `/property-deal-calculator` | PropertyCalculator | PropertyCalculator, CheckedPropertyPicker, DealField, Seo | 0 | 83 | — |
| apps/web | `/property-research` | PropertyResearchIndex | PropertyResearchIndex, LadderGuide, PropertyRow, ResearchStyles, ResearchSeo, Status | 0 | 87 | rv2-kit::screens::run_handoff_review::RunHandoffReview |
| apps/web | `/property-research/barnes-road-frimley` | BarnesResearch | BarnesResearch, PropertyResearchPage, LadderAssessment, Citation, ResearchStyles, Status, ResearchSeo | 0 | 104 | — |
| apps/web | `/property-research/fowler-close-earley` | FowlerResearch | FowlerResearch, PropertyResearchPage, LadderAssessment, Citation, ResearchStyles, Status, ResearchSeo | 0 | 104 | — |
| apps/web | `/property-research/roycroft-lane-finchampstead` | RoycroftResearch | RoycroftResearch, PropertyResearchPage, LadderAssessment, Citation, ResearchStyles, Status, ResearchSeo | 0 | 104 | — |
| apps/web | `/property-research/mawbray-close-lower-earley` | MawbrayResearch | MawbrayResearch, PropertyResearchPage, LadderAssessment, Citation, ResearchStyles, Status, ResearchSeo | 0 | 104 | — |
| apps/web | `/property-research/upper-weybourne-lane-farnham` | WeybourneResearch | WeybourneResearch, PropertyResearchPage, LadderAssessment, Citation, ResearchStyles, Status, ResearchSeo | 0 | 104 | — |
| apps/web | `/no-deposit-mortgage-calculator` | DepositGuide | DepositGuide, DepositComparison, Seo, DepositField | 0 | 147 | — |
| apps/web | `/compare-three-family-homes` | ProductWorksheet | ProductWorksheet | 0 | 2 | rv2-kit::screens::agent_task_board::AgentTaskBoard |
| apps/web | `/` | Home | Home, Seo | 0 | 47 | rv2-kit::screens::ai_workspace_home::AiWorkspaceHome |
| apps/web | `/school-first-home-search` | Schools | Schools, SchoolSources, Seo | 0 | 63 | rv2-kit::screens::ai_workspace_home::AiWorkspaceHome, rv2-kit::screens::agent_action_log::AgentActionLog, rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue |
| apps/web | `/moving-house-in-year-school-admissions` | InYearSchool | InYearSchool, Seo | 0 | 34 | rv2-kit::screens::agent_task_board::AgentTaskBoard, rv2-kit::screens::settings_profile::SettingsProfile, rv2-kit::screens::team_run_waterfall::TeamRunWaterfall |
| apps/web | `/our-method` | Method | Method, Seo | 0 | 18 | — |
| apps/web | `/privacy` | Privacy | Privacy, Seo | 0 | 25 | rv2-kit::screens::settings_privacy_controls::SettingsPrivacyControls |
| apps/web | `/calculator` | Calculator | Calculator, Field, MethodNotes, Results, WorkedExample, Seo, ReturnComparison, ScenarioSummary | 0 | 254 | — |
| apps/web | `/apps` | Apps | Apps, Seo | 0 | 6 | rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue, rv2-kit::screens::assistant_start_page::AssistantStartPage, rv2-kit::screens::autonomy_settings::AutonomySettings |
| apps/web | `/apps/ios` | Ios | Ios, MobileStatus, Seo | 0 | 6 | rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue, rv2-kit::screens::assistant_start_page::AssistantStartPage, rv2-kit::screens::autonomy_settings::AutonomySettings |
| apps/web | `/apps/android` | Android | Android, MobileStatus, Seo | 0 | 6 | rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue, rv2-kit::screens::assistant_start_page::AssistantStartPage, rv2-kit::screens::autonomy_settings::AutonomySettings |

| id | title | status | blocked by |
|---|---|---|---|
| t-5ca89c | aplaceahead: adopt rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard on apps/app /posts/:id | open | t-3e4c9d |
| t-2902a0 | aplaceahead: adopt a prebuilt screen or block on apps/web /calculator | open | t-3e4c9d |
| t-1f3694 | aplaceahead: adopt a prebuilt screen or block on apps/web /property-research/upper-weybourne-lane-farnham | open | t-3e4c9d |
| t-620202 | aplaceahead: adopt a prebuilt screen or block on apps/web /our-method | open | t-3e4c9d |
| t-16f5c1 | aplaceahead: adopt a prebuilt screen or block on apps/web /guides/bridging-finance | open | t-3e4c9d |
| t-cd131f | aplaceahead: adopt rv2-kit::screens::settings_profile::SettingsProfile on apps/app /login | open | t-3e4c9d |
| t-4041b9 | aplaceahead: adopt rv2-kit::screens::agent_roster::AgentRoster on apps/web /guides/new-build-developers | open | t-3e4c9d |
| t-45fbb3 | aplaceahead: adopt rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue on apps/web /apps | open | t-3e4c9d |
| t-1f9f6f | aplaceahead: adopt a prebuilt screen or block on apps/web /hmo-deal-appraisal | open | t-3e4c9d |
| t-157cce | aplaceahead: adopt a prebuilt screen or block on apps/web /guides | open | t-3e4c9d |
| t-9b824b | aplaceahead: adopt a prebuilt screen or block on apps/web /guides/mortgage-brokers | open | t-3e4c9d |
| t-da7eb0 | aplaceahead: adopt rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue on apps/web /apps/ios | open | t-3e4c9d |
| t-7d67cf | aplaceahead: adopt a prebuilt screen or block on apps/web /property-research/fowler-close-earley | open | t-3e4c9d |
| t-2e6571 | aplaceahead: adopt rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue on apps/web /apps/android | open | t-3e4c9d |
| t-fbba50 | aplaceahead: adopt rv2-kit::screens::settings_privacy_controls::SettingsPrivacyControls on apps/web /guides/property-data-and-privacy | open | t-3e4c9d |
| t-ee14ac | aplaceahead: adopt rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard on apps/app / | open | t-3e4c9d |
| t-a5cb3c | aplaceahead: adopt a prebuilt screen or block on apps/web /guides/total-property-costs | open | t-3e4c9d |
| t-ab746b | aplaceahead: adopt a prebuilt screen or block on apps/web /guides/buy-rent-purchase-options | open | t-3e4c9d |
| t-3e4c9d | aplaceahead: sync rust-v2 foundation | open | — |
| t-23844b | aplaceahead: adopt a prebuilt screen or block on apps/web /property-research/roycroft-lane-finchampstead | open | t-3e4c9d |
| t-8cd881 | aplaceahead: adopt rv2-kit::screens::agent_memory_manager::AgentMemoryManager on apps/app /posts | open | t-3e4c9d |
| t-07220a | aplaceahead: adopt rv2-kit::screens::ai_workspace_home::AiWorkspaceHome on apps/web /school-first-home-search | open | t-3e4c9d |
| t-51ab54 | aplaceahead: adopt rv2-kit::screens::agent_task_board::AgentTaskBoard on apps/web /compare-three-family-homes | open | t-3e4c9d |
| t-ce1086 | aplaceahead: adopt rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard on apps/web /guides/choosing-estate-agents | open | t-3e4c9d |
| t-6f0651 | aplaceahead: adopt rv2-shadcn::blocks::sidebar_07::Sidebar07 on apps/hiring / | open | t-3e4c9d |
| t-1c5adb | aplaceahead: adopt a prebuilt screen or block on apps/web /property-deal-calculator | open | t-3e4c9d |
| t-730df5 | aplaceahead: adopt a prebuilt screen or block on apps/web /property-research/mawbray-close-lower-earley | open | t-3e4c9d |
| t-abee78 | aplaceahead: adopt rv2-kit::screens::agent_task_list::AgentTaskList on apps/web /guides/listing-pages-for-professionals | open | t-3e4c9d |
| t-a12106 | aplaceahead: adopt a prebuilt screen or block on apps/web /no-deposit-mortgage-calculator | open | t-3e4c9d |
| t-1e1715 | aplaceahead: adopt rv2-kit::screens::run_handoff_review::RunHandoffReview on apps/web /property-research | open | t-3e4c9d |
| t-a78eb9 | aplaceahead: adopt rv2-kit::screens::agent_task_board::AgentTaskBoard on apps/web /moving-house-in-year-school-admissions | open | t-3e4c9d |
| t-b7644a | aplaceahead: adopt rv2-kit::screens::company_register::CompanyRegister on apps/web /market-view | open | t-3e4c9d |
| t-798ba5 | aplaceahead: waive legal on apps/web /privacy | open | t-3e4c9d |
| t-485713 | aplaceahead: adopt a prebuilt screen or block on apps/web /property-research/barnes-road-frimley | open | t-3e4c9d |
| t-73d501 | aplaceahead: adopt rv2-kit::screens::ai_workspace_home::AiWorkspaceHome on apps/web / | open | t-3e4c9d |

### edit-scope-ledger-uk

Ref `origin/main@51eb7e043730dc6ec9f781e59b71b201cc35cc54`. Missing foundation: rv2-kit, rv2-affect, rv2-shadcn, tooling/isa, compose checks, .husky/pre-push.

| app | route | page | closure | prebuilt | raw | top 3 candidates |
|---|---|---|---|---|---|---|
| apps/app | `/?:..query` | Workspace | Workspace, AcceptedDraftReceiptCard, Measurement, PurchaseAccount, CheckInput, CompletionReceiptCard, DevStyles, DraftUndoBar, MoneyInput, NumberInput, QuoteSlate, ScopeLintPanel, SectionShell, StageLink, TextArea, TextInput, TimeInput, ScopeLintFindingRow, QuoteRows | 0 | 389 | rv2-kit::screens::ai_workspace_home::AiWorkspaceHome, rv2-kit::screens::settings_workspace_general::SettingsWorkspaceGeneral, rv2-kit::screens::settings_workspace_security::SettingsWorkspaceSecurity |
| apps/mobile | `/` | App | App, MobileDraftUndoBar, MobileScopeLint, NumberField, QuoteSummary, SectionTitle, TextArea, TextField, ToggleRow, PurchasePanel, MobileScopeLintFindingRow | 0 | 161 | rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue, rv2-kit::screens::assistant_start_page::AssistantStartPage, rv2-kit::screens::autonomy_settings::AutonomySettings |
| apps/web | `/apps` | Apps | Apps, Discovery | 0 | 44 | rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue, rv2-kit::screens::assistant_start_page::AssistantStartPage, rv2-kit::screens::autonomy_settings::AutonomySettings |
| apps/web | `/apps/ios` | IosApp | IosApp, Discovery | 0 | 44 | rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue, rv2-kit::screens::assistant_start_page::AssistantStartPage, rv2-kit::screens::autonomy_settings::AutonomySettings |
| apps/web | `/apps/android` | AndroidApp | AndroidApp, Discovery | 0 | 44 | rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue, rv2-kit::screens::assistant_start_page::AssistantStartPage, rv2-kit::screens::autonomy_settings::AutonomySettings |
| apps/web | `/video-edit-change-request-template` | ProductWorksheet | ProductWorksheet | 0 | 3 | rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue, rv2-kit::screens::agent_roster::AgentRoster |
| apps/web | `/` | Home | Home, AnswerFact, BreakdownRow, FaqItem, OfferColumn, ScopeSpine, StructuredData | 0 | 100 | rv2-kit::screens::ai_workspace_home::AiWorkspaceHome |
| apps/web | `/guide` | Guide | Guide, ArticleHeader, StructuredData | 0 | 109 | — |
| apps/web | `/guide/revision-allowance` | RevisionAllowance | RevisionAllowance | 0 | 0 | — |
| apps/web | `/guide/scope-change-trigger` | ScopeChangeTrigger | ScopeChangeTrigger | 0 | 0 | — |
| apps/web | `/guide/handoff-evidence` | HandoffEvidence | HandoffEvidence | 0 | 0 | rv2-kit::screens::run_handoff_review::RunHandoffReview |
| apps/web | `/guide/caption-delivery` | CaptionDelivery | CaptionDelivery, ArticleHeader | 0 | 37 | — |
| apps/web | `/example` | Example | Example, ArticleHeader, StructuredData | 0 | 78 | — |
| apps/web | `/about` | About | About, ArticleHeader | 0 | 48 | — |
| apps/web | `/privacy` | Privacy | Privacy, ArticleHeader | 0 | 65 | rv2-kit::screens::settings_privacy_controls::SettingsPrivacyControls |
| apps/web | `/terms` | Terms | Terms, ArticleHeader | 0 | 50 | — |

| id | title | status | blocked by |
|---|---|---|---|
| t-1dad14 | edit-scope-ledger-uk: adopt rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue on apps/web /apps/ios | open | t-d35483 |
| t-cc8f05 | edit-scope-ledger-uk: adopt a prebuilt screen or block on apps/web /guide/caption-delivery | open | t-d35483 |
| t-572a6d | edit-scope-ledger-uk: adopt a prebuilt screen or block on apps/web /about | open | t-d35483 |
| t-270408 | edit-scope-ledger-uk: adopt a prebuilt screen or block on apps/web /example | open | t-d35483 |
| t-d35483 | edit-scope-ledger-uk: sync rust-v2 foundation | open | — |
| t-f0f1fc | edit-scope-ledger-uk: adopt rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue on apps/web /apps/android | open | t-d35483 |
| t-87b1f4 | edit-scope-ledger-uk: waive legal on apps/web /privacy | open | t-d35483 |
| t-c626f3 | edit-scope-ledger-uk: adopt rv2-kit::screens::ai_workspace_home::AiWorkspaceHome on apps/app /?:..query | open | t-d35483 |
| t-48568a | edit-scope-ledger-uk: adopt a prebuilt screen or block on apps/web /guide/revision-allowance | open | t-d35483 |
| t-00003f | edit-scope-ledger-uk: adopt rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue on apps/mobile / | open | t-d35483 |
| t-34fd0f | edit-scope-ledger-uk: adopt a prebuilt screen or block on apps/web /guide | open | t-d35483 |
| t-376004 | edit-scope-ledger-uk: adopt rv2-kit::screens::run_handoff_review::RunHandoffReview on apps/web /guide/handoff-evidence | open | t-d35483 |
| t-b97fc9 | edit-scope-ledger-uk: adopt rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue on apps/web /apps | open | t-d35483 |
| t-3b317c | edit-scope-ledger-uk: waive legal on apps/web /terms | open | t-d35483 |
| t-d65f84 | edit-scope-ledger-uk: adopt a prebuilt screen or block on apps/web /guide/scope-change-trigger | open | t-d35483 |
| t-a8b414 | edit-scope-ledger-uk: adopt rv2-kit::screens::ai_workspace_home::AiWorkspaceHome on apps/web / | open | t-d35483 |
| t-427f3a | edit-scope-ledger-uk: adopt rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue on apps/web /video-edit-change-request-template | open | t-d35483 |

### sponsor-ledger-uk

Ref `origin/main@69c041fc46e67a8e4a077b7dae03f7a5ba2e5601`. Missing foundation: rv2-kit, rv2-affect, rv2-shadcn, tooling/isa, compose checks, .husky/pre-push.

| app | route | page | closure | prebuilt | raw | top 3 candidates |
|---|---|---|---|---|---|---|
| apps/app | `/` | Root | Root, App, CalculationPreview, FieldGroup, NumberInput, TextInput, DraftStatus, Measurement, PaidPackWorkspace, GrantedPack, LockedPack, CheckControl, DocketSection, IssueRow, LocalTextArea, LocalTextInput, PremiumPackDocument, RoutingStep, PrintDisclaimer, PrintHeader, PrintMetric, PrintRow, PrintState, PrintTextBlock, Explanation, LedgerNumber | 0 | 238 | — |
| apps/mobile | `/` | App | App, NumberField, PackSummary, ReceiptStatus, SectionTitle, TextArea, TextField, ToggleRow | 0 | 82 | rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue, rv2-kit::screens::assistant_start_page::AssistantStartPage, rv2-kit::screens::autonomy_settings::AutonomySettings |
| apps/web | `/newsletter-sponsor-recap-template` | ProductWorksheet | ProductWorksheet | 0 | 3 | — |
| apps/web | `/` | Home | Home, Evidence, FaqSection, Hero, HowItWorks, Method, Offer, PackAnatomy, WorkedExample, ArithmeticLine, PackPart, OfferItem, FormulaRow, ProcessStep, MiniNumber, FaqItem, EvidenceCard | 0 | 139 | rv2-kit::screens::ai_workspace_home::AiWorkspaceHome |
| apps/web | `/knowledge` | KnowledgeCenter | KnowledgeCenter, FolioIndex, KnowledgeBoundary, KnowledgeGlossary, KnowledgeHero, KnowledgeShell, SituationIndex, SituationLink, Breadcrumb, GlossaryTerm, GuideIndexRow | 0 | 71 | rv2-kit::screens::knowledge_source_step::KnowledgeSourceStep |
| apps/web | `/knowledge/:slug` | KnowledgeGuide | KnowledgeGuide, GuideHero, GuideNext, GuideRegister, GuideSectionView, KnowledgeNotFound, KnowledgeShell, Breadcrumb | 0 | 79 | rv2-kit::screens::knowledge_source_step::KnowledgeSourceStep |
| apps/web | `/about` | About | About | 0 | 27 | — |
| apps/web | `/contact` | Contact | Contact | 0 | 8 | — |
| apps/web | `/terms/draft-2026-09-11` | DraftTerms | DraftTerms, TermsSection | 0 | 25 | rv2-kit::screens::autonomous_run_workspace::AutonomousRunWorkspace, rv2-kit::screens::delegated_run_chat::DelegatedRunChat |
| apps/web | `/privacy` | Privacy | Privacy, PrivacySection | 0 | 10 | rv2-kit::screens::settings_privacy_controls::SettingsPrivacyControls |

| id | title | status | blocked by |
|---|---|---|---|
| t-2708fd | sponsor-ledger-uk: adopt a prebuilt screen or block on apps/web /contact | open | t-1d5f26 |
| t-1d5f26 | sponsor-ledger-uk: sync rust-v2 foundation | open | — |
| t-f5d01a | sponsor-ledger-uk: adopt rv2-kit::screens::knowledge_source_step::KnowledgeSourceStep on apps/web /knowledge/:slug | open | t-1d5f26 |
| t-6d8377 | sponsor-ledger-uk: waive legal on apps/web /privacy | open | t-1d5f26 |
| t-4c4409 | sponsor-ledger-uk: adopt rv2-kit::screens::autonomous_run_workspace::AutonomousRunWorkspace on apps/web /terms/draft-2026-09-11 | open | t-1d5f26 |
| t-a1032d | sponsor-ledger-uk: adopt a prebuilt screen or block on apps/app / | open | t-1d5f26 |
| t-876622 | sponsor-ledger-uk: adopt rv2-kit::screens::ai_workspace_home::AiWorkspaceHome on apps/web / | open | t-1d5f26 |
| t-07a226 | sponsor-ledger-uk: adopt a prebuilt screen or block on apps/web /newsletter-sponsor-recap-template | open | t-1d5f26 |
| t-e57154 | sponsor-ledger-uk: adopt a prebuilt screen or block on apps/web /about | open | t-1d5f26 |
| t-19fbe8 | sponsor-ledger-uk: adopt rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue on apps/mobile / | open | t-1d5f26 |
| t-eb3b3b | sponsor-ledger-uk: adopt rv2-kit::screens::knowledge_source_step::KnowledgeSourceStep on apps/web /knowledge | open | t-1d5f26 |

### ready-play-days

Ref `ready-play-days/main@bcd663929702a39222d6519f04911011032b2ae7`. Missing foundation: rv2-kit, rv2-affect, rv2-shadcn, tooling/isa, compose checks, .husky/pre-push.

| app | route | page | closure | prebuilt | raw | top 3 candidates |
|---|---|---|---|---|---|---|
| apps/app | `/` | Dashboard | Dashboard | 0 | 1 | rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-shadcn::blocks::dashboard_01::Dashboard01 |
| apps/app | `/posts` | Posts | Posts, PostCard | 0 | 7 | rv2-kit::screens::agent_memory_manager::AgentMemoryManager, rv2-kit::screens::agent_roster::AgentRoster, rv2-kit::screens::decision_queue::DecisionQueue |
| apps/app | `/posts/:id` | PostDetail | PostDetail, PostBody | 0 | 1 | rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-kit::screens::agent_memory_manager::AgentMemoryManager, rv2-kit::screens::agent_run_timeline::AgentRunTimeline |
| apps/app | `/login` | Login | Login | 0 | 4 | rv2-kit::screens::settings_profile::SettingsProfile, rv2-shadcn::blocks::login_01::Login01, rv2-shadcn::blocks::login_02::Login02 |
| apps/hiring | `/` | Shell | Shell, App, Colophon, Masthead, Rail, Results, DashboardView, Empty, Entry, Legend, Table, Toolbar, ExportButton, TableRow, Mark, Actions, Chips, Depth, Openings, RoleLine, PanelCard, BreakdownPanel, CountPanel, ListPanel, OpenInRegister, Essentials, Litmus, Register_Facets, Toggles, Facet, FacetBox, AxisBlock, FreeText | 0 | 145 | rv2-shadcn::blocks::sidebar_07::Sidebar07, rv2-shadcn::blocks::sidebar_08::Sidebar08, rv2-shadcn::blocks::sidebar_16::Sidebar16 |
| apps/mobile | `/` | App | App | 0 | 16 | rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue, rv2-kit::screens::assistant_start_page::AssistantStartPage, rv2-kit::screens::autonomy_settings::AutonomySettings |
| apps/web | `/` | Home | Home, HomePage, HomeHero, HomeGuides | 0 | 75 | rv2-kit::screens::ai_workspace_home::AiWorkspaceHome |
| apps/web | `/privacy` | Privacy | Privacy, PrivacyPage, PrivacyBody | 0 | 17 | rv2-kit::screens::settings_privacy_controls::SettingsPrivacyControls |
| apps/web | `/play/missing-shape` | ShapePage | ShapePage, Board, ShapeBody, Game, Invite | 0 | 47 | rv2-kit::screens::assistant_start_page::AssistantStartPage, rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-kit::screens::ai_workspace_home::AiWorkspaceHome |
| apps/web | `/play/flamingo-flock` | FlockPage | FlockPage, Body, Interactive, Board, Lagoon, Share, Timer, Instructions | 0 | 46 | rv2-kit::screens::assistant_start_page::AssistantStartPage, rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-kit::screens::ai_workspace_home::AiWorkspaceHome |
| apps/web | `/apps` | Apps | Apps, AppsPage, AppsBody | 0 | 9 | rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue, rv2-kit::screens::assistant_start_page::AssistantStartPage, rv2-kit::screens::autonomy_settings::AutonomySettings |
| apps/web | `/about` | About | About, AboutPage, AboutBody | 0 | 15 | — |
| apps/web | `/journal` | Journal | Journal, AccountJournal, SavedList | 0 | 41 | — |
| apps/web | `/shortlist` | Shortlist | Shortlist, AccountJournal, SavedList | 0 | 41 | — |
| apps/web | `/sign-in` | SignIn | SignIn, SignIn, SignInBody | 0 | 12 | rv2-kit::screens::settings_profile::SettingsProfile, rv2-kit::screens::agent_task_board::AgentTaskBoard, rv2-kit::screens::team_run_waterfall::TeamRunWaterfall |
| apps/web | `/suggest` | Suggest | Suggest, SuggestPage | 0 | 16 | — |
| apps/web | `/how-to-use` | HowToUse | HowToUse, HowToUsePage, HowToUseBody | 0 | 13 | rv2-kit::screens::knowledge_source_step::KnowledgeSourceStep, rv2-kit::screens::settings_profile::SettingsProfile, rv2-shadcn::blocks::sidebar_07::Sidebar07 |
| apps/web | `/printables` | Printables | Printables, PrintablesPage, PrintablesBody, AffiliateOffers, PrinterGuide | 0 | 37 | — |
| apps/web | `/blog` | Blog | Blog, BlogPage, BlogBody | 0 | 7 | — |
| apps/web | `/activities` | ActivitiesIndex | ActivitiesIndex, HomePage, HomeHero, HomeGuides | 0 | 75 | rv2-kit::screens::run_handoff_review::RunHandoffReview, rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-kit::screens::agent_action_log::AgentActionLog |
| apps/web | `/activities/:slug` | ActivityDetail | ActivityDetail, ActivityPage, HomePage, HomeHero, HomeGuides, ActivityBody, AdSimulation, FlockPage, ShapePage, Board, ShapeBody, Game, Invite, Body, Interactive, Board, Lagoon, Share, Timer, Instructions, ContextualAdSlot, MaterialsVisual, AffiliateOffers, ActivityEmbed | 0 | 259 | rv2-kit::screens::agent_run_timeline::AgentRunTimeline, rv2-kit::screens::settings_billing::SettingsBilling, rv2-kit::screens::step_item_review::StepItemReview |
| apps/web | `/:..segments` | NotFound | NotFound, HomePage, HomeHero, HomeGuides | 0 | 75 | rv2-kit::screens::ai_workspace_home::AiWorkspaceHome, rv2-shadcn::blocks::sidebar_10::Sidebar10, rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard |

| id | title | status | blocked by |
|---|---|---|---|
| t-02e65d | ready-play-days: sync rust-v2 foundation | open | — |
| t-f04ac7 | ready-play-days: adopt a prebuilt screen or block on apps/web /about | open | t-02e65d |
| t-b8d9f1 | ready-play-days: adopt rv2-kit::screens::run_handoff_review::RunHandoffReview on apps/web /components | done | t-02e65d |
| t-a12d4a | ready-play-days: adopt rv2-kit::screens::ai_workspace_home::AiWorkspaceHome on apps/web / | open | t-02e65d |
| t-0dbc5d | ready-play-days: adopt rv2-kit::screens::settings_profile::SettingsProfile on apps/web /kit | done | t-02e65d |
| t-86e63d | ready-play-days: adopt rv2-kit::screens::agent_run_timeline::AgentRunTimeline on apps/web /components/:slug | done | t-02e65d |
| t-b1136b | ready-play-days: adopt a prebuilt screen or block on apps/web /blog | open | t-02e65d |
| t-01692f | ready-play-days: adopt rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard on apps/app /posts/:id | done | t-02e65d |
| t-b2c2e5 | ready-play-days: adopt a prebuilt screen or block on apps/web /journal | open | t-02e65d |
| t-cc9607 | ready-play-days: waive not-found on apps/web /:..segments | done | t-02e65d |
| t-eea37e | ready-play-days: adopt rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue on apps/mobile / | open | t-02e65d |
| t-34bb94 | ready-play-days: adopt a prebuilt screen or block on apps/web /printables | open | t-02e65d |
| t-1845fe | ready-play-days: adopt rv2-kit::screens::run_handoff_review::RunHandoffReview on apps/web /activities | open | t-02e65d |
| t-59d547 | ready-play-days: adopt rv2-kit::screens::assistant_start_page::AssistantStartPage on apps/web /play/missing-shape | open | t-02e65d |
| t-46f049 | ready-play-days: adopt rv2-kit::screens::agent_run_timeline::AgentRunTimeline on apps/web /activities/:slug | open | t-02e65d |
| t-95cc64 | ready-play-days: adopt a prebuilt screen or block on apps/web /suggest | open | t-02e65d |
| t-e2bcd5 | ready-play-days: waive not-found on apps/web /:..segments | open | t-02e65d |
| t-0a8e7f | ready-play-days: adopt a prebuilt screen or block on apps/web /about | done | t-02e65d |
| t-df7324 | ready-play-days: adopt rv2-kit::screens::settings_profile::SettingsProfile on apps/app /login | open | t-02e65d |
| t-8735f3 | ready-play-days: adopt rv2-kit::screens::revenue_chat_analyst::RevenueChatAnalyst on apps/app /posts | done | t-02e65d |
| t-98550c | ready-play-days: adopt rv2-kit::screens::connected_apps_catalogue::ConnectedAppsCatalogue on apps/web /apps | open | t-02e65d |
| t-1225b2 | ready-play-days: adopt rv2-kit::screens::agent_memory_manager::AgentMemoryManager on apps/app /posts | open | t-02e65d |
| t-3b4abc | ready-play-days: adopt rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard on apps/app / | open | t-02e65d |
| t-08a4dd | ready-play-days: adopt a prebuilt screen or block on apps/app /runway | done | t-02e65d |
| t-896adb | ready-play-days: adopt rv2-kit::screens::agent_roster::AgentRoster on apps/web /motion | done | t-02e65d |
| t-bc6ee3 | ready-play-days: adopt a prebuilt screen or block on apps/web /shortlist | open | t-02e65d |
| t-626a59 | ready-play-days: waive legal on apps/web /privacy | open | t-02e65d |
| t-3791fb | ready-play-days: adopt rv2-shadcn::blocks::sidebar_07::Sidebar07 on apps/hiring / | open | t-02e65d |
| t-b332f3 | ready-play-days: adopt rv2-kit::screens::settings_profile::SettingsProfile on apps/app /login | done | t-02e65d |
| t-ac622f | ready-play-days: adopt rv2-kit::screens::ai_workspace_home::AiWorkspaceHome on apps/web / | done | t-02e65d |
| t-325cd4 | ready-play-days: adopt rv2-kit::screens::settings_profile::SettingsProfile on apps/web /sign-in | open | t-02e65d |
| t-bf9d95 | ready-play-days: adopt a prebuilt screen or block on apps/web /a2ui | done | t-02e65d |
| t-42ba5c | ready-play-days: adopt rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard on apps/app /posts/:id | open | t-02e65d |
| t-0fa32f | ready-play-days: adopt rv2-kit::screens::assistant_start_page::AssistantStartPage on apps/web /play/flamingo-flock | open | t-02e65d |
| t-944632 | ready-play-days: adopt rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard on apps/app / | done | t-02e65d |
| t-82da01 | ready-play-days: adopt rv2-kit::screens::knowledge_source_step::KnowledgeSourceStep on apps/web /how-to-use | open | t-02e65d |

### signoff-cms

Ref `origin/main@7cba4cf0bdc6ff1042e326a15c5b1dd4911a5e2d`. Missing foundation: rv2-shadcn, compose checks, .husky/pre-push.

| app | route | page | closure | prebuilt | raw | top 3 candidates |
|---|---|---|---|---|---|---|
| apps/app | `/` | Home | Home, Review, RunGroupView | 0 | 2 | rv2-kit::screens::ai_workspace_home::AiWorkspaceHome, rv2-kit::screens::assistant_start_page::AssistantStartPage, rv2-kit::screens::decision_queue::DecisionQueue |
| apps/app | `/review` | Review | Review, RunGroupView | 0 | 2 | rv2-kit::screens::agent_memory_manager::AgentMemoryManager, rv2-kit::screens::run_handoff_review::RunHandoffReview, rv2-kit::screens::step_item_review::StepItemReview |
| apps/app | `/review/:id` | ProposalReview | ProposalReview, Loaded, Actions, DecisionNote, NoteThread, RiskPanel, Explanation | 0 | 21 | rv2-kit::screens::agent_memory_manager::AgentMemoryManager, rv2-kit::screens::run_handoff_review::RunHandoffReview, rv2-kit::screens::step_item_review::StepItemReview |
| apps/app | `/sites` | Sites | Sites, RiskPolicyEditor | 0 | 3 | — |
| apps/app | `/sites/:site/items/:id/history` | ItemHistoryView | ItemHistoryView, Loaded | 0 | 4 | rv2-kit::screens::step_item_review::StepItemReview, rv2-kit::screens::company_register::CompanyRegister, rv2-kit::screens::run_handoff_review::RunHandoffReview |
| apps/app | `/agents` | Agents | Agents, IssueForm, SecretDialog, TokenCard | 0 | 8 | rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-kit::screens::agent_action_log::AgentActionLog, rv2-kit::screens::agent_roster::AgentRoster |
| apps/app | `/runway` | Runway | Runway | 0 | 0 | — |
| apps/app | `/login` | Login | Login | 0 | 3 | rv2-kit::screens::settings_profile::SettingsProfile, rv2-shadcn::blocks::login_01::Login01, rv2-shadcn::blocks::login_02::Login02 |
| apps/web | `/` | Home | Home | 0 | 4 | rv2-kit::screens::ai_workspace_home::AiWorkspaceHome |
| apps/web | `/about` | About | About | 0 | 0 | — |
| apps/web | `/motion` | Motion | Motion | 0 | 10 | rv2-kit::screens::agent_roster::AgentRoster, rv2-kit::screens::settings_profile::SettingsProfile, rv2-kit::screens::agent_memory_manager::AgentMemoryManager |
| apps/web | `/kit` | Kit | Kit, KitCatalogue, KitRecords, KitTemplates, Overlays, Records, Figures, Ledgers, Running | 0 | 22 | rv2-kit::screens::settings_profile::SettingsProfile, rv2-kit::screens::team_run_waterfall::TeamRunWaterfall, rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard |
| apps/web | `/a2ui` | Collection | Collection | 0 | 23 | — |
| apps/web | `/components` | ComponentsIndex | ComponentsIndex, Library, RawLink, Icon, RawButton, Sidebar, RawSearch | 0 | 50 | rv2-kit::screens::run_handoff_review::RunHandoffReview |
| apps/web | `/components/:slug` | ComponentDetail | ComponentDetail, Library, RawIconButton, RawLink, Icon, Details, Preview, RawButton, Sidebar, RawSearch | 0 | 116 | rv2-kit::screens::agent_run_timeline::AgentRunTimeline, rv2-kit::screens::settings_billing::SettingsBilling, rv2-kit::screens::step_item_review::StepItemReview |
| apps/web | `/preview/:site/:collection` | PreviewList | PreviewList, Failed, NoIndex | 0 | 0 | rv2-kit::screens::agent_task_list::AgentTaskList, rv2-kit::screens::agent_action_log::AgentActionLog, rv2-kit::screens::agent_memory_manager::AgentMemoryManager |
| apps/web | `/preview/:site/:collection/:slug` | PreviewItem | PreviewItem, Failed, NoIndex | 0 | 0 | rv2-kit::screens::step_item_review::StepItemReview |

| id | title | status | blocked by |
|---|---|---|---|
| t-43ef58 | signoff-cms: adopt rv2-kit::screens::agent_memory_manager::AgentMemoryManager on apps/app /review/:id | open | t-3dfd65 |
| t-307417 | signoff-cms: adopt rv2-kit::screens::settings_profile::SettingsProfile on apps/web /kit | open | t-3dfd65 |
| t-a1acd1 | signoff-cms: adopt rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard on apps/app /agents | open | t-3dfd65 |
| t-c7a235 | signoff-cms: adopt rv2-kit::screens::step_item_review::StepItemReview on apps/app /sites/:site/items/:id/history | open | t-3dfd65 |
| t-344d01 | signoff-cms: adopt rv2-kit::screens::agent_task_list::AgentTaskList on apps/web /preview/:site/:collection | open | t-3dfd65 |
| t-d989ae | signoff-cms: adopt rv2-kit::screens::agent_run_timeline::AgentRunTimeline on apps/web /components/:slug | open | t-3dfd65 |
| t-3dfd65 | signoff-cms: sync rust-v2 foundation | open | — |
| t-dda649 | signoff-cms: adopt rv2-kit::screens::settings_profile::SettingsProfile on apps/app /login | open | t-3dfd65 |
| t-4297d5 | signoff-cms: adopt a prebuilt screen or block on apps/app /sites | open | t-3dfd65 |
| t-121639 | signoff-cms: adopt rv2-kit::screens::agent_roster::AgentRoster on apps/web /motion | open | t-3dfd65 |
| t-86d7f9 | signoff-cms: adopt a prebuilt screen or block on apps/app /runway | open | t-3dfd65 |
| t-3ef58f | signoff-cms: adopt rv2-kit::screens::ai_workspace_home::AiWorkspaceHome on apps/web / | open | t-3dfd65 |
| t-205210 | signoff-cms: adopt a prebuilt screen or block on apps/web /about | open | t-3dfd65 |
| t-aa245d | signoff-cms: adopt rv2-kit::screens::agent_memory_manager::AgentMemoryManager on apps/app /review | open | t-3dfd65 |
| t-3c00b7 | signoff-cms: adopt rv2-kit::screens::run_handoff_review::RunHandoffReview on apps/web /components | open | t-3dfd65 |
| t-aeda3e | signoff-cms: adopt rv2-kit::screens::step_item_review::StepItemReview on apps/web /preview/:site/:collection/:slug | open | t-3dfd65 |
| t-dedd43 | signoff-cms: adopt rv2-kit::screens::ai_workspace_home::AiWorkspaceHome on apps/app / | open | t-3dfd65 |
| t-6174cc | signoff-cms: adopt a prebuilt screen or block on apps/web /a2ui | open | t-3dfd65 |

### huddleboard

Ref `origin/main@9be1677ba06a03dfa02cdf04938d6eb5e8b8cc84`. Missing foundation: rv2-shadcn, compose checks, .husky/pre-push.

| app | route | page | closure | prebuilt | raw | top 3 candidates |
|---|---|---|---|---|---|---|
| apps/app | `/` | Dashboard | Dashboard | 0 | 0 | rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-shadcn::blocks::dashboard_01::Dashboard01 |
| apps/app | `/posts` | Posts | Posts, PostCard | 0 | 6 | rv2-kit::screens::agent_memory_manager::AgentMemoryManager, rv2-kit::screens::agent_roster::AgentRoster, rv2-kit::screens::decision_queue::DecisionQueue |
| apps/app | `/posts/:id` | PostDetail | PostDetail, PostBody | 0 | 1 | rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-kit::screens::agent_memory_manager::AgentMemoryManager, rv2-kit::screens::agent_run_timeline::AgentRunTimeline |
| apps/app | `/runway` | Runway | Runway | 0 | 0 | — |
| apps/app | `/teams` | Teams | Teams | 0 | 7 | rv2-kit::screens::team_run_waterfall::TeamRunWaterfall, rv2-kit::screens::settings_members_teams::SettingsMembersTeams, rv2-kit::screens::delegated_run_chat::DelegatedRunChat |
| apps/app | `/teams/:id` | TeamDetail | TeamDetail, TeamBody, InvitePanel, NewBoard, PastBoardRow, RemoveMember, TeamSearch, ExportButton, PendingInviteRow | 0 | 23 | rv2-kit::screens::settings_members_teams::SettingsMembersTeams, rv2-kit::screens::agent_task_board::AgentTaskBoard, rv2-kit::screens::team_run_waterfall::TeamRunWaterfall |
| apps/app | `/teams/:id/roadmap` | TeamRoadmap | TeamRoadmap, BetCard, Outcomes | 0 | 6 | rv2-kit::screens::settings_members_teams::SettingsMembersTeams, rv2-kit::screens::team_run_waterfall::TeamRunWaterfall, rv2-kit::blocks::agent_team_session::AgentTeamSession |
| apps/app | `/teams/:id/templates` | Templates | Templates, TemplateRow | 0 | 11 | rv2-kit::screens::file_library::FileLibrary, rv2-kit::screens::team_run_waterfall::TeamRunWaterfall, rv2-kit::screens::settings_members_teams::SettingsMembersTeams |
| apps/app | `/teams/:id/templates/:tid` | TemplateEditor | TemplateEditor, Editor | 0 | 5 | rv2-kit::screens::team_run_waterfall::TeamRunWaterfall, rv2-kit::screens::settings_members_teams::SettingsMembersTeams, rv2-kit::screens::agent_task_board::AgentTaskBoard |
| apps/app | `/invite` | Invite | Invite | 0 | 1 | rv2-kit::screens::team_run_waterfall::TeamRunWaterfall, rv2-kit::screens::delegated_run_chat::DelegatedRunChat, rv2-kit::screens::agent_action_log::AgentActionLog |
| apps/app | `/boards/:id` | Board | Board, ActionList, LiveLine, NewAction, ViewportCanvas, Facilitation, Layer, FrameBet, Lanes, LookBack, Unplaced, FollowBar, Nudged, PresenceStrip, SpeakerQueue, BoardTimer, VoteResults, VoteSummary, ZoneColumn, ExportButton, BoardCard, GroupBlock, NewCard, NewGroup, VoteButtons, BetCard, PlaceForm, OutcomeForm, CommitForm, Actions, Bets, Tray | 0 | 157 | rv2-kit::screens::agent_task_board::AgentTaskBoard, rv2-kit::screens::issue_board_screen::IssueBoardScreen, rv2-kit::screens::prompt_test_board::PromptTestBoard |
| apps/app | `/settings/agents` | AgentTokens | AgentTokens, TeamTokens, TokenRow | 0 | 11 | rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-kit::screens::agent_action_log::AgentActionLog, rv2-kit::screens::agent_roster::AgentRoster |
| apps/app | `/login` | Login | Login, Brand | 0 | 12 | rv2-kit::screens::settings_profile::SettingsProfile, rv2-shadcn::blocks::login_01::Login01, rv2-shadcn::blocks::login_02::Login02 |
| apps/web | `/` | Home | Home | 0 | 4 | rv2-kit::screens::ai_workspace_home::AiWorkspaceHome |
| apps/web | `/about` | About | About | 0 | 0 | — |
| apps/web | `/motion` | Motion | Motion | 0 | 10 | rv2-kit::screens::agent_roster::AgentRoster, rv2-kit::screens::settings_profile::SettingsProfile, rv2-kit::screens::agent_memory_manager::AgentMemoryManager |
| apps/web | `/kit` | Kit | Kit, KitCatalogue, KitRecords, KitTemplates, Overlays, Records, Figures, Ledgers, Running | 0 | 22 | rv2-kit::screens::settings_profile::SettingsProfile, rv2-kit::screens::team_run_waterfall::TeamRunWaterfall, rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard |
| apps/web | `/a2ui` | Collection | Collection | 0 | 23 | — |
| apps/web | `/components` | ComponentsIndex | ComponentsIndex, Library, RawLink, Icon, RawButton, Sidebar, RawSearch | 0 | 50 | rv2-kit::screens::run_handoff_review::RunHandoffReview |
| apps/web | `/components/:slug` | ComponentDetail | ComponentDetail, Library, RawIconButton, RawLink, Icon, Details, Preview, RawButton, Sidebar, RawSearch | 0 | 116 | rv2-kit::screens::agent_run_timeline::AgentRunTimeline, rv2-kit::screens::settings_billing::SettingsBilling, rv2-kit::screens::step_item_review::StepItemReview |

| id | title | status | blocked by |
|---|---|---|---|
| t-599dad | huddleboard: adopt rv2-kit::screens::settings_members_teams::SettingsMembersTeams on apps/app /teams/:id/roadmap | open | t-9c812e |
| t-9d695d | huddleboard: adopt rv2-kit::screens::team_run_waterfall::TeamRunWaterfall on apps/app /invite | open | t-9c812e |
| t-327997 | huddleboard: adopt rv2-kit::screens::settings_members_teams::SettingsMembersTeams on apps/app /teams/:id | open | t-9c812e |
| t-0bfa9d | huddleboard: adopt rv2-kit::screens::team_run_waterfall::TeamRunWaterfall on apps/app /teams | open | t-9c812e |
| t-41af12 | huddleboard: adopt a prebuilt screen or block on apps/web /a2ui | open | t-9c812e |
| t-2fd8fe | huddleboard: adopt rv2-kit::screens::agent_roster::AgentRoster on apps/web /motion | open | t-9c812e |
| t-5929a9 | huddleboard: adopt a prebuilt screen or block on apps/app /runway | open | t-9c812e |
| t-768a4a | huddleboard: adopt rv2-kit::screens::agent_task_board::AgentTaskBoard on apps/app /boards/:id | open | t-9c812e |
| t-805e18 | huddleboard: adopt rv2-kit::screens::file_library::FileLibrary on apps/app /teams/:id/templates | open | t-9c812e |
| t-6a1025 | huddleboard: adopt rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard on apps/app /posts/:id | open | t-9c812e |
| t-0016d6 | huddleboard: adopt rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard on apps/app /settings/agents | open | t-9c812e |
| t-c468db | huddleboard: adopt rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard on apps/app / | open | t-9c812e |
| t-f4bd21 | huddleboard: adopt rv2-kit::screens::ai_workspace_home::AiWorkspaceHome on apps/web / | open | t-9c812e |
| t-9740c2 | huddleboard: adopt rv2-kit::screens::settings_profile::SettingsProfile on apps/web /kit | open | t-9c812e |
| t-891fe3 | huddleboard: adopt rv2-kit::screens::team_run_waterfall::TeamRunWaterfall on apps/app /teams/:id/templates/:tid | open | t-9c812e |
| t-3ee639 | huddleboard: adopt a prebuilt screen or block on apps/web /about | open | t-9c812e |
| t-1b356f | huddleboard: adopt rv2-kit::screens::agent_run_timeline::AgentRunTimeline on apps/web /components/:slug | open | t-9c812e |
| t-320b23 | huddleboard: adopt rv2-kit::screens::settings_profile::SettingsProfile on apps/app /login | open | t-9c812e |
| t-412f46 | huddleboard: adopt rv2-kit::screens::agent_memory_manager::AgentMemoryManager on apps/app /posts | open | t-9c812e |
| t-9c812e | huddleboard: sync rust-v2 foundation | open | — |
| t-7b59a3 | huddleboard: adopt rv2-kit::screens::run_handoff_review::RunHandoffReview on apps/web /components | open | t-9c812e |

### wolventech-property

Ref `origin/main@7a778fe68f676928c83e88144134207acae48139`. Missing foundation: rv2-shadcn, compose checks, .husky/pre-push.

| app | route | page | closure | prebuilt | raw | top 3 candidates |
|---|---|---|---|---|---|---|
| apps/app | `/` | Dashboard | Dashboard | 0 | 3 | rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-shadcn::blocks::dashboard_01::Dashboard01 |
| apps/app | `/posts` | Posts | Posts, PostCard | 0 | 6 | rv2-kit::screens::agent_memory_manager::AgentMemoryManager, rv2-kit::screens::agent_roster::AgentRoster, rv2-kit::screens::decision_queue::DecisionQueue |
| apps/app | `/posts/:id` | PostDetail | PostDetail, PostBody | 0 | 1 | rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-kit::screens::agent_memory_manager::AgentMemoryManager, rv2-kit::screens::agent_run_timeline::AgentRunTimeline |
| apps/app | `/runway` | Runway | Runway | 0 | 0 | — |
| apps/app | `/login` | Login | Login | 0 | 3 | rv2-kit::screens::settings_profile::SettingsProfile, rv2-shadcn::blocks::login_01::Login01, rv2-shadcn::blocks::login_02::Login02 |
| apps/web | `/` | Home | Home | 0 | 0 | rv2-kit::screens::ai_workspace_home::AiWorkspaceHome |
| apps/web | `/services/deal-sourcing` | DealSourcing | DealSourcing | 0 | 0 | — |
| apps/web | `/services/rent-to-rent-serviced-accommodation` | ServicedAccommodation | ServicedAccommodation | 0 | 0 | rv2-kit::screens::knowledge_source_step::KnowledgeSourceStep, rv2-shadcn::blocks::sidebar_07::Sidebar07, rv2-kit::screens::run_handoff_review::RunHandoffReview |
| apps/web | `/services/rent-to-rent-hmo` | Hmo | Hmo | 0 | 0 | rv2-kit::screens::knowledge_source_step::KnowledgeSourceStep, rv2-shadcn::blocks::sidebar_07::Sidebar07, rv2-kit::screens::run_handoff_review::RunHandoffReview |
| apps/web | `/products` | Products | Products | 0 | 0 | — |
| apps/web | `/compliance` | Compliance | Compliance | 0 | 0 | — |
| apps/web | `/company` | Company | Company | 0 | 0 | rv2-kit::screens::company_register::CompanyRegister |
| apps/web | `/privacy` | Privacy | Privacy | 0 | 0 | rv2-kit::screens::settings_privacy_controls::SettingsPrivacyControls |

| id | title | status | blocked by |
|---|---|---|---|
| t-e4d057 | wolventech-property: adopt rv2-kit::screens::ai_workspace_home::AiWorkspaceHome on apps/web / | open | t-a569da |
| t-10f8d0 | wolventech-property: waive legal on apps/web /privacy | open | t-a569da |
| t-e26dfc | wolventech-property: adopt a prebuilt screen or block on apps/web /products | open | t-a569da |
| t-42b44e | wolventech-property: adopt a prebuilt screen or block on apps/app /runway | open | t-a569da |
| t-65cbeb | wolventech-property: adopt a prebuilt screen or block on apps/web /compliance | open | t-a569da |
| t-e403c2 | wolventech-property: adopt rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard on apps/app / | open | t-a569da |
| t-1f15d1 | wolventech-property: adopt a prebuilt screen or block on apps/web /services/deal-sourcing | open | t-a569da |
| t-c85390 | wolventech-property: adopt rv2-kit::screens::settings_profile::SettingsProfile on apps/app /login | open | t-a569da |
| t-a569da | wolventech-property: sync rust-v2 foundation | open | — |
| t-121501 | wolventech-property: adopt rv2-kit::screens::knowledge_source_step::KnowledgeSourceStep on apps/web /services/rent-to-rent-serviced-accommodation | open | t-a569da |
| t-21991c | wolventech-property: adopt rv2-kit::screens::knowledge_source_step::KnowledgeSourceStep on apps/web /services/rent-to-rent-hmo | open | t-a569da |
| t-11cfce | wolventech-property: adopt rv2-kit::screens::agent_memory_manager::AgentMemoryManager on apps/app /posts | open | t-a569da |
| t-62301e | wolventech-property: adopt rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard on apps/app /posts/:id | open | t-a569da |
| t-cd8143 | wolventech-property: adopt rv2-kit::screens::company_register::CompanyRegister on apps/web /company | open | t-a569da |

### property-offer-evidence

Ref `origin/main@8eda24c8d3a2fac07f75f3a7b1bff0fb156cf351`. Missing foundation: rv2-kit, rv2-affect, rv2-shadcn, tooling/isa, compose checks, .husky/pre-push.

| app | route | page | closure | prebuilt | raw | top 3 candidates |
|---|---|---|---|---|---|---|
| apps/app | `/` | Dashboard | Dashboard | 0 | 3 | rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-shadcn::blocks::dashboard_01::Dashboard01 |
| apps/app | `/posts` | Posts | Posts, PostCard | 0 | 6 | rv2-kit::screens::agent_memory_manager::AgentMemoryManager, rv2-kit::screens::agent_roster::AgentRoster, rv2-kit::screens::decision_queue::DecisionQueue |
| apps/app | `/posts/:id` | PostDetail | PostDetail, PostBody | 0 | 1 | rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard, rv2-kit::screens::agent_memory_manager::AgentMemoryManager, rv2-kit::screens::agent_run_timeline::AgentRunTimeline |
| apps/app | `/login` | Login | Login | 0 | 2 | rv2-kit::screens::settings_profile::SettingsProfile, rv2-shadcn::blocks::login_01::Login01, rv2-shadcn::blocks::login_02::Login02 |
| apps/web | `/` | Home | Home | 0 | 4 | rv2-kit::screens::ai_workspace_home::AiWorkspaceHome |
| apps/web | `/about` | About | About | 0 | 0 | — |
| apps/web | `/motion` | Motion | Motion | 0 | 10 | rv2-kit::screens::agent_roster::AgentRoster, rv2-kit::screens::settings_profile::SettingsProfile, rv2-kit::screens::agent_memory_manager::AgentMemoryManager |

| id | title | status | blocked by |
|---|---|---|---|
| t-f60c6e | property-offer-evidence: adopt rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard on apps/app /posts/:id | open | t-0ed701 |
| t-a953f1 | property-offer-evidence: adopt a prebuilt screen or block on apps/web /about | open | t-0ed701 |
| t-44716a | property-offer-evidence: adopt rv2-kit::screens::ai_workspace_home::AiWorkspaceHome on apps/web / | open | t-0ed701 |
| t-71d2c5 | property-offer-evidence: adopt rv2-kit::screens::settings_profile::SettingsProfile on apps/app /login | open | t-0ed701 |
| t-625dfd | property-offer-evidence: adopt rv2-kit::screens::agent_roster::AgentRoster on apps/web /motion | open | t-0ed701 |
| t-c9fe2f | property-offer-evidence: adopt rv2-kit::screens::agent_memory_manager::AgentMemoryManager on apps/app /posts | open | t-0ed701 |
| t-0ed701 | property-offer-evidence: sync rust-v2 foundation | open | — |
| t-ea88e4 | property-offer-evidence: adopt rv2-kit::blocks::single_agent_dashboard::SingleAgentDashboard on apps/app / | open | t-0ed701 |

