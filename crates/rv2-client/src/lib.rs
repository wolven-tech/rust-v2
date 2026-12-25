//! Typed HTTP client for `apps/api`.
//!
//! **Layer 2, WASM-safe.** One function per endpoint the Dioxus app calls, all
//! sharing a base URL. Routes no view calls have no function until one does.
//!
//! ## Why `gloo-net` and not `reqwest` (D16)
//!
//! `gloo-net` is a thin `fetch` wrapper — materially smaller in the bundle —
//! and it is the `wasm32` path getformlab's frontends already run in
//! production. `reqwest`'s wasm backend drags a much larger tree in.
//!
//! ## Why there is no token here (D17)
//!
//! The session is an **HttpOnly cookie** issued by better-auth. The WASM client
//! never sees it, which removes the entire XSS-token-theft class. Every request
//! therefore sets [`RequestCredentials::Include`] so the browser attaches the
//! cookie; `apps/api` must answer with `Access-Control-Allow-Credentials: true`
//! and an explicit origin (never `*`, which is illegal with credentials).
//!
//! ## Cost accepted (§6.1)
//!
//! Because the architecture rejects Dioxus server functions, this layer is
//! hand-written rather than generated: one function per endpoint the app calls.
//! That is the price of the clean WASM boundary.

use gloo_net::http::{Request, RequestBuilder};
use rv2_a2ui::{ActionRequest, ClientMessage, ErrorMessage, ServerMessage, parse_jsonl};
use rv2_api_types::{CreatePostRequest, ErrorResponse, ListPostsQuery, PostView, SessionView};
use uuid::Uuid;
use web_sys::RequestCredentials;

/// Where `apps/api` lives, baked in at compile time.
///
/// A WASM bundle has no environment to read at runtime, so this is an
/// `option_env!` resolved by the build. The default matches the port allocation
/// carried over from rust-v1 (api 4400, web 4401, app 4402).
#[must_use]
pub fn api_base() -> &'static str {
    option_env!("PUBLIC_API_URL").unwrap_or("http://localhost:4400")
}

/// Anything that can go wrong talking to `apps/api`.
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    /// The request never completed — offline, DNS, CORS preflight rejection.
    #[error("network error: {0}")]
    Network(String),
    /// The server answered with a non-2xx status and a parseable body.
    #[error("{code}: {message}")]
    Api {
        status: u16,
        code: String,
        message: String,
    },
    /// The server answered but the body was not what the contract promised.
    #[error("could not decode response: {0}")]
    Decode(String),
}

impl ApiError {
    /// Whether this error means "not signed in".
    ///
    /// `apps/app`'s shell uses it to decide between "redirect to /login" and
    /// "show an error", so it lives here rather than being re-derived from a
    /// status code at each call site.
    #[must_use]
    pub const fn is_unauthenticated(&self) -> bool {
        matches!(self, ApiError::Api { status: 401, .. })
    }
}

impl From<gloo_net::Error> for ApiError {
    fn from(error: gloo_net::Error) -> Self {
        ApiError::Network(error.to_string())
    }
}

/// Attach the session cookie to a request (D17).
fn authed(builder: RequestBuilder) -> RequestBuilder {
    builder.credentials(RequestCredentials::Include)
}

/// The error for a non-2xx answer.
///
/// Every non-2xx from `apps/api` is an `ErrorResponse`. If it is not, surface
/// the raw body rather than inventing a code — a proxy or a panic-in-middleware
/// produces HTML, and hiding that makes it much harder to diagnose.
fn api_error(status: u16, text: String) -> ApiError {
    match serde_json::from_str::<ErrorResponse>(&text) {
        Ok(e) => ApiError::Api {
            status,
            code: e.code,
            message: e.message,
        },
        Err(_) => ApiError::Api {
            status,
            code: "unexpected_response".to_string(),
            message: text,
        },
    }
}

