# Cloudflare deploy

The default hosting for a bet built on rust-v2:

| Surface | Host | Template |
|---|---|---|
| `apps/web` SSG pages | Cloudflare Workers static assets | `deploy/cloudflare/wrangler.jsonc.example` |
| `apps/app` CSR shell | Cloudflare Workers static assets, plus a Worker on `/assets/*` only | `deploy/cloudflare/wrangler.app.jsonc.example`, `deploy/cloudflare/app-assets-worker.js` |
| `apps/api` | Fly, scale to zero | `deploy/fly.api.toml.example` |
| AllSource Core | Fly, private, scale to zero, one volume | `deploy/fly.core.toml.example` |

Static asset requests are free and unlimited on every Workers plan, so the
public pages cost nothing to serve and wake no Machine. Fly keeps only what
needs a server. The Fly static examples (`deploy/fly.web.toml.example`,
`deploy/fly.app.toml.example` with Nginx) stay as the fallback for a bet that
cannot use Cloudflare; [DISCOVERY_RELEASE.md](../DISCOVERY_RELEASE.md) and
[APP_RELEASE.md](../APP_RELEASE.md) describe them.

Every production change below (zone, DNS, SSL mode, `wrangler versions
deploy`, `fly deploy`, `fly scale`) is the owner's call. Prepare it, then ask.

## 1. Zone onboarding

1. Add the domain to the Cloudflare account on the Free plan.
2. Compare the imported records with the live registrar zone before changing
   anything. Missing MX, TXT ownership or DKIM records break mail and Search
   Console verification silently.
3. Records that stay **DNS only** (grey cloud): mail (`MX`, Resend `send`,
   `rsend`, DKIM `TXT`), ownership `TXT`, and anything pointing at a Fly app
   you reach by its own certificate, such as `api.` while Fly terminates TLS
   for it. Public site and app hosts are served by the Worker custom domain
   and need no record of their own (step 3).
4. Disable DNSSEC at the registrar, then replace its nameservers with the two
   Cloudflare assigns. The portfolio's registrar is Unstoppable Domains; its
   change is queued, not immediate.
5. Wait for Cloudflare to report the zone **Active** and for `1.1.1.1` and
   `8.8.8.8` to return only Cloudflare nameservers:
   `dig +short NS <domain> @1.1.1.1`.
6. Re-enable DNSSEC from Cloudflare once active.

## 2. SSL

SSL/TLS mode **Full (strict)**. Never Flexible: Flexible sends plain HTTP to
the origin, and a Fly origin with `force_https = true` answers that with a
redirect to HTTPS, which loops. Enable Always Use HTTPS.

## 3. Prepare and upload a version

Copy the template to the ignored artifacts folder and fill in the Worker name
and account ID. `prepare-cloudflare` rejects the placeholders, `routes`, and
`workers_dev = true`. The web config has no Worker script: `main`, `binding`
and `run_worker_first` are rejected there. The app config must carry exactly
`main` (a tracked file; its SHA-256 goes in the preparation record),
`binding = "ASSETS"` and `run_worker_first = ["/assets/*"]`.

```console
cp deploy/cloudflare/wrangler.jsonc.example .cloudflare-artifacts/wrangler.jsonc
# edit: name, account_id, assets.directory = "./web"
cp deploy/cloudflare/wrangler.app.jsonc.example .cloudflare-artifacts/wrangler.app.jsonc
# edit: name, account_id, assets.directory = "./app",
#       main = "../deploy/cloudflare/app-assets-worker.js"
```

Build, stage and record each surface from a clean checkout with the
`PUBLIC_*` values from the release docs, including
`PUBLIC_DISCOVERY_RUNTIME` (`static`, or `hydrate` when a public page has
client event handlers):

```console
CLOUDFLARE_ROUTE_MANIFEST=deploy/routes.json \
CLOUDFLARE_WRANGLER_CONFIG=.cloudflare-artifacts/wrangler.jsonc \
  cargo xtask prepare-cloudflare web

CLOUDFLARE_WRANGLER_CONFIG=.cloudflare-artifacts/wrangler.app.jsonc \
  cargo xtask prepare-cloudflare app
```

