# Public discovery release

This runbook turns `apps/web` into a crawlable, hardened static release. The
default host is Cloudflare Workers static assets (section 3 and
[the Cloudflare deploy runbook](runbooks/cloudflare-deploy.md)); the Fly.io
Nginx host in section 4 is the fallback. It keeps product identity out of the starter: every bet supplies its own public
origins, name, summary, modification date, and runtime policy.

Search visibility is distribution evidence, not commercial evidence. Search
impressions, visits, AI citations, and clicks never satisfy a purchase gate.

## 1. Choose runtime policy

- `static`: no client event handlers. Staging removes Dioxus boot scripts,
  JavaScript, and WASM. Use for a public site made entirely of links, native
  HTML controls, and documents.
- `hydrate`: client event handlers exist. Staging moves generated inline
  bootstrap code into content-hashed same-origin assets so production CSP does
  not need `unsafe-inline`.

`cargo xtask stage-web` rejects `static` when rendered HTML contains a client
event handler. Do not work around this check; select `hydrate` or remove the
interaction.

## 2. Build verified SSG output

Set product values in the same process that compiles `apps/web`. These values
become canonical URLs, metadata, structured data, brand text, and app links.

```console
export PUBLIC_SITE_URL=https://your-product-domain.com
export PUBLIC_APP_URL=https://app.your-product-domain.com
export PUBLIC_PRODUCT_NAME='Product name'
export PUBLIC_PRODUCT_SUMMARY='One literal, evidence-safe explanation between 40 and 320 characters.'
export PUBLIC_SOCIAL_IMAGE_URL=https://your-product-domain.com/og.png

CARGO_INCREMENTAL=0 dx build --package web --platform web --release --ssg --fullstack true --force-sequential true --debug-symbols false
```

The exact command is verified against Dioxus CLI 0.7.10 in this workspace. It
renders every route returned by the `static_routes` server function into
`target/dx/web/release/web/public`.

## 3. Stage release boundary

```console
export PUBLIC_LAST_MODIFIED=YYYY-MM-DD
export PUBLIC_DISCOVERY_RUNTIME=static
# Use `hydrate` when any public route has client-side interactions.

cargo xtask stage-web
```

Output lands in ignored `.fly-artifacts/web`. Staging fails when compiled HTML:

- contains localhost or placeholder origins;
- lacks canonical product identity or JSON-LD;
- contains handlers under `static` policy; or
- retains inline executable scripts under `hydrate` policy.

It also writes `robots.txt`, `sitemap.xml`, `llms.txt`, and a stable IndexNow
verification key. `sitemap.xml` contains only routes present in SSG output.
Transitive asset pruning removes stale Dioxus hashes left by earlier builds;
only files reachable from current HTML, JavaScript, CSS, or WASM ship.

### Google Search Console HTML verification

When Search Console provides an HTML verification filename, rebuild staging
with the filename only:

```console
export GOOGLE_SITE_VERIFICATION_FILE=google0000000000000000.html
cargo xtask stage-web
```

Staging writes exact required body. Never commit verification tokens to this
starter.

## Cloudflare static profile (default host)

Maintain a product-owned JSON array of expected routes independently of the
generated site, for example `["/", "/guide"]`. Set `CLOUDFLARE_ROUTE_MANIFEST`
to that file. With the same SSG output and `PUBLIC_*` values above, run
`cargo xtask stage-cloudflare` with the runtime policy chosen in step 1; both
serve as plain assets, and the template's own site needs `hydrate`. Staging
checks that the product manifest matches the generated routes, each route has
exactly one matching canonical, the sitemap contains exactly those URLs, and no
extra HTML file is present. It writes a noindex `404.html` into the staged bundle.
The output is isolated at `.cloudflare-artifacts/web`; Fly staging remains at
`.fly-artifacts/web`.
The command prints the staged bundle SHA-256 after validation. It hashes files
in sorted relative-path order, with each UTF-8 path and file body preceded by
its unsigned 64-bit big-endian byte length. Empty directories do not contribute.

For an exact-commit local build, use `cargo xtask prepare-cloudflare web` from a
clean checkout, with a tracked, relative `CLOUDFLARE_ROUTE_MANIFEST` and a local
`CLOUDFLARE_WRANGLER_CONFIG`. The config's assets directory is relative to the
config file and must resolve to `.cloudflare-artifacts/web`. It runs
the SSG build under xtask's step deadline (285 seconds), checks the checkout before and after,
stages the bundle, and writes an immutable content-addressed preparation record
under `.cloudflare-artifacts/preparations/`. The record contains the commit,
route-manifest hash, Wrangler-config hash and bundle hash. Recalculate and compare the bundle hash
immediately before any future upload; a preparation record is not a deployment
receipt and does not record test or provider status.

`deploy/cloudflare/wrangler.jsonc.example` describes an assets-only Worker with
extensionless canonical URLs and 404 handling; `wrangler.toml.example` is the
same profile in TOML for products that already use it. Staging also writes
`_headers`: the Nginx security headers and CSP on every path, and one-year
`immutable` caching on fingerprinted assets only. Copy it to a private local
configuration and set the Worker name and account ID before use. It defines no routes and
disables the `workers.dev` endpoint. Staging does not upload, deploy, change
traffic, or record a provider release. A local Wrangler test does not establish
Cloudflare production behavior.

