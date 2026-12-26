# rust-v2 screen inventory

One row per routed page. `rv2-isa screens --check` and `rv2-isa compose
--check` hold this file to the code (ADR 006, "the SCREENS.md gate"):

- every Index key resolves (`cargo run -p rv2-isa -- show <key>`);
- each row names at least one prebuilt screen or block the page mounts, or
  exactly the page's waiver as `waived: <kind>`;
- each app row's route exists, and every page that is neither waived nor
  listed in `.rv2/compose-ratchet.toml` has a row.

Find a key with `cargo run -p rv2-isa -- find "<intent>"`. A component the
library lacks becomes a bead on rust-v2, not a product-local copy.

Required states for every screen unless marked n/a with a reason: populated,
loading, empty, error and retry, in progress, needs approval, read-only, offline,
overflow, dark and test theme, 390 and 320 px, reduced motion.

| Surface | Route | Customer job | Index keys | States not applicable | Gallery item | Approved |
| --- | --- | --- | --- | --- | --- | --- |
| app | `/` | see the workspace at a glance | `rv2-shadcn::blocks::dashboard_01::Dashboard01` | needs approval, read-only: demo data | `/components/shadcn-dashboard-01` | no |
| app | `/posts` | publish a post and read the list | `rv2-kit::screens::workspace_frame_inset::WorkspaceFrame` | needs approval | `/components/workspace-frame-inset` | no |
| app | `/posts/:id` | read one post | `rv2-kit::screens::workspace_frame_inset::WorkspaceFrame` | needs approval, empty | `/components/workspace-frame-inset` | no |
| app | `/runway` | answer the runway surface the agent placed | `rv2-kit::screens::workspace_frame_inset::WorkspaceFrame` | needs approval | `/components/workspace-frame-inset` | no |
| app | `/login` | sign in with email or Google | `rv2-shadcn::blocks::login_01::Login01` | empty, read-only, needs approval | `/components/shadcn-login-01` | no |
| app | `/signup` | create an account and land signed in | `rv2-shadcn::blocks::signup_01::Signup01` | empty, read-only, needs approval | `/components/shadcn-signup-01` | no |
| web | `/` | understand the foundation and its numbers | `rv2-affect::blocks::logo_marquee::LogoMarquee`, `rv2-kit::illustrations::integration_arc_flow::IntegrationArcFlow` | loading, error: static page | `/components/logo-marquee` | no |
| web | `/about` | see what the workspace is made of | `rv2-kit::blocks::expandable_panel_strip::ExpandablePanelStrip` | loading, error: static page | `/components/expandable-panel-strip` | no |
| web | `/motion` | browse the motion showcase | waived: gallery | | | |
| web | `/kit` | browse the rv2-ui instruction set | waived: gallery | | | |
| web | `/a2ui` | browse the A2UI collection | waived: gallery | | | |
| web | `/components` | browse the component library | waived: gallery | | | |
| web | `/components/:slug` | read one library item | waived: gallery | | | |
| web | `/:..segments` | recover from an unknown path | waived: not-found | | | |