Each run writes `_headers` into the bundle (security headers on every path;
`private, no-store` and `X-Robots-Tag: noindex` on every app response;
`immutable` only on fingerprinted assets) and an immutable record under
`.cloudflare-artifacts/preparations/<surface>-<sha>-<bundle>-<config>.json`.
Check what Wrangler would upload without touching the account:

```console
wrangler deploy --dry-run --config .cloudflare-artifacts/wrangler.jsonc --outdir <scratch>
```

Upload a version without sending it traffic, annotated with the record's
values so the receipt can match it later:

```console
wrangler versions upload --config .cloudflare-artifacts/wrangler.jsonc \
  --message "rv2 sha=<git_sha> bundle=<bundle_sha256> config=<config_sha256>"
```

The command prints a preview URL. Open it and check the routes, the 404, the
headers and, for the app, sign-in against the API. Prove a version on that
preview URL or another real `workers.dev` deploy, never on `wrangler dev`:
the local runtime matched assets before `_redirects`, production applies
`_redirects` first, and a rule that was harmless locally broke production.

The app's SPA fallback is `assets.not_found_handling =
"single-page-application"` in its Wrangler config, which answers every path
with no asset, asset paths included. On a live `workers.dev` deploy
(2026-12-20) SPA mode with no Worker script served `/assets/nope.js` as 200
`text/html`, with and without `Sec-Fetch-Mode: navigate`, so a stale chunk URL
boots as HTML. `deploy/cloudflare/app-assets-worker.js` on `run_worker_first =
["/assets/*"]` fixed it on the same deploy: real JS, wasm and CSS 200 with
their own content types, `/assets/nope.js` 404 `no-store`, a deep link 200
HTML. Requests under `/assets/` are Worker invocations (Free plan: 100,000 a
day); everything else stays a free asset hit. The app config sets
`observability.logs.invocation_logs = false`, and `prepare-cloudflare` requires
it: Workers Logs invocation logs persist each request's URL, query string
included, with request metadata, and the Worker itself logs nothing, so
disabling them keeps request data out of Cloudflare's log store. Any Worker
script added to these examples that promises to omit request data sets the same
key. Check
`curl -sI <preview>/assets/nope.js` returns 404 before deploy. Never add a `/* /index.html 200` catch-all to `_redirects`: in
production it ran before asset matching and answered the real JS bundle with
`index.html`, so the app never booted while every HTML check stayed green.
`prepare-cloudflare` refuses a bundle whose `_redirects` rewrites a wildcard
or a `:placeholder` source with 200. The API's `CORS_ORIGINS`
does not include the preview host, so authenticated calls fail there; check
those on the production hostname after deploy.

## 4. Deploy, verify, roll back

Owner-gated. Send the version to all traffic:

```console
wrangler versions deploy <version-id>@100% --config .cloudflare-artifacts/wrangler.jsonc
cargo xtask receipt-cloudflare release \
  .cloudflare-artifacts/preparations/<record>.json <version-id> .cloudflare-artifacts/wrangler.jsonc
```

Attach the hostname once, on the first deploy. Which way depends on whether
the hostname already has a DNS record:

- **Hostname already served (a bet moving off Fly).** The zone has a proxied
  record for it, and Cloudflare refuses a Custom Domain on a hostname with an
  existing CNAME record. Add a Worker Route instead: Workers → the Worker →
  Settings → Domains & Routes → Add route, pattern `example.com/*`, zone
  `example.com` (and `app.example.com/*` on the app Worker). A route on a
  proxied record sends matching requests to the Worker and needs no DNS
  change; the old origin behind the record stops receiving traffic and can be
  parked once the checks below pass. Rollback is deleting the route.
- **Hostname free (a new bet).** Add custom domain (`example.com`, then
  `app.example.com` on the app Worker). Cloudflare creates the DNS record and
  certificate.

Deleting an existing record to make room for a Custom Domain is a DNS change
and owner-gated; the route needs none.

Verify on the production hostname, never the preview URL:

```console
curl -sI https://example.com/            # 200, security headers, cache-control
curl -sI https://example.com/missing     # 404, noindex page
curl -sI https://example.com/assets/<fingerprinted file>   # immutable
curl -sI https://app.example.com/dashboard   # 200, private, no-store, x-robots-tag
curl -sI https://api.example.com/health      # from Fly; never cached
```

A page returning 200 does not prove the app boots. Fetch the shell, take the
script, wasm and stylesheet it references, and request each one. The shell
may reference only the JS, which then loads the wasm: when the grep finds no
`.wasm`, take its path from that JS, or from the `.wasm` file in the bundle's
assets directory, and request it all the same:

```console
curl -s https://app.example.com/ | grep -oE '/assets/[^"]+\.(js|wasm|css)' | sort -u
curl -s https://app.example.com/assets/<referenced>.js | grep -oE '[^"/]+\.wasm' | sort -u
curl -sI https://app.example.com/assets/<referenced>.js     # a javascript content-type, never text/html
curl -sI https://app.example.com/assets/<referenced>.wasm   # content-type: application/wasm
curl -sI https://app.example.com/assets/<referenced>.css    # content-type: text/css
```

A `text/html` content type on any of them means a rewrite is serving the shell
in place of the asset. Run the same check on the preview URL before deploy.

Read `cf-cache-status` on each: a static asset served by the Worker is not a
zone cache hit and may show none; an API path must never show `HIT`. Every
authenticated or personalised response, from the app shell or the API, must
carry `Cache-Control: private, no-store`.

Roll back to the previous version only if that version passed the asset
check above, on its preview URL or in production. A rollback target that was
never checked can carry the same defect: once, the previous version served
`index.html` for its assets too, and the fix was removing the route so traffic
went back to the origin. With no checked version, delete the route so the
old origin answers again; a new bet on a Custom Domain has no origin behind
it, so fix forward with a version that passes.


```console
wrangler rollback <previous-version-id> --config .cloudflare-artifacts/wrangler.jsonc
cargo xtask receipt-cloudflare rollback \
  .cloudflare-artifacts/receipts/release-<deployment>.json <previous-version-id> .cloudflare-artifacts/wrangler.jsonc
```

A receipt records what Wrangler reported, not what the domain serves; repeat
the `curl` checks after a rollback.

## 5. Account guard rails

- **Spend.** The Free plan has no bill. Before buying Workers Paid ($5/month
  per account, not per Worker), set a billing notification under Manage
  Account → Notifications → Billing and a budget alert, and review usage
  monthly. Static asset requests stay free on Paid too.
- **API token.** Deploy with a token scoped to the one account with
  *Workers Scripts: Edit* only, plus *Zone: Read* and *Workers Routes: Edit*
  on the bet's zone when attaching a domain. Never a Global API Key. Store it
  as `CLOUDFLARE_API_TOKEN` outside the repo.
- **Limits.** Free plan: 20,000 files per version and 25 MiB per file;
  `_headers` takes at most 100 rules, which `xtask` enforces.

## 6. Media on R2

Large or user-visible media (renders, video, downloads) goes to R2 rather than
the asset bundle: no egress charge, storage $0.015/GB-month, rising to
$0.0185/GB-month for subscriptions started on or after 2027-01-01. Serve it
from a custom domain on the bucket, never the `r2.dev` URL, which is rate
limited. Creating a bucket is owner-gated.

## 7. What stays on Fly, and why

- **AllSource Core** needs a persistent disk for its WAL and data directory.
  Cloudflare Containers need Workers Paid and document no persistent disk, so
  Core does not move. It runs private (Flycast address, no public IP) with
  `auto_stop_machines = "suspend"` and `min_machines_running = 0`.
- **apps/api** talks to Core and holds secrets. It scales to zero the same
  way. It reaches Core at `http://<core-app>.flycast:3900`: only traffic through
  the Fly proxy wakes a suspended Machine, and an `.internal` address does not.
- A bet keeps a warm Machine only with a measured reason (checkout, webhook or
  submission reliability) recorded in its own repo next to the `fly.*.toml`
  that sets `min_machines_running = 1`.

sponsor-ledger-uk, edit-scope-ledger-uk and talk-run-card-uk already run Core
this way with `auto_stop_machines = "stop"`. Not verified by the template's
tests: Flycast wake-up of a suspended (rather than stopped) Core with a volume,
first-request latency after suspend, and whether Cloudflare marks preview
URLs noindex. Measure them on the first bet that deploys this profile.