/// A serializable query as URL pairs, absent (`null`) fields left out.
fn query_pairs<T: serde::Serialize>(query: &T) -> Vec<(String, String)> {
    let Ok(serde_json::Value::Object(fields)) = serde_json::to_value(query) else {
        return Vec::new();
    };
    fields
        .into_iter()
        .filter_map(|(name, value)| match value {
            serde_json::Value::Null => None,
            serde_json::Value::String(text) => Some((name, text)),
            other => Some((name, other.to_string())),
        })
        .collect()
}

/// Send a request and decode the response, mapping errors uniformly.
async fn send<T: serde::de::DeserializeOwned>(
    request: gloo_net::http::Request,
) -> Result<T, ApiError> {
    let response = request.send().await?;
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|e| ApiError::Decode(e.to_string()))?;

    if !(200..300).contains(&status) {
        return Err(api_error(status, text));
    }

    serde_json::from_str(&text).map_err(|e| ApiError::Decode(e.to_string()))
}

/// Send a request, check the status, and throw the body away.
///
/// For the routes whose success carries no data — a sign-in that sets a cookie,
/// a sign-out, a `204` delete. Checking the status is the whole job: the
/// alternative is what `sign_out` used to do, which was to ignore it and report
/// success for a request the server refused.
async fn discard_body(request: gloo_net::http::Request) -> Result<(), ApiError> {
    let response = request.send().await?;
    let status = response.status();
    if (200..300).contains(&status) {
        return Ok(());
    }

    // The status is the answer; an unreadable body only costs the message.
    Err(api_error(status, response.text().await.unwrap_or_default()))
}

// ═════════════════════════════════════════════════════════════════════════════
// Auth — better-auth's own routes, mounted under `/auth` on apps/api
// ═════════════════════════════════════════════════════════════════════════════

/// `GET /me`. `Ok(None)` means "not signed in".
///
/// `apps/app` calls this once at mount inside a `use_resource`; `None` →
/// redirect to `/login`. That replaces rust-v1's Next.js `proxy.ts` middleware
/// redirect (§7 item 4).
///
/// ## Why `/me` and not better-auth's `/auth/get-session`
///
/// §5.3 names `GET /auth/get-session` as the bootstrap call, and that route
/// does exist and does work — but it answers with better-auth's **own**
/// envelope, `{"session": {...}, "user": {...}}`, with camelCase keys and its
/// `User` shape. Deserializing that into [`SessionView`] fails, and it fails as
/// a *decode* error rather than a 401, so the shell would neither show a
/// session nor redirect to login: the user would sit on a blank authenticated
/// page forever. Observed in a browser, not reasoned about.
///
/// `/me` is `apps/api`'s normalized projection of the same session — the same
/// principal the handlers see, in our own DTO, answering 401 when absent. That
/// keeps better-auth's response shape an implementation detail of the auth
/// router instead of part of the client contract.
///
/// # Errors
///
/// [`ApiError`] for anything other than a clean answer.
pub async fn get_session() -> Result<Option<SessionView>, ApiError> {
    let url = format!("{}/me", api_base());
    match send::<SessionView>(authed(Request::get(&url)).build()?).await {
        Ok(session) => Ok(Some(session)),
        Err(e) if e.is_unauthenticated() => Ok(None),
        Err(e) => Err(e),
    }
}

/// The body better-auth's credential route expects.
///
/// A typed struct rather than an inline `json!`, so a renamed field is a
/// compile error rather than a 400 discovered in a browser.
#[derive(serde::Serialize)]
struct SignInRequest<'a> {
    email: &'a str,
    password: &'a str,
}

#[derive(serde::Serialize)]
struct SignUpRequest<'a> {
    name: &'a str,
    email: &'a str,
    password: &'a str,
}