For example, place the local config at `.cloudflare-artifacts/wrangler.jsonc`
and set its assets `directory` to `./web`. The directory is relative to the
config file. The config is ignored along with generated artifacts, keeping a
clean checkout possible without putting account-specific settings in source.

The adjacent release and rollback receipt examples are empty templates, not
evidence. For a separately authorized future release, annotate the uploaded
version with exactly `rv2 sha=<git-sha> bundle=<bundle-sha256> config=<config-sha256>` from its
preparation record. After traffic has been changed, run
`cargo xtask receipt-cloudflare release <preparation.json> <version-id> <wrangler-config>`.
For an authorized rollback, use `receipt-cloudflare rollback <prior-release.json>
<version-id> <wrangler-config>`. The command reads version and deployment state
from Wrangler, requires the annotated version to carry 100% of the latest
deployment, and writes an immutable local observation. Rollback also records
the preceding version. The annotation is an operator assertion about the
uploaded bytes, and the receipt sets `public_surface_verified` to false; it is
not proof of served content, indexing, or an A/B/A rehearsal. Verify public
routes, assets, canonical URLs, sitemap and 404 independently after each change.

## 4. Fallback: configure Fly.io

Use this only when a bet cannot serve from Cloudflare.

Copy `deploy/fly.web.toml.example` to product repository as `fly.web.toml`.
Replace app name. Keep existing product region when one exists; otherwise use
recommended reversible default `lhr` for a UK bet.

```console
fly deploy --config fly.web.toml --remote-only
```

Deployment serves staged files through pinned Nginx with:

- content-hashed assets cached for one year; unversioned assets receive a short
  shared lifetime so a corrected 3D render cannot remain stale for a year;
- public 200 HTML available to a guarded CDN cache for one day, with browser
  revalidation and a documented purge on price, legal, or factual correction;
- non-200 responses and `/health` marked `private, no-store`;
- clean nested-route fallback, never a blanket SPA `200`;
- privacy-minimized access logs;
- CSP without inline scripts, framing disabled, and restrictive permissions;
  hydrated Dioxus retains required `unsafe-eval` and inline-style allowances,
  while `static` releases ship no JavaScript or WASM;
- zero guaranteed warm Machines by default. Fly suspends idle Nginx and
  autostarts on a miss; retain a warm floor only after measuring that resume
  latency damages qualified first-value completion.

The new bet must configure an edge rule for **public GET/HEAD only**. Exclude
authorisation headers, session cookies, `/api/`, `/auth/`, `/checkout/`,
`/webhooks/`, private app hosts, submissions, receipts, and personalised
responses. The origin header alone does not prove a Cloudflare hit. Verify one
uncached request and repeated `CF-Cache-Status: HIT` requests; confirm neither
private responses nor errors enter the shared cache. If public HTML becomes
personalised, replace its shared-cache policy before deployment.

Deploy only through existing Fly.io configuration after product repository has
its own app and domains.

## 5. Verify deployed surface

Run against public canonical domain, not `fly.dev` fallback:

```console
curl -fsSI "$PUBLIC_SITE_URL/"
curl -fsS "$PUBLIC_SITE_URL/robots.txt"
curl -fsS "$PUBLIC_SITE_URL/sitemap.xml"
curl -fsS "$PUBLIC_SITE_URL/llms.txt"
curl -fsS "$PUBLIC_SITE_URL/health"
```

Required checks:

- root, each sitemap route, discovery files, CSS, JS, and WASM return expected
  status and content type;
- cache headers distinguish public HTML, fingerprinted assets, unversioned
  assets, health, and missing routes; security headers remain on each;
- a public edge hit avoids origin wake-up, and an uncached suspended-resume
  request still reaches the first-value route within the bet's measured limit;
- canonical, Open Graph, description, WebSite, and WebPage metadata use public
  domain;
- Open Graph image returns `200`, uses a social-crawler-compatible raster
  format, and accurately previews this product;
- CTA reaches `PUBLIC_APP_URL` and every navigation target resolves;
- browser console has no CSP, WASM, hydration, or routing errors;
- keyboard traversal, visible focus, 200% zoom, 320 CSS-pixel reflow, reduced
  motion, labels, landmarks, and contrast meet WCAG 2.2 AA;
- mobile and desktop Lighthouse runs retain saved results; use PageSpeed
  Insights for public releases;
- Chrome UX Report data is recorded when available; “no field data” stays
  unknown, never converted into a pass.

## 6. Submit discovery endpoints

### Google Search Console

- Add domain property and complete DNS or HTML verification.
- Submit `$PUBLIC_SITE_URL/sitemap.xml`.
- Inspect root and one newly published route.
- Request indexing through Search Console UI when useful. Google Indexing API
  is not used for normal product pages.
- Record verification, sitemap status, inspected URL, and dates in bet evidence.

### IndexNow

After successful deployment:

```console
cargo xtask indexnow
```

Command first verifies deployed key file, then submits canonical root. HTTP 200
or 202 is success; every other status fails.

## 7. Capture evidence without moving gate

Record artifacts, not conclusions:

- deployed commit and Fly release;
- route and metadata checks;
- saved Lighthouse/PageSpeed results;
- Search Console verification and sitemap receipt;
- IndexNow response;
- CrUX availability or explicit absence;
- accessibility browser notes.

Do not promote from clicks, impressions, rankings, citations, praise, or this
technical readiness work. Original customer payment or usage gate remains
unchanged.
