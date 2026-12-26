//! The AllSource integration layer.
//!
//! **Layer 2, SERVER-ONLY.** `allsource` pulls `reqwest` and `tokio`, so
//! nothing here may be reached from the Dioxus apps.
//!
//! ## What this crate does and deliberately does not do
//!
//! - It **wraps** the official `allsource` SDK v0.31 (`CoreClient`,
//!   `ProjectionWorker`, `EventFolder`) — D3. Reads do not use the SDK's
//!   `QueryClient`: it cannot send `tenant_id` (see [`tenant_query`]).
//! - It **does not** define a `Projection` trait of its own. D14: the SDK's
//!   [`allsource::EventFolder`] is strictly better than a hand-rolled one
//!   (`apply -> bool` distinguishes handled from ignored; `finalize ->
//!   Option<State>` gives "this entity does not exist" for free). getformlab
//!   hand-rolled theirs only because they pin `allframe 0.1.12` and the SDK did
//!   not exist yet.
//! - It **does not** hard-code a port. Both URLs come from `rv2-shared`'s
//!   `ServerConfig`, which requires them from the environment (R6).

pub mod folders;
pub mod tenant_query;
pub mod workers;
pub mod writer;

use allsource::CoreClient;
use rv2_events::EventEnvelope;

use crate::tenant_query::TenantReader;

pub use crate::{
    folders::{PostFolder, SeedFolder, UserFolder, fold_appended},
    tenant_query::{READ_LIMIT, ReadError},
    workers::{PostsReadModel, start_posts_worker},
    writer::{AppendError, EventWriter},
};

/// The SDK types this crate's public API names: `AllSource::new`'s error, the
/// worker handle and `events_by_type_prefix`'s items. `apps/api` still depends
/// on `allsource` directly for what this crate does not wrap (`IngestEventInput`
/// and the `Error` variants the OAuth state claim matches on).
pub use allsource::{Error as SdkError, Event as SdkEvent, ProjectionHandle};

/// The Core client and the tenant-scoped reader, constructed once and cloned.
///
/// The SDK's own docs are explicit that cloning is cheap (the `reqwest` client
/// and its connection pool are shared via `Arc`) and that constructing a fresh
/// client per request is an anti-pattern. So this is a plain `Clone` struct,
/// not an `Arc<Mutex<…>>`.
#[derive(Debug, Clone)]
pub struct AllSource {
    /// Writes and projection work. Points at Core (`:3900` by convention).
    pub core: CoreClient,
    /// Tenant-scoped reads, which the SDK cannot express. Points at the Query
    /// Service (`:3902` by convention), or at Core in a single-node dev stack.
    /// See [`tenant_query`].
    reader: TenantReader,
}

impl AllSource {
    /// Build the Core client and a reader scoped to `tenant`.
    ///
    /// # Errors
    ///
    /// [`SdkError`] if the Core URL or the API key is empty — the SDK validates
    /// this at construction, which is why `ALLSOURCE_API_KEY` is required even
    /// when Core runs in dev mode and ignores its value. An empty query URL is
    /// rejected earlier, by `rv2-shared`'s `ServerConfig::from_env`.
    pub fn new(
        core_url: &str,
        query_url: &str,
        api_key: &str,
        tenant: &str,
    ) -> Result<Self, SdkError> {
        Ok(Self {
            core: CoreClient::new(core_url, api_key)?,
            reader: TenantReader::new(query_url, api_key, tenant),
        })
    }

    /// Read one entity's events and fold them, scoped to the tenant.
    ///
    /// Prefer this over `QueryClient::query_and_fold` whenever
    /// `ALLSOURCE_QUERY_URL` may point at Core: the SDK cannot send
    /// `tenant_id`, and Core answers a tenant-less query with an empty result
    /// set rather than an error. See [`tenant_query`].
    ///
    /// # Errors
    ///
    /// [`ReadError`] if the query endpoint is unreachable or fails.
    pub async fn fold_entity<F: allsource::EventFolder>(
        &self,
        entity_id: &str,
    ) -> Result<Option<F::State>, ReadError> {
        self.reader.fold_entity::<F>(entity_id).await
    }

    /// Every event whose type starts with `prefix`, scoped to the tenant.
    ///
    /// # Errors
    ///
    /// [`ReadError`] if the query endpoint is unreachable or fails.
    pub async fn events_by_type_prefix(&self, prefix: &str) -> Result<Vec<SdkEvent>, ReadError> {
        self.reader.events_by_type_prefix(prefix).await
    }

    /// A writer over the Core client.
    #[must_use]
    pub fn writer(&self) -> EventWriter {
        EventWriter::new(self.core.clone())
    }
}

/// Translate the SDK's `Event` into our `EventEnvelope`.
///
/// The two are near-identical by design — our envelope was defined to mirror
/// AllSource's wire model — but they are separate types on purpose:
/// `rv2-events` is WASM-safe and must not depend on the SDK, so the conversion
/// lives here, on the server side of the boundary.
#[must_use]
pub(crate) fn envelope_from_sdk(event: &SdkEvent) -> EventEnvelope {
    EventEnvelope {
        id: event.id.clone(),
        entity_id: event.entity_id.clone(),
        event_type: event.event_type.clone(),
        data: event.payload.clone(),
        metadata: event.metadata.clone(),
        ingested_at: event.timestamp.clone(),
        version: event.version,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clients_reject_empty_configuration_at_construction() {
        let query = "http://localhost:3902";
        assert!(AllSource::new("", query, "k", "default").is_err());
        assert!(
            AllSource::new("http://localhost:3900", query, "", "default").is_err(),
            "an empty API key must fail at construction, not at first request"
        );
        assert!(AllSource::new("http://localhost:3900", query, "ask_x", "default").is_ok());
    }

    #[test]
    fn sdk_events_convert_field_for_field() {
        let sdk = SdkEvent {
            id: "evt-1".into(),
            event_type: "content.post.created".into(),
            entity_id: "post:abc".into(),
            payload: serde_json::json!({"type": "PostCreated"}),
            metadata: serde_json::json!({"source": "test"}),
            timestamp: "2026-08-11T09:00:00Z".into(),
            version: Some(3),
            tenant_id: Some("default".into()),
            valid_from: None,
            valid_to: None,
        };
        let env = envelope_from_sdk(&sdk);
        assert_eq!(env.id, "evt-1");
        assert_eq!(env.entity_id, "post:abc");
        assert_eq!(env.event_type, "content.post.created");
        assert_eq!(env.ingested_at, "2026-08-11T09:00:00Z");
        assert_eq!(env.version, Some(3));
        assert_eq!(env.data, sdk.payload);
    }
}