/// `POST /auth/sign-in/email`.
///
/// On success better-auth sets the **HttpOnly session cookie**; that is the
/// entire result, and it is why this returns `()` rather than a token. The
/// response body does carry one, and the browser must never see it (D17) — so
/// it is deliberately discarded here rather than plumbed into a signal where
/// some later call site would be tempted to store it.
///
/// ## Why this exists
///
/// It did not, and `apps/app`'s login screen was a **native HTML form POST**
/// aimed straight at this route: `method="post"`, `action="…/auth/sign-in/email"`.
/// Three things made that unable to work, each fatal alone —
///
/// 1. a native submit sends `application/x-www-form-urlencoded`, and
///    better-auth answers JSON-or-400;
/// 2. `rv2_ui::TextField` rendered no `name` attribute, so the body was empty
///    anyway;
/// 3. the fields held no state, so there was nothing to send.
///
/// It also navigated the browser away from the SPA to the API origin, which is
/// not a login flow. The API side was fine the whole time, and the vertical
/// slice passed, because that test drives the API with JSON directly and never
/// touches the form. Found by signing in with a real browser.
///
/// # Errors
///
/// [`ApiError`]; bad credentials surface as `Api { status: 401, .. }`.
pub async fn sign_in(email: &str, password: &str) -> Result<(), ApiError> {
    let url = format!("{}/auth/sign-in/email", api_base());
    let body = SignInRequest { email, password };
    discard_body(authed(Request::post(&url)).json(&body)?).await
}

/// `POST /auth/sign-up/email`: creates the account and, like sign-in, sets the
/// HttpOnly session cookie, so the caller is signed in when it returns.
///
/// # Errors
///
/// [`ApiError`]; an address already registered or a password under the
/// minimum length surface as `Api { status: 4xx, .. }` with better-auth's
/// message.
pub async fn sign_up(name: &str, email: &str, password: &str) -> Result<(), ApiError> {
    let url = format!("{}/auth/sign-up/email", api_base());
    let body = SignUpRequest {
        name,
        email,
        password,
    };
    discard_body(authed(Request::post(&url)).json(&body)?).await
}

/// `POST /auth/sign-out`.
///
/// # Errors
///
/// [`ApiError`] if the request fails. It previously ignored the status
/// entirely, so a sign-out that the server refused looked identical to one that
/// worked — and the user stayed signed in while the UI said otherwise.
pub async fn sign_out() -> Result<(), ApiError> {
    let url = format!("{}/auth/sign-out", api_base());
    discard_body(authed(Request::post(&url)).build()?).await
}

// ═════════════════════════════════════════════════════════════════════════════
// Posts
// ═════════════════════════════════════════════════════════════════════════════

/// `GET /posts` — one page of live posts, newest first.
///
/// The server bounds every page: an absent `limit` is
/// [`ListPostsQuery::DEFAULT_LIMIT`], and none is larger than
/// [`ListPostsQuery::MAX_LIMIT`]. A page shorter than the limit asked for is
/// the last one.
///
/// # Errors
///
/// [`ApiError`] if the request fails or the body does not decode.
pub async fn list_posts(query: &ListPostsQuery) -> Result<Vec<PostView>, ApiError> {
    let url = format!("{}/posts", api_base());
    let pairs = query_pairs(query);
    let request = Request::get(&url).query(pairs.iter().map(|(k, v)| (k.as_str(), v)));
    send(authed(request).build()?).await
}

/// `GET /posts/{id}` — folded on read.
///
/// # Errors
///
/// [`ApiError`]; a missing post surfaces as `Api { status: 404, .. }`.
pub async fn get_post(id: Uuid) -> Result<PostView, ApiError> {
    let url = format!("{}/posts/{id}", api_base());
    send(authed(Request::get(&url)).build()?).await
}

/// `POST /posts`.
///
/// # Errors
///
/// [`ApiError`]; validation failures surface as `Api { status: 422, .. }`.
pub async fn create_post(req: &CreatePostRequest) -> Result<PostView, ApiError> {
    let url = format!("{}/posts", api_base());
    send(authed(Request::post(&url)).json(req)?).await
}

