# syntax=docker/dockerfile:1
# `apps/api` — the only server process in rust-v2.
#
# The repository had no container build at all, which meant it went from `git
# clone` to `localhost` and stopped. That is a fine starting point and a bad
# place to leave a foundation other projects are meant to be started from.
#
# Two stages: build with the full toolchain, ship a runtime image with none of
# it. What actually gets shipped is one statically-linked-ish binary and a CA
# bundle.
#
# NOT built here: the Dioxus frontends. `apps/app` and `apps/web` compile to
# wasm bundles via `dx bundle` and are static assets — they belong on a CDN or
# behind a static file server, not in the API's process. Putting them in this
# image would couple a frontend deploy to an API deploy for no reason.

# ── build ────────────────────────────────────────────────────────────────────
# `rust:1-slim-bookworm` rather than a pinned `rust:1.100.1`: rust-toolchain.toml
# pins the exact version, and rustup in the image honours it. Pinning here too
# would give two places to update and a confusing error when they disagree.
FROM rust:1-slim-bookworm AS builder

# `pkg-config`/`libssl-dev` are deliberately ABSENT. Everything in this
# workspace is rustls — deny.toml bans `native-tls` and `openssl-sys` outright —
# so needing them here would mean the ban has been breached.
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /build

# The whole build context, which `.dockerignore` allowlists to the workspace's
# sources. A hand-kept list of member manifests, copied ahead of the sources to
# cache the dependency download, fell seven members and the vendored patch
# behind and stopped the image resolving at all; `cargo xtask ci lint` checks
# that every member and patch path reaches the context instead.
COPY . .

# `--locked` so the image can never resolve a different dependency set than the
# one the gate checked.
#
# `COPY . .` invalidates this layer on any source change, so the registry, the
# toolchain rust-toolchain.toml makes rustup fetch, and `target/` live in
# BuildKit cache mounts: a rebuild recompiles what changed, not every
# dependency. A cache mount is not part of the layer, so the binary is copied
# out of `target/` inside the same RUN.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/usr/local/rustup \
    --mount=type=cache,target=/build/target \
    cargo build --release --locked -p api --features allsource-auth \
 && cp target/release/api /usr/local/bin/api

# ── runtime ──────────────────────────────────────────────────────────────────
FROM debian:bookworm-slim AS runtime

# `ca-certificates` is required, not optional: rustls verifies AllSource
# and PostHog against the system trust store, and without it every
# outbound HTTPS call fails with an opaque certificate error at runtime.
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/*

# Non-root. The process binds :4400, which needs no privilege.
RUN useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin api
USER api

COPY --from=builder /usr/local/bin/api /usr/local/bin/api

ENV HOST=0.0.0.0 \
    PORT=4400 \
    LOG_FORMAT=json

EXPOSE 4400

# Liveness, matching the endpoint's own contract: `/health` checks no
# dependency, so this restarts the container only when the process itself is
# wedged. Readiness (`/ready`) is the orchestrator's business, not Docker's —
# Docker has no way to act on "route around me" and would restart on it.
HEALTHCHECK --interval=30s --timeout=3s --start-period=10s --retries=3 \
  CMD curl -fsS "http://127.0.0.1:${PORT}/health" || exit 1

ENTRYPOINT ["/usr/local/bin/api"]
