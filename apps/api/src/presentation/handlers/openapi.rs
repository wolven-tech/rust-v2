//! `GET /openapi.json`.
//!
//! D6's third argument for keeping `apps/api` a standalone service is "one
//! contract, many clients" — a future Tauri or mobile client consumes a
//! documented REST surface, where Dioxus server functions would serialize over
//! a Dioxus-internal protocol. That argument only holds if the contract is
//! actually published, so it is published here.
//!
//! The spec is hand-written rather than derived. `allframe`'s `openapi` feature
//! generates from *its* handler macros, which this service does not use (see
//! the D5 deviation note in `lib.rs`). A generated-from-code spec is better and
//! is the natural follow-up; a hand-written one that is served and testable
//! beats a generated one that does not exist.

use axum::Json;
use rv2_api_types::ListPostsQuery;
use serde_json::{Value, json};

pub async fn spec() -> Json<Value> {
    Json(document())
}

/// A response whose body is the named schema.
fn body(description: &str, schema: &str) -> Value {
    json!({
        "description": description,
        "content": { "application/json": { "schema": { "$ref": format!("#/components/schemas/{schema}") } } }
    })
}

/// A non-2xx response. Every one from this service is an `ErrorResponse`.
fn error(description: &str) -> Value {
    body(description, "ErrorResponse")
}

/// A response whose body is A2UI server messages, one JSON object per line.
fn jsonl(description: &str) -> Value {
    json!({
        "description": description,
        "content": { "application/jsonl": { "schema": { "type": "string", "description": "A2UI v0.9 server messages, one per line." } } }
    })
}

/// A request body of the named schema.
fn request(schema: &str) -> Value {
    json!({
        "required": true,
        "content": { "application/json": { "schema": { "$ref": format!("#/components/schemas/{schema}") } } }
    })
}

/// A2UI client messages are defined by the catalog, not by this document.
fn a2ui_request() -> Value {
    json!({
        "required": true,
        "content": { "application/json": { "schema": { "type": "object", "description": "An A2UI v0.9 client message; see GET /a2ui/catalog." } } }
    })
}

fn schemas() -> Value {
    let uuid = json!({ "type": "string", "format": "uuid" });
    let time = json!({ "type": "string", "format": "date-time" });
    let nullable = json!({ "type": ["string", "null"] });
    json!({
        "PostView": {
            "type": "object",
            "required": ["id", "author_id", "title", "content", "created_at", "updated_at"],
            "properties": {
                "id": uuid, "author_id": uuid,
                "title": { "type": "string" }, "content": { "type": "string" },
                "created_at": time, "updated_at": time
            }
        },
        "PostList": { "type": "array", "items": { "$ref": "#/components/schemas/PostView" } },
        "UserView": {
            "type": "object",
            "required": ["id", "email", "full_name", "avatar_url", "created_at", "updated_at"],
            "properties": {
                "id": uuid, "email": { "type": "string" },
                "full_name": nullable, "avatar_url": nullable,
                "created_at": time, "updated_at": time
            }
        },
        "SessionView": {
            "type": "object",
            "required": ["user_id", "email", "roles"],
            "properties": {
                "user_id": uuid, "email": { "type": "string" },
                "roles": { "type": "array", "items": { "type": "string" } }
            }
        },
        "HealthResponse": {
            "type": "object",
            "required": ["status", "version"],
            "properties": { "status": { "type": "string" }, "version": { "type": "string" } }
        },
        "ReadinessResponse": {
            "type": "object",
            "required": ["ready", "allsource_reachable", "projection_caught_up"],
            "properties": {
                "ready": { "type": "boolean" },
                "allsource_reachable": { "type": "boolean" },
                "projection_caught_up": { "type": ["boolean", "null"], "description": "null when the posts worker is not running." }
            }
        },
        "CreatePostRequest": {
            "type": "object",
            "required": ["title", "content"],
            "properties": { "title": { "type": "string" }, "content": { "type": "string" } }
        },
        "UpdatePostRequest": {
            "type": "object",
            "description": "Sparse: an absent field is unchanged.",
            "properties": { "title": { "type": "string" }, "content": { "type": "string" } }
        },
        "UpdateProfileRequest": {
            "type": "object",
            "description": "Doubly sparse: an absent key is unchanged, an explicit null clears the field.",
            "properties": { "full_name": nullable, "avatar_url": nullable }
        },
        "ErrorResponse": {
            "type": "object",
            "required": ["code", "message"],
            "properties": { "code": { "type": "string" }, "message": { "type": "string" } }
        }
    })
}

