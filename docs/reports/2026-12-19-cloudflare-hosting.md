# Cloudflare hosting

Date: 2026-12-19. Scope: the rust-v2 template and the product bets started
from it. Companion runbook: [Cloudflare deploy](../runbooks/cloudflare-deploy.md).

## Summary

Public pages and the app shell move from Fly Machines to Cloudflare Workers
static assets, which are free and unlimited to serve. Fly keeps `apps/api` and
AllSource Core, both scaled to zero by default. A live read on 2026-12-19
found the product bets' API and Core warm floors already removed; what stays
always-on in the personal org costs at least $20.76/month, mostly a production
API, a Core that cannot auto-stop, and a static site on a warm Machine (see
the cost ledger).

## Lessons from the reference article

Source: Flavio Copes, *Cloudflare*, <https://flaviocopes.com/cloudflare/>,
updated 2026-12-08. The points that apply to rust-v2:

| Article point | How rust-v2 applies it |
|---|---|
| New projects use Workers + Static Assets, not Pages | Both public surfaces ship as Workers static assets; `web` has no Worker script |
| `run_worker_first` only for `/api/*` | The API is a separate Fly origin, so no `/api/*` Worker. `app` runs a Worker on `/assets/*` only: SPA mode alone served a missing asset as 200 `text/html` on a live deploy (2026-12-20); the Worker makes it 404 |
| `wrangler.jsonc` with a pinned `compatibility_date` | `deploy/cloudflare/wrangler.jsonc.example`, `wrangler.app.jsonc.example`; xtask parses JSONC and TOML |
| SSL Full (strict), never Flexible | Runbook step 2 |
| `Cache-Control: private, no-store` on authenticated responses | Generated `_headers` marks every app response private and noindex |
| Check `cf-cache-status` with `curl -sI` | Runbook step 4 |
| Spend limit and billing alerts | Runbook step 5 |
| Least-privilege API token | Runbook step 5 |
| `wrangler versions upload` / `versions deploy` / `rollback` | Runbook steps 3–4, tied to the existing preparation records and receipts |

## Pricing

Fetched 2026-12-19 for this batch; the author of this report did not re-fetch
them.

| Item | Price or limit | Source |
|---|---|---|
| Workers static asset requests | Free and unlimited, all plans | <https://developers.cloudflare.com/workers/platform/pricing/> |
| Workers Free: files per version | 20,000 | <https://developers.cloudflare.com/workers/platform/limits/> |
| Workers Free: size per file | 25 MiB | <https://developers.cloudflare.com/workers/platform/limits/> |
| Workers Paid | $5/month per account; 10M requests, 30M CPU ms included | <https://developers.cloudflare.com/workers/platform/pricing/> |
| R2 storage | $0.015/GB-month, zero egress; $0.0185 for subscriptions started on or after 2027-01-01 | <https://developers.cloudflare.com/r2/pricing/> |
| Containers | Require Workers Paid; no persistent disk documented | <https://developers.cloudflare.com/containers/> |
| Fly shared-cpu-1x, 256 MB / 512 MB / 1 GB, always on | $2.21 / $3.62 / $6.46 per month | Portfolio cost analysis, verified 2026-09-12 |
| Fly shared-cpu-1x, 256 MB / 512 MB / 1 GB, always on, iad | $2.19 / $3.69 / $6.70 per month (the ledger below uses $6.69 for 1 GB: $0.69 + $6.00, the page rounds up) | <https://docs.fly.io/about/pricing>, fetched 2026-12-19 |

## Portfolio findings

From `founder-mode/docs/STATIC_HOSTING_COST_ANALYSIS.md` (a cost model, not an
invoice) and the batch brief:

- **Warm machines.** The cost analysis listed `sponsor-ledger-uk`,
  `edit-scope-ledger-uk` and `talk-run-card-uk` with API (512 MB) and Core
  (1 GB) at `min_machines_running = 1`, $30.24/month. The 2026-12-19 live read
  found all three already at min 0 (see the correction in the cost ledger).
- **Core over Flycast.** Those bets' `origin/main` configs reach Core at
  `http://<core>.flycast:3900` through a private TCP `[[services]]` block
  (commit `2649694` in sponsor-ledger-uk). Fly's autostart only acts on
  traffic through its proxy; an `.internal` address never wakes a stopped
  Machine. The template's `fly.core.toml.example` uses the same shape.
- **Static bets on Fly.** Public web and app hosts already scale to zero on
  Fly, behind Cloudflare's CDN since 2026-09-12. They still cost rootfs
  storage and wake a Machine on every cache miss; on Workers they cost
  nothing and wake nothing.
- **Unmerged park branches.** A Cloudflare static "park" profile exists only
  on local branches `chore/park-cloudflare-static` in `sponsor-ledger-uk`
  (`55ab0f7`) and `edit-scope-ledger-uk` (`c78a619`), with runbook
  `docs/runbooks/PARK.md`. Neither reached a trunk.
- **DNS.** All production zones moved from Unstoppable Domains nameservers to
  Cloudflare on 2026-09-12, already in Full (strict). Domain registration
  stays at Unstoppable Domains; registrar-side changes (DNSSEC, nameservers)
  are made there.
