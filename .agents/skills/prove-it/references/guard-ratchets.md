# Guard changes

Read both revisions with `git show`. Use keyed comparisons. Emit increases for numeric maxima, added keys for exceptions and removed keys for required checks. Compare moved paths against the selector at each revision. Reproduce a bypass before reporting.

| Inventory probe | Compare |
|---|---|
| `git grep -nE 'RATCHET|ASSETS|SHARES|OPT_OUT|CRATES' -- tooling` | Kit CSS checks use `crates/rv2-kit/assets`. Review added `kit-shares:`, `hue-scan-ok`, `predecessor-mention-ok` and `isa-raw-ok` lines. ISA scans app sources. Eval scans rv2-ui, rv2-affect and rv2-kit, leaving renderer crates outside. |
| `git show HEAD:tooling/xtask/kit-colour-ratchet.txt` | Initially no active entries. Check first addition. |
| `git show HEAD:tooling/xtask/kit-eval-ratchet.txt` | Compare each path's parsed limit. Treat missing key as zero and pair renames. |
| `git grep -nE 'ignore|allow|skip|deny|RUSTSEC-' -- deny.toml` | `deny.toml` holds every advisory exception. Confirm new allowances and removed bans in `cargo xtask ci lint`'s `supply chain` step. |
| `git grep -nE 'MAX_DEPTH|MAX_COMPONENTS' -- crates/rv2-a2ui` | Depth and node limits protect the rendered graph. Exercise boundary and boundary plus one, including shared references. |

Inspect changes to `.gitignore`, `.dockerignore`, workflow paths, flags and source lists. Compare old fixture bytes with the reviewed tree under `crates/rv2-events/tests/golden` and `crates/rv2-a2ui/catalog/released`. Check the released schema against the new runtime parser as well as the generated schema.
