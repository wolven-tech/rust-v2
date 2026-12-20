//! `AppState` and its construction.

use std::sync::{Arc, OnceLock};

use allframe::resilience::KeyedRateLimiter;
use rv2_allsource::{AllSource, EventWriter, PostsReadModel, ProjectionHandle, start_posts_worker};
use rv2_analytics::Analytics;
use rv2_shared::ServerConfig;

use crate::infrastructure::auth::oauth_routes::OAuthRuntime;
use crate::infrastructure::auth::{ApiBetterAuth, build_auth};

/// Everything a handler can reach.
pub struct AppState {
    pub allsource: AllSource,
    pub writer: EventWriter,
    /// The posts continuous projection (§4.2), set once the worker has started in
    /// the background (`build_state`). Empty until then, or for good if it could
    /// not start; `GET /posts` folds on read meanwhile. See
    /// [`Self::posts_handle`].
    pub posts: Arc<OnceLock<ProjectionHandle<PostsReadModel>>>,
    pub auth: Arc<ApiBetterAuth>,
    /// `Some` when a sign-in provider is configured. See [`OAuthRuntime`].
    pub oauth: Option<OAuthRuntime>,
    pub cors_origins: Vec<String>,
    /// Replaces rust-v1's `packages/kv` Upstash limiter (D20). Keyed by client
    /// ip; in-memory, because a rate-limit counter is explicitly *not* an event
    /// (D19 / §9.2).
    pub rate_limiter: KeyedRateLimiter<String>,
    /// `TRUSTED_PROXY_HOPS`. `0` means the limiter ignores `x-forwarded-for`
    /// and keys on the socket address — see `infrastructure::rate_limit`, where
    /// trusting the header by default was both a bypass and an unbounded-memory
    /// vector.
    pub trusted_proxy_hops: usize,
    /// Replaces rust-v1's `packages/analytics` (PostHog). `Disabled` without
    /// `POSTHOG_API_KEY`, which is a supported state — a missing analytics key
    /// must never fail a request that would otherwise have succeeded.
    pub analytics: Analytics,
    /// Where single-use claims and audit events are written. See [`Coordination`].
    pub coordination: Coordination,
    /// Failure switches for tests. Only compiled with the `test-faults` feature.
    #[cfg(feature = "test-faults")]
    pub faults: Faults,
}

/// Where state that must hold across API instances is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coordination {
    /// AllSource Core. Single-use claims and audit events are shared by every instance.
    Shared,
    /// This process only. Safe for one instance and for tests; not across
    /// instances, so only compiled with the `test-faults` feature.
    #[cfg(feature = "test-faults")]
    Local,
}

/// Failure switches, read on each use and flipped by tests while an app is running.
/// Each one makes the named write fail as an outage would.
#[derive(Debug, Default)]
pub struct Faults {
    pub audit_down: std::sync::atomic::AtomicBool,
    pub claims_down: std::sync::atomic::AtomicBool,
    pub settle_down: std::sync::atomic::AtomicBool,
}

impl AppState {
    /// The posts worker, once started. Check `is_caught_up` before serving its
    /// read model.
    #[must_use]
    pub fn posts_handle(&self) -> Option<&ProjectionHandle<PostsReadModel>> {
        self.posts.get()
    }

    /// Whether the switch `pick` names is on. A constant `false` without the
    /// `test-faults` feature, so a serving build carries no switch to read.
    #[cfg(feature = "test-faults")]
    pub(crate) fn fault(&self, pick: fn(&Faults) -> &std::sync::atomic::AtomicBool) -> bool {
        pick(&self.faults).load(std::sync::atomic::Ordering::Relaxed)
    }

    #[cfg(not(feature = "test-faults"))]
    #[expect(clippy::unused_self)]
    pub(crate) const fn fault(&self, _pick: fn(&Faults) -> &std::sync::atomic::AtomicBool) -> bool {
        false
    }
}

/// Build the whole application state from configuration.
///
/// The posts projection worker starts in the background, off the boot path;
/// see the note in the body.
///
/// # Errors
///
/// A `String` describing the first fatal failure — an unusable AllSource URL or
/// an auth stack that will not build. Both are configuration errors, so failing
/// at boot is correct.
pub async fn build_state(config: &ServerConfig) -> Result<AppState, String> {
    build_state_inner(config, Coordination::Shared).await
}

/// [`build_state`] with the coordination mode chosen by the caller. Only
/// compiled with the `test-faults` feature: a serving build always shares.
///
/// # Errors
///
/// As [`build_state`].
#[cfg(feature = "test-faults")]
pub async fn build_state_with(
    config: &ServerConfig,
    coordination: Coordination,
) -> Result<AppState, String> {
    build_state_inner(config, coordination).await
}

async fn build_state_inner(
    config: &ServerConfig,
    coordination: Coordination,
) -> Result<AppState, String> {
    let allsource = AllSource::new(
        &config.allsource_core_url,
        &config.allsource_query_url,
        &config.allsource_api_key,
        &config.allsource_tenant_id,
    )
    .map_err(|e| format!("could not construct AllSource clients: {e}"))?;

    let auth = build_auth(config)
        .await
        .map_err(|e| format!("could not build the auth stack: {e}"))?;

    // Cannot fail the boot: degrades to a no-op when its key is absent, which
    // is what makes `cargo run -p api` work on a fresh clone with no vendor
    // accounts at all.
    let analytics = Analytics::from_env().await;

    // Started off the boot path: against an unreachable Core every SDK call
    // rides out the 20 s restart window, and hydration plus consumer
    // registration would hold the boot for both. Until the handle is set, and
    // for good if the start fails, `GET /posts` folds on read and `/ready`
    // treats the worker as not running.
    let posts = Arc::new(OnceLock::new());
    let slot = Arc::clone(&posts);
    let core = allsource.core.clone();
    tokio::spawn(async move {
        match start_posts_worker(core).await {
            Ok(handle) => {
                let _ = slot.set(handle);
            }
            Err(error) => {
                tracing::warn!(%error, "posts worker did not start; GET /posts folds on read");
            }
        }
    });

    Ok(AppState {
        writer: allsource.writer(),
        allsource,
        posts,
        auth,
        oauth: OAuthRuntime::from_config(config),
        cors_origins: config.cors_origins.clone(),
        // 60 rps sustained, 120 burst, per client ip. Generous enough that a
        // normal SPA never notices and tight enough to blunt a scripted abuse
        // loop; tune once there is real traffic to measure.
        rate_limiter: KeyedRateLimiter::new(60, 120),
        trusted_proxy_hops: config.trusted_proxy_hops,
        analytics,
        coordination,
        #[cfg(feature = "test-faults")]
        faults: Faults::default(),
    })
}