// ═════════════════════════════════════════════════════════════════════════════
// A2UI surfaces (docs/architecture/004-a2ui-surface.md)
// ═════════════════════════════════════════════════════════════════════════════

/// Send a request and parse a JSONL body of A2UI messages.
async fn send_jsonl(request: gloo_net::http::Request) -> Result<Vec<ServerMessage>, ApiError> {
    let response = request.send().await?;
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|e| ApiError::Decode(e.to_string()))?;
    if !(200..300).contains(&status) {
        return Err(api_error(status, text));
    }
    parse_jsonl(&text).map_err(|e| ApiError::Decode(e.to_string()))
}

/// `GET /a2ui/surfaces/{name}` — the messages that open a surface.
///
/// # Errors
///
/// [`ApiError`]; an unserved surface is `Api { status: 404, .. }`.
pub async fn open_surface(name: &str) -> Result<Vec<ServerMessage>, ApiError> {
    let url = format!("{}/a2ui/surfaces/{name}", api_base());
    send_jsonl(authed(Request::get(&url)).build()?).await
}

/// `POST /a2ui/actions`, stamped with the browser's clock.
///
/// # Errors
///
/// [`ApiError`]; an action the surface does not offer is `Api { status: 422, .. }`.
pub async fn send_action(action: ActionRequest) -> Result<Vec<ServerMessage>, ApiError> {
    let url = format!("{}/a2ui/actions", api_base());
    let timestamp: String = js_sys::Date::new_0().to_iso_string().into();
    let body = ClientMessage::action(action.stamp(timestamp));
    send_jsonl(authed(Request::post(&url)).json(&body)?).await
}

/// `POST /a2ui/errors` — tell the agent its message was refused.
///
/// # Errors
///
/// [`ApiError`] if the report itself fails.
pub async fn report_surface_error(error: ErrorMessage) -> Result<(), ApiError> {
    let url = format!("{}/a2ui/errors", api_base());
    discard_body(authed(Request::post(&url)).json(&ClientMessage::error(error))?).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_base_url_has_no_trailing_slash() {
        // Every call site does `format!("{}/posts", api_base())`; a trailing
        // slash would produce `//posts`.
        assert!(!api_base().ends_with('/'));
    }

    #[test]
    fn a_page_query_sends_only_the_fields_it_sets() {
        let query = ListPostsQuery {
            limit: Some(20),
            offset: None,
        };
        assert_eq!(
            query_pairs(&query),
            vec![("limit".to_string(), "20".to_string())]
        );
    }

    #[test]
    fn a_non_contract_error_body_is_surfaced_raw() {
        match api_error(502, "<html>bad gateway</html>".into()) {
            ApiError::Api {
                status,
                code,
                message,
            } => {
                assert_eq!(status, 502);
                assert_eq!(code, "unexpected_response");
                assert_eq!(message, "<html>bad gateway</html>");
            }
            other => panic!("expected Api, got {other:?}"),
        }
        match api_error(404, r#"{"code":"not_found","message":"no post"}"#.into()) {
            ApiError::Api { code, .. } => assert_eq!(code, "not_found"),
            other => panic!("expected Api, got {other:?}"),
        }
    }

    #[test]
    fn unauthenticated_is_recognised_only_for_401() {
        let unauth = ApiError::Api {
            status: 401,
            code: "unauthorized".into(),
            message: String::new(),
        };
        let forbidden = ApiError::Api {
            status: 403,
            code: "forbidden".into(),
            message: String::new(),
        };
        assert!(unauth.is_unauthenticated());
        assert!(
            !forbidden.is_unauthenticated(),
            "403 means signed in but not allowed — redirecting to /login would loop"
        );
        assert!(!ApiError::Network("offline".into()).is_unauthenticated());
    }
}