fn document() -> Value {
    let unauthorized = error("unauthorized");
    json!({
        "openapi": "3.1.0",
        "info": {
            "title": "rust-v2 API",
            "version": env!("CARGO_PKG_VERSION"),
            "description": "Event-sourced API over AllSource. Sessions are HttpOnly cookies \
                            issued by better-auth under /auth; a Bearer token is also accepted. \
                            better-auth's own /auth/* routes are its contract and are not listed here."
        },
        "components": {
            "securitySchemes": {
                "sessionCookie": { "type": "apiKey", "in": "cookie", "name": "better-auth.session_token" },
                "bearer": { "type": "http", "scheme": "bearer" }
            },
            "schemas": schemas()
        },
        "security": [{ "sessionCookie": [] }, { "bearer": [] }],
        "paths": {
            "/health": { "get": { "summary": "Liveness probe — no dependency checks; 200 whenever the process can serve", "security": [], "responses": { "200": body("ok", "HealthResponse") } } },
            "/ready": { "get": { "summary": "Readiness probe — Core reachable and the projection caught up", "security": [], "responses": { "200": body("ready", "ReadinessResponse"), "503": body("not ready; route around this instance", "ReadinessResponse") } } },
            "/openapi.json": { "get": { "summary": "This document", "security": [], "responses": { "200": { "description": "OpenAPI 3.1 document", "content": { "application/json": { "schema": { "type": "object" } } } } } } },
            "/me": { "get": { "summary": "The authenticated principal", "responses": { "200": body("session", "SessionView"), "401": unauthorized } } },
            "/posts": {
                "get": {
                    "summary": "List posts, newest first, one page at a time",
                    "parameters": [
                        { "name": "limit", "in": "query", "required": false, "description": "Clamped to the range, not rejected.", "schema": { "type": "integer", "default": ListPostsQuery::DEFAULT_LIMIT, "minimum": 1, "maximum": ListPostsQuery::MAX_LIMIT } },
                        { "name": "offset", "in": "query", "required": false, "schema": { "type": "integer", "default": 0, "minimum": 0 } }
                    ],
                    "responses": { "200": body("one page of posts; shorter than limit on the last page", "PostList"), "401": unauthorized }
                },
                "post": { "summary": "Create a post (appends content.post.created)", "requestBody": request("CreatePostRequest"), "responses": { "201": body("created", "PostView"), "401": unauthorized, "422": error("validation failed") } }
            },
            "/posts/{id}": {
                "get": { "summary": "One post, folded on read", "responses": { "200": body("post", "PostView"), "401": unauthorized, "404": error("not found") } },
                "patch": { "summary": "Edit a post (appends content.post.edited)", "requestBody": request("UpdatePostRequest"), "responses": { "200": body("post", "PostView"), "401": unauthorized, "403": error("not the author"), "404": error("not found"), "422": error("validation failed") } },
                "delete": { "summary": "Delete a post (appends content.post.deleted)", "responses": { "204": { "description": "deleted" }, "401": unauthorized, "403": error("not the author"), "404": error("not found") } }
            },
            "/users/{id}": {
                "get": { "summary": "A user profile, folded on read", "responses": { "200": body("user", "UserView"), "401": unauthorized, "403": error("not the owner"), "404": error("not found") } },
                "patch": { "summary": "Update a profile (appends identity.user.profile_updated)", "requestBody": request("UpdateProfileRequest"), "responses": { "200": body("user", "UserView"), "401": unauthorized, "403": error("not the owner"), "404": error("not found"), "422": error("validation failed") } }
            },
            "/a2ui/catalog": { "get": { "summary": "The A2UI catalog's JSON Schema", "responses": { "200": { "description": "JSON Schema of the catalog", "content": { "application/json": { "schema": { "type": "object" } } } }, "401": unauthorized } } },
            "/a2ui/surfaces/{name}": { "get": { "summary": "The messages that open a surface", "responses": { "200": jsonl("surface messages"), "401": unauthorized, "404": error("no agent serves this surface") } } },
            "/a2ui/actions": { "post": { "summary": "One A2UI action in, the messages that answer it out", "requestBody": a2ui_request(), "responses": { "200": jsonl("answering messages"), "401": unauthorized, "404": error("no agent serves this surface"), "422": error("wrong version, an error body, or an action the surface does not offer") } } },
            "/a2ui/errors": { "post": { "summary": "Report a message the client could not apply", "requestBody": a2ui_request(), "responses": { "204": { "description": "logged" }, "401": unauthorized, "422": error("an action body sent here") } } },
            "/auth/oauth/{provider}/start": {
                "get": {
                    "summary": "Start an OAuth sign-in; redirects to the provider",
                    "security": [],
                    "parameters": [
                        { "name": "app", "in": "query", "required": false, "description": "Origin to return to; must be an allowed return origin.", "schema": { "type": "string" } },
                        { "name": "return_to", "in": "query", "required": false, "description": "Path on that origin to return to.", "schema": { "type": "string" } }
                    ],
                    "responses": { "302": { "description": "to the provider's consent page" }, "404": { "description": "provider not configured" }, "500": { "description": "the flow could not start" } }
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::document;

    /// The path of every `.route("…", …)` in the router source.
    fn mounted_routes() -> Vec<String> {
        let source = include_str!("../../lib.rs");
        source
            .split(".route(")
            .skip(1)
            .filter_map(|rest| {
                let rest = rest.trim_start().strip_prefix('"')?;
                Some(rest[..rest.find('"')?].to_string())
            })
            .collect()
    }

    /// Read from `build_router`'s source rather than a list kept beside it, so
    /// a route mounted without a spec entry fails here. better-auth's nested
    /// `/auth/*` router is not ours and is not listed.
    #[test]
    fn the_spec_documents_every_mounted_route() {
        let routes = mounted_routes();
        assert!(
            routes.len() >= 10 && routes.iter().any(|r| r == "/posts/{id}"),
            "the route scan found too little: {routes:?}"
        );
        let spec = document();
        let paths = spec["paths"].as_object().unwrap();
        for route in &routes {
            assert!(paths.contains_key(route), "{route} is not documented");
        }
        for path in paths.keys() {
            assert!(
                routes.contains(path),
                "{path} is documented but not mounted"
            );
        }
    }

    /// A `$ref` to a schema that is not defined documents nothing.
    #[test]
    fn every_schema_reference_resolves() {
        fn refs(value: &serde_json::Value, out: &mut Vec<String>) {
            match value {
                serde_json::Value::Object(map) => {
                    for (key, inner) in map {
                        match (key.as_str(), inner) {
                            ("$ref", serde_json::Value::String(target)) => out.push(target.clone()),
                            _ => refs(inner, out),
                        }
                    }
                }
                serde_json::Value::Array(items) => items.iter().for_each(|i| refs(i, out)),
                _ => {}
            }
        }
        let spec = document();
        let mut found = Vec::new();
        refs(&spec, &mut found);
        assert!(!found.is_empty(), "no references at all");
        for target in found {
            let name = target
                .strip_prefix("#/components/schemas/")
                .unwrap_or_else(|| panic!("unexpected $ref {target}"));
            assert!(
                spec["components"]["schemas"].get(name).is_some(),
                "{target} does not resolve"
            );
        }
    }

    /// Every schema is used by some path, so none drifts unnoticed.
    #[test]
    fn every_schema_is_referenced() {
        let spec = document();
        let text = spec.to_string();
        for name in spec["components"]["schemas"].as_object().unwrap().keys() {
            assert!(
                text.contains(&format!("#/components/schemas/{name}\"")),
                "{name} is defined but never referenced"
            );
        }
    }

    /// The documented bounds are the ones the handler applies.
    #[test]
    fn the_list_bounds_come_from_the_query_type() {
        let spec = document();
        let limit = &spec["paths"]["/posts"]["get"]["parameters"][0]["schema"];
        assert_eq!(
            limit["default"],
            rv2_api_types::ListPostsQuery::DEFAULT_LIMIT
        );
        assert_eq!(limit["maximum"], rv2_api_types::ListPostsQuery::MAX_LIMIT);
    }

    /// Pagination that is not in the contract is pagination no client knows to
    /// send, which makes the default page look like a truncated list.
    #[test]
    fn the_list_endpoint_documents_its_pagination() {
        let spec = document();
        let names: Vec<_> = spec["paths"]["/posts"]["get"]["parameters"]
            .as_array()
            .expect("no parameters on GET /posts")
            .iter()
            .map(|p| p["name"].as_str().unwrap_or_default().to_string())
            .collect();
        assert!(names.contains(&"limit".to_string()));
        assert!(names.contains(&"offset".to_string()));
    }

    #[test]
    fn both_probes_are_documented_as_unauthenticated() {
        let spec = document();
        for probe in ["/health", "/ready"] {
            assert_eq!(
                spec["paths"][probe]["get"]["security"],
                serde_json::json!([]),
                "{probe} must not require a session — it is mounted outside auth"
            );
        }
    }
}
