# Manual verification

Separate outstanding proof from routine checks. Only outstanding claims prevent HOLDS. Rank up to six routes and report any overflow. Supply claim, reason, verified command, steps, exact observation, pass criterion and caveat. If no route exists ask the author to describe the actual run. These commands belong to the operator. Check compiler activity and cap each gate at 300 seconds.

| Surface | Route and pass condition |
|---|---|
| Dashboard | Follow `AGENTS.md` with API running. Open `dx serve --package app --platform web`, sign in, submit and inspect browser requests and rendered state. For `/runway` calculate with cash 120 and monthly burn 10, then change burn to 20. Expect 12 then 6 months. Verify the bound values in each action and exercise invalid input. Check `git grep -n runway -- apps/app/src/routes.rs apps/api/src/presentation/agents/runway.rs`. |
| Core | On an isolated dev Core run `cargo xtask live`. Read the executed test names and assertions in `crates/rv2-allsource/tests/core_contract.rs` and `apps/api/tests/vertical_slice.rs`. Confirm matching tenant and entity in the folded result. A healthy endpoint or empty HTTP 200 alone cannot prove a write. |
| Shared auth | Set `ALLSOURCE_CORE_URL` to isolated Core. Run `cargo test -p api --features allsource-auth --test google_sign_in two_instances -- --ignored`. Require the named concurrency test to execute and admit one session. Check `apps/api/tests/suite/google_sign_in.rs` for prerequisites. |
| Dependency policy | Run `cargo deny check advisories bans licenses sources` per `CONTRIBUTING.md`. Require successful policy evaluation for the changed dependency graph. |
