//! Post endpoints — the write path and both read paths.
//!
//! ## Which read path, and why (§4.2)
//!
//! - `GET /posts/{id}` → **fold-on-read**. `entity_id` is known and the stream
//!   is a handful of events, so a tenant-scoped fold is one HTTP call and is
//!   perfectly fresh.
//! - `GET /posts` → **the posts worker**, since folding on read scans every
//!   `content.post.*` event on every page load. Until the worker has started
//!   and caught up (`build_state`), the list folds on read.
//!
//! ## Authorization (R4)
//!
//! Every mutating handler re-reads the post and calls the named predicate in
//! `rv2_domain::post`. Reading current state before authorizing is the whole
//! point: the actor's claim about ownership is never trusted.

use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use chrono::Utc;
use rv2_api_types::{CreatePostRequest, ListPostsQuery, PostView, UpdatePostRequest};
use rv2_domain::post;
use rv2_events::{DomainEvent, StreamKind, stream};
use uuid::Uuid;

use crate::infrastructure::{auth::ExtractAuthUser, error::ApiError, state::AppState};

/// Fold one post's stream on read.
async fn load(state: &AppState, id: Uuid) -> Result<PostView, ApiError> {
    // `rv2_allsource::tenant_query` rather than `QueryClient::query_and_fold`:
    // Core scopes reads by tenant and returns an EMPTY result — HTTP 200, no
    // error — when `tenant_id` is absent, and the SDK's `QueryEventsParams` has
    // no field for it. Against Core the SDK path therefore reads nothing
    // forever, which made this handler 404 immediately after a successful
    // append. See that module's docs.
    state
        .allsource
        .fold_entity::<rv2_allsource::PostFolder>(&stream(StreamKind::Post, id))
        .await?
        .ok_or(ApiError::NotFound { kind: "post" })
}

/// `POST /posts` — the write half of the vertical slice.
///
/// The id is minted **here**, server-side. That is what lets the WASM crates
/// stay free of `getrandom` (§2.2 trap 1): ids travel to the browser in DTOs
/// and are never generated there.
///
/// # Errors
///
/// 422 on validation failure, 502 if AllSource rejects the append.
pub async fn create(
    State(state): State<Arc<AppState>>,
    ExtractAuthUser(actor): ExtractAuthUser,
    Json(request): Json<CreatePostRequest>,
) -> Result<(StatusCode, Json<PostView>), ApiError> {
    let id = Uuid::new_v4();
    let event = post::create(id, actor.id, Utc::now(), &request)?;
    state.writer.append(&event).await?;

    // Read back through the same fold the query path uses, rather than
    // synthesising a response from the request. If the append and the fold ever
    // disagree, the caller sees it immediately instead of on the next page load.
    let view = load(&state, id).await?;

    // rust-v1 tracked from the server-action middleware; this is the same event
    // from the equivalent place. Note there is no `.await` and no `?`: `track`
    // is synchronous and infallible by construction, so an analytics outage
    // cannot add latency to a publish, let alone turn one into a 500.
    state.analytics.track(
        rv2_analytics::TrackedEvent::new("post_published")
            .actor(actor.id.to_string())
            .property("post_id", id.to_string())
            .property("title_length", request.title.len()),
    );

    Ok((StatusCode::CREATED, Json(view)))
}

/// `GET /posts` — from the posts worker, falling back to a store scan.
///
/// The scan serves the request until the worker has started and caught up:
/// mid-replay its read model is a partial list. It reads every
/// `content.post.*` event.
///
/// ## Pagination
///
/// `?limit=&offset=`, defaulting to the first [`ListPostsQuery::DEFAULT_LIMIT`]
/// and capped at [`ListPostsQuery::MAX_LIMIT`]. This endpoint previously
/// returned **every** post, which is a response size that grows with the store
/// and gives no signal at all until it is already a problem.
///
/// Paginating in memory rather than in the query is deliberate and is not
/// laziness: the read model *is* the full map — the worker holds it in process —
/// so there is no cheaper source to page from. What the limit bounds is the
/// serialized response and the client's parse, which are the parts that scale
/// with the store.
///
/// # Errors
///
/// 502 if AllSource is unreachable on the fallback path.
pub async fn list(
    State(state): State<Arc<AppState>>,
    ExtractAuthUser(_actor): ExtractAuthUser,
    Query(query): Query<ListPostsQuery>,
) -> Result<Json<Vec<PostView>>, ApiError> {
    let mut posts: Vec<PostView> =
        if let Some(handle) = state.posts_handle().filter(|h| h.is_caught_up()) {
            // Bind the `Arc<RwLock<_>>` before locking: `handle.state()` returns by
            // value, so locking it inline would drop the temporary while borrowed.
            let shared = handle.state();
            let guard = shared.read().await;
            guard.posts().cloned().collect()
        } else {
            tracing::debug!("posts worker not caught up; falling back to a full fold-on-read");
            fold_all_posts(&state).await?
        };

    // Newest first, then by id, so the order is total and the page boundaries
    // below are stable across requests.
    posts.sort_by(|a, b| {
        b.created_at
            .cmp(&a.created_at)
            .then_with(|| a.id.cmp(&b.id))
    });

    let page: Vec<PostView> = posts
        .into_iter()
        .skip(query.resolved_offset())
        .take(query.resolved_limit())
        .collect();
    Ok(Json(page))
}

