# Cosmetic changes

Compare exact identifiers with `git grep -nw` and literal wire names with `git grep -nF` on both revisions. Inspect derives, macros, fixtures and indirect consumers before declaring a symbol unreachable. Trace `A2uiSurface` from `apps/app/src/runway.rs` to its actual handler. A rendered button alone cannot establish submission.

| Id | Probe | The kill that must be ruled out first |
|---|---|---|
| P1 | A listener/handler with nothing producing its event | the name is built by string interpolation, held in a constant, or produced from another language |
| P2 | An enum variant or case constructed nowhere | a deserializer is an invisible producer — read the derive/decorator line and grep the **wire string**, not the identifier |
| P3 | A test that re-declares its subject | none — a test declaring a function that shares a name with an export of the module it names is testing its own copy |
| P4 | A test green on absent input | an env-var early return, a skip whose reason names an external resource (convention) rather than an unlanded fix (finding), a filter matching nothing, a mock so complete the assertion can only be true |
| P5 | An unwired gate — **state the tier** | it is wired in the blocking tier and the id strings match **exactly** |
| P6 | A gate whose own pattern cannot match | test every regex the diff adds against a real line from a file inside that gate's own roots |
| P7 | An unreachable component or module | a dynamic import, a mock path string, a string-keyed route — and exclude build output directories, or the sweep finds everything reachable |
| P8 | Config theatre — a flag, setting or env var nothing reads | it is read by a consumer outside this repo; an env var referenced only in a guide is documentation, not configuration |
| P9 | Scaffold on the feature's own path | off the claim's path this is ordinary; on it, the claim is refuted |
| P10 | Doc-only completion | pick the doc's single most concrete claim and grep the **implementation**, not the name |

Classify gates as blocking hook, CI, human invocation or unreachable. Require evidence of the promised tier.
