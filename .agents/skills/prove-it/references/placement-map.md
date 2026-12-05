# Placement

Resolve members and exclusions with `git grep -nE 'members|apps/|crates/|tooling/|exclude' -- Cargo.toml`. Confirm decisions in `git ls-files 'docs/architecture/*'`, `git show HEAD:AGENTS.md` and `wasm_boundary` in `tooling/xtask/src/main.rs`.

- Axum serves in `apps/api`. Auth, AllSource, shared infrastructure, analytics, email and periodic jobs stay server-side.
- Dioxus dashboard and marketing live in `apps/app` and `apps/web`. Browser-reachable domain, events, AI contracts, DTOs, client and UI must cross-compile.
- Review catalog, wire validation and state in `crates/rv2-a2ui`. Review mapping to kit instructions in `crates/rv2-a2ui-dioxus`. Keep product rules with the producer. Distinguish published contracts from runtime policy and provider access.
- Check generated outputs against `tooling/isa` and `tooling/xtask`. Changing a frozen fixture to match a narrower contract hides breakage for existing consumers.