- **Media.** Some bets keep media in Tigris (Fly's object storage). R2 is the
  default for new media: zero egress, served from the same account. Existing
  Tigris buckets were not inventoried here.
- **Prior art.** `wolventechproperty.com` is already served this way from an
  assets-only Worker; `ready-play-days` documents an edge cutover in
  `docs/EDGE_CUTOVER.md`.

## Decisions

1. Cloudflare Workers static assets is the default host for `apps/web` and
   `apps/app` in the template. The Fly Nginx path stays documented as the
   fallback.
2. No Worker script in front of the API. The API stays on its own origin,
   compiled into the app as `PUBLIC_API_URL`. The app's only Worker code is
   the `/assets/*` 404 guard.
3. `apps/api` and AllSource Core start at `auto_stop_machines = "suspend"`
   and `min_machines_running = 0`. A bet that needs a warm floor records the
   measured reason in its own repo.
4. AllSource Core stays on Fly with a volume, reached over Flycast.
5. New media goes to R2.
6. Production actions (zones, DNS, `wrangler versions deploy`, Fly scaling,
   buying Workers Paid) stay owner-gated.

## Not checked

- Flycast wake-up of a suspended Core and its first-request latency.
- Whether Cloudflare marks version preview URLs noindex.
- Rootfs, snapshot and egress charges: no invoice was read.

## Cost ledger

Source: `fly apps list --json` (81 apps, 6 orgs) and `fly machines list` / `fly volumes list` per app, read 2026-12-19. Prices: https://docs.fly.io/about/pricing (fetched 2026-12-19), iad basis: shared CPU $0.69 per vCPU + $6.00 per GB RAM per month (matches the page's shared-cpu-1x 256MB $2.19 and 512MB $3.69; the page prints 1GB as $6.70, the formula gives $6.69, and the ledger uses $6.69), performance $21 per vCPU + $6/GB (performance-1x 2GB $33.00). Stopped or suspended machines bill only rootfs at $0.15/GB-month (not counted: rootfs size not in the API). Volumes $0.15/GB-month. lhr/ams/cdg cost more than iad (page: fra +15%); not stated for those regions, so every figure here is a lower bound. Not an invoice.

"Always-on" = started and either autostop off, `min_machines_running >= 1`, or no services section (Fly's proxy can only stop machines it routes to).

### Totals, $/month lower bound

| org | always-on | started at read time | volumes |
|---|---|---|---|
| personal (bets) | 20.76 | 38.40 | 1.35 |
| allsource | 104.16 | 107.85 | 1.95 |
| longhand | 74.76 | 74.76 | 0 |
| jbt-fit | 7.38 | 7.38 | 0 |
| mantiscrab | 2.19 | 2.19 | 0.60 |
| thaw-651 | 2.19 | 2.19 | 0.15 |
| all | 211.44 | 232.77 | 4.05 |

### Always-on machines

| app | org | machine | why it stays on | $/mo | action |
|---|---|---|---|---|---|
| allsource-core | allsource | shared 6x 12GB iad | no services | 76.14 | platform; right-size review (not this batch) |
| allsource-embed | allsource | shared 2x 2GB iad | no services | 13.38 | platform |
| allsource-control-plane, -query, -auth, -prime, -bandwidth-alerts | allsource | 1x256–512MB | min 1 / no services | 14.64 | platform |
| longhand-control-plane-api | longhand | 2× performance-1x 2GB + 1× shared 256MB cron | min 2 | 68.19 | client infra, flag only |
| longhand-web, -admin, -legitscript-mcp | longhand | 1x256MB each | min 1 | 6.57 | client; web is a Cloudflare candidate |
| jbt-fit-api | jbt-fit | 2× 1x512MB ams | min 2, recorded as deliberate (apps/api/fly.toml:73) | 7.38 | keep |
| ready-play-days-api-preview | personal | 1x1GB lhr | autostop off, min 1 | 6.69 | production API (docs/CORE_RESTORE.md); keep unless owner says |
| rendergate-core | personal | 1x1GB lhr | no services: can never auto-stop | 6.69 | cf-warm follow-up: Flycast/internal service so it can stop, or stop while bet is parked |
| wolventech-web | personal | 1x512MB iad | min 1 | 3.69 | cf-static queue: Cloudflare static assets |
| decebal-newsletter-cron | personal | 1x512MB lhr | no services | 3.69 | scheduled machine or Cloudflare Cron Trigger |
| mantis-crab-web | mantiscrab | 1x256MB | min 1 | 2.19 | flag |
| thaw-db | thaw-651 | 1x256MB | no autostop | 2.19 | flag |

### Correction to the starting assumption

`founder-mode/docs/STATIC_HOSTING_COST_ANALYSIS.md` (2026-09-10) listed sponsor-ledger-uk, edit-scope-ledger-uk and talk-run-card-uk with api + core at `min_machines_running = 1` ($30.24/mo). On 2026-12-19 all 12 of their machines are at min 0, api + core stopped, web/app suspended, and the repo configs on main match (cf-warm live read; commits 2649694, dbc533e, 8312381). That saving was already taken.

### Static sites on Fly that were started at read time (auto-stop, so billed only while serving)

chargewindow-app, solarquote-check-uk-app, solarquote-check-uk-web (1x512MB each), logo-handoff-card-uk-app, logo-handoff-card-uk-web, talk-run-card-uk-app (1x256MB each): $17.64/mo if they stayed up all month (3 × $3.69 + 3 × $2.19). This is the gap between the always-on and started columns of the personal row above ($38.40 − $20.76). Cloudflare static assets: $0.