/// How many events one fallback scan will read.
///
/// This is a ceiling, not a page size — the fallback has to see a whole stream
/// to fold it, so it cannot page. Crossing it means the fold is now working
/// from a truncated history and some posts will be **wrong**, not merely
/// missing, which is why hitting it logs at `error`.
const FALLBACK_SCAN_LIMIT: usize = rv2_allsource::READ_LIMIT;

/// The `GET /posts` fallback: scan every post event and fold per entity.
async fn fold_all_posts(state: &AppState) -> Result<Vec<PostView>, ApiError> {
    use std::collections::BTreeMap;

    let events = state
        .allsource
        .events_by_type_prefix("content.post.")
        .await?;

    // A truncated scan and a complete one are the same shape, so the only way
    // to tell them apart is to check — otherwise the first symptom is a user
    // reporting that an edit "did not save", long after the store crossed the
    // line.
    if events.len() >= FALLBACK_SCAN_LIMIT {
        tracing::error!(
            limit = FALLBACK_SCAN_LIMIT,
            "the GET /posts fallback scan hit its event ceiling; folds are now computed from a \
             TRUNCATED history and may be incorrect. The projection worker needs to be running, \
             or this path needs a paged scan."
        );
    }

    // Group by stream, then fold each stream with the *same* folder the
    // per-entity path uses, so the two cannot drift.
    let mut by_entity: BTreeMap<String, Vec<rv2_allsource::SdkEvent>> = BTreeMap::new();
    for event in events {
        by_entity
            .entry(event.entity_id.clone())
            .or_default()
            .push(event);
    }
    Ok(by_entity
        .values()
        .filter_map(|events| allsource::fold_events::<rv2_allsource::PostFolder>(events))
        .collect())
}

/// `GET /posts/{id}` — fold-on-read.
///
/// # Errors
///
/// 404 if the stream is empty or the post was deleted.
pub async fn get_one(
    State(state): State<Arc<AppState>>,
    ExtractAuthUser(_actor): ExtractAuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<PostView>, ApiError> {
    Ok(Json(load(&state, id).await?))
}

/// `PATCH /posts/{id}`.
///
/// # Errors
///
/// 404 if absent, 403 if the actor is not the author, 422 on validation.
pub async fn update(
    State(state): State<Arc<AppState>>,
    ExtractAuthUser(actor): ExtractAuthUser,
    Path(id): Path<Uuid>,
    Json(request): Json<UpdatePostRequest>,
) -> Result<Json<PostView>, ApiError> {
    let existing = load(&state, id).await?;
    if !post::can_edit_post(actor.id, &existing) {
        return Err(ApiError::Forbidden);
    }
    let event = post::edit(id, Utc::now(), &request)?;
    state.writer.append(&event).await?;
    Ok(Json(load(&state, id).await?))
}

/// `DELETE /posts/{id}`.
///
/// # Errors
///
/// 404 if absent, 403 if the actor is not the author.
pub async fn delete(
    State(state): State<Arc<AppState>>,
    ExtractAuthUser(actor): ExtractAuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    let existing = load(&state, id).await?;
    if !post::can_delete_post(actor.id, &existing) {
        return Err(ApiError::Forbidden);
    }
    let event: DomainEvent = post::delete(id, Utc::now());
    state.writer.append(&event).await?;
    Ok(StatusCode::NO_CONTENT)
}
