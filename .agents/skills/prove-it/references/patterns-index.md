# Reuse

Inspect `git grep -h '^use rv2_' -- apps crates` and confirm ownership against `AGENTS.md`. Search `docs/design-system/kit-index.md` by intent. For agent surfaces compare `COMPONENTS`, `Surfaces::apply` and `A2uiSurface` in the A2UI crates. For Core reads inspect `TenantReader` in `crates/rv2-allsource/src/tenant_query.rs`.

For each new file or export, list the containing directory or the parent of a new directory. Read the leading Rust module docs and declarations of at most eight siblings ranked by shared name tokens. Quote a sibling's ownership claim and show duplication before reporting. If responsibility is new, check the rationale. Missing rationale alone is sand. With no siblings route to placement. Stop after one pass and report candidate counts.
