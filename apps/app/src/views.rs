//! Views.
//!
//! State management follows §6.4: `use_signal` for local state,
//! `use_context_provider` at the shell for the session, `use_resource` for
//! server data. Deliberately **no** Redux-shaped global store and no
//! react-query equivalent.

use dioxus::prelude::*;
use rv2_api_types::{CreatePostRequest, ListPostsQuery, PostView, SessionView};
use rv2_ui::{
    Button, Card, Container, EmptyState, ErrorBanner, LinkButton, NavLink, PageHeader,
    ProductHeader, Skeleton, TEXT_LINK, TextArea, TextField, Variant, Width,
};
use uuid::Uuid;

use crate::post_card::PostCard;

use crate::routes::Route;
use crate::{PUBLIC_PRODUCT_NAME, PUBLIC_SITE_URL};

/// The session, provided by [`Shell`] to everything under it.
#[derive(Clone, Copy)]
pub struct Session(pub Signal<Option<SessionView>>);

/// The authenticated layout, and the auth gate.
#[component]
pub fn Shell() -> Element {
    let mut session = use_signal(|| None::<SessionView>);
    use_context_provider(|| Session(session));
    let route = use_route::<Route>();
    let current = match route {
        Route::Dashboard {} => "dashboard",
        Route::Posts {} | Route::PostDetail { .. } => "posts",
        Route::Runway {} => "runway",
        Route::Login {} => "login",
    };

    let navigator = use_navigator();
    let mut bootstrap = use_resource(move || async move { rv2_client::get_session().await });
    let mut sign_out_error = use_signal(|| None::<String>);

    // The redirect that replaces `proxy.ts`. Only fires once the resource has
    // actually resolved — redirecting while it is still `None`-because-pending
    // would bounce every user to /login on every load.
    use_effect(move || {
        if let Some(Ok(result)) = &*bootstrap.read() {
            session.set(result.clone());
            if result.is_none() {
                navigator.replace(Route::Login {});
            }
        }
    });

    let sign_out = move |_| async move {
        sign_out_error.set(None);
        match rv2_client::sign_out().await {
            Ok(()) => {
                session.set(None);
                navigator.replace(Route::Login {});
            }
            Err(error) => sign_out_error.set(Some(error.to_string())),
        }
    };

    let tail = session.read().as_ref().map(|current| {
        rsx! {
            span { "{current.email}" }
            Button { variant: Variant::Outline, onclick: sign_out, "Sign out" }
        }
    });

    rsx! {
        div { class: "min-h-screen bg-ground text-ink",
            ProductHeader {
                brand: PUBLIC_PRODUCT_NAME,
                brand_href: PUBLIC_SITE_URL,
                brand_subtitle: "Application",
                items: vec![
                    NavLink::route("dashboard", "Dashboard", "/"),
                    NavLink::route("posts", "Posts", "/posts"),
                    NavLink::route("runway", "Runway", "/runway"),
                ],
                current,
                tail,
            }
            main { class: "py-8",
                Container {
                    if let Some(message) = sign_out_error() {
                        ErrorBanner { message: "Sign-out failed, so you are still signed in: {message}" }
                    }
                    match &*bootstrap.read() {
                        Some(Err(error)) => rsx! {
                            ErrorBanner {
                                message: "Could not reach the API: {error}",
                                onretry: move |_| bootstrap.restart(),
                            }
                        },
                        _ => rsx! { Outlet::<Route> {} },
                    }
                }
            }
        }
    }
}

/// Rendered where a request came back 401: the session ended mid-visit.
///
/// The shell only checks the session on mount, so without this an expired
/// cookie leaves the user on the dashboard with a raw 401 and a Retry that
/// can only fail again.
#[component]
pub(crate) fn SessionExpired() -> Element {
    let navigator = use_navigator();
    let Session(mut session) = use_context::<Session>();
    use_effect(move || {
        session.set(None);
        navigator.replace(Route::Login {});
    });
    rsx! {}
}

#[component]
pub fn Dashboard() -> Element {
    rsx! {
        PageHeader {
            title: "Dashboard",
            subtitle: "Everything here is folded from AllSource events. Nothing is fixture data.",
        }
        Card {
            p { class: "text-sm text-ink-muted",
                "The vertical slice lives under Posts: a create appends "
                code { "content.post.created" }
                " to AllSource, and the list folds every "
                code { "content.post.*" }
                " event on read."
            }
        }
    }
}

/// How many posts one page of the list shows.
const POSTS_PAGE: usize = ListPostsQuery::DEFAULT_LIMIT;

/// The read half of the vertical slice: `GET /posts`, rendered a page at a time.
///
/// The API bounds every page, so a list read without paging would stop at the
/// first page and look complete.
#[component]
pub fn Posts() -> Element {
    let mut offset = use_signal(|| 0_usize);
    let mut posts = use_resource(move || async move {
        let query = ListPostsQuery {
            limit: Some(POSTS_PAGE),
            offset: Some(offset()),
        };
        rv2_client::list_posts(&query).await
    });

    let mut title = use_signal(String::new);
    let mut content = use_signal(String::new);
    let mut submit_error = use_signal(|| None::<String>);
    let mut submitting = use_signal(|| false);
    let mut expired = use_signal(|| false);

    let create = move |_| async move {
        submitting.set(true);
        submit_error.set(None);
        let request = CreatePostRequest {
            title: title(),
            content: content(),
        };
        match rv2_client::create_post(&request).await {
            Ok(_) => {
                title.set(String::new());
                content.set(String::new());
                // A new post is the newest, so it lands on the first page.
                offset.set(0);
                // Re-read through the API rather than pushing the response into
                // a local cache: the list is served by the projection worker,
                // and re-reading is what proves the fold actually happened.
                posts.restart();
            }
            Err(error) if error.is_unauthenticated() => expired.set(true),
            Err(error) => submit_error.set(Some(error.to_string())),
        }
        submitting.set(false);
    };

    rsx! {
        if expired() {
            SessionExpired {}
        }
        PageHeader { title: "Posts", subtitle: "Folded from AllSource events on every read." }

        Card {
            form {
                class: "space-y-3",
                onsubmit: move |event| {
                    event.prevent_default();
                    create(())
                },
                TextField {
                    label: "Title",
                    value: title(),
                    placeholder: "On the Analytical Engine",
                    oninput: move |event: FormEvent| title.set(event.value()),
                }
                TextArea {
                    label: "Content",
                    value: content(),
                    rows: 4,
                    oninput: move |event: FormEvent| content.set(event.value()),
                }
                if let Some(message) = submit_error() {
                    ErrorBanner { message }
                }
                Button { r#type: "submit", disabled: submitting(), "Publish" }
            }
        }

        div { class: "mt-6 space-y-3",
            match &*posts.read() {
                None => rsx! { Skeleton { lines: 4 } },
                Some(Err(error)) if error.is_unauthenticated() => rsx! { SessionExpired {} },
                Some(Err(error)) => rsx! {
                    ErrorBanner {
                        message: error.to_string(),
                        onretry: move |_| posts.restart(),
                    }
                },
                Some(Ok(list)) if list.is_empty() && offset() == 0 => rsx! {
                    EmptyState {
                        title: "No posts yet",
                        description: "Publish one above to move an event through AllSource.",
                    }
                },
                Some(Ok(list)) => rsx! {
                    if list.is_empty() {
                        p { class: "text-sm text-ink-muted", "No more posts." }
                    }
                    for post in list.clone() {
                        PostCard {
                            key: "{post.id}",
                            post: post.clone(),
                            actions: rsx! {
                                Link {
                                    to: Route::PostDetail { id: post.id },
                                    class: "{TEXT_LINK} text-xs",
                                    "Open"
                                }
                            },
                        }
                    }
                    if offset() > 0 || list.len() == POSTS_PAGE {
                        div { class: "flex justify-between gap-3",
                            Button {
                                variant: Variant::Outline,
                                disabled: offset() == 0,
                                onclick: move |_| offset.set(offset().saturating_sub(POSTS_PAGE)),
                                "Newer"
                            }
                            Button {
                                variant: Variant::Outline,
                                disabled: list.len() < POSTS_PAGE,
                                onclick: move |_| offset.set(offset() + POSTS_PAGE),
                                "Older"
                            }
                        }
                    }
                },
            }
        }
    }
}

/// Fold-on-read for a single entity: `GET /posts/{id}`.
#[component]
pub fn PostDetail(id: Uuid) -> Element {
    let post = use_resource(move || async move { rv2_client::get_post(id).await });

    rsx! {
        match &*post.read() {
            None => rsx! { Skeleton { lines: 5 } },
            Some(Err(error)) if error.is_unauthenticated() => rsx! { SessionExpired {} },
            Some(Err(error)) => rsx! { ErrorBanner { message: error.to_string() } },
            Some(Ok(view)) => rsx! { PostBody { post: view.clone() } },
        }
    }
}

#[component]
fn PostBody(post: PostView) -> Element {
    rsx! {
        PageHeader { title: post.title.clone() }
        Card { p { class: "whitespace-pre-wrap text-sm text-ink-muted", "{post.content}" } }
    }
}

/// Credential sign-in.
///
/// `rv2_client::sign_in` posts JSON at better-auth's own route on `apps/api`,
/// which sets the HttpOnly session cookie (D17); the client never sees a token.
///
/// ## This was a form that could not submit
///
/// It used to be a **native HTML form POST** — `method="post"`,
/// `action="…/auth/sign-in/email"` — with `value: String::new()` hardcoded and
/// no-op `oninput` handlers. Clicking Sign in navigated the browser off the SPA
/// to the API origin and got a `400`: a native submit is form-encoded, and
/// better-auth answers JSON-or-400. Even had the encoding matched, the fields
/// held no state and `TextField` rendered no `name`, so the body was empty.
///
/// The API was never at fault, and the vertical slice passed throughout —
/// because it drives the API with reqwest and JSON and never touches this
/// screen. The whole dashboard was unreachable in a browser: `/posts` correctly
/// redirects here, and there was no way back out. Found by signing in with a
/// real browser, which is the only thing that would have found it.
#[component]
pub fn Login() -> Element {
    let navigator = use_navigator();

    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut submitting = use_signal(|| false);

    let submit = move |_| async move {
        submitting.set(true);
        error.set(None);
        match rv2_client::sign_in(&email(), &password()).await {
            // Straight to the dashboard rather than `Shell`'s bootstrap being
            // re-run in place: `Shell` re-reads `GET /me` on mount, so the
            // navigation *is* the session refresh. `replace`, not `push`, so
            // Back does not return to a login screen the user has passed.
            Ok(()) => {
                password.set(String::new());
                navigator.replace(Route::Dashboard {});
            }
            // Deliberately not "invalid email or password": better-auth already
            // answers with a message that does not distinguish the two, and
            // re-wording it here would only risk saying something it did not.
            Err(error_response) => error.set(Some(error_response.to_string())),
        }
        submitting.set(false);
    };

    rsx! {
        Container { width: Width::Narrow, class: "py-16",
            PageHeader { title: "Sign in" }
            Card {
                form {
                    class: "space-y-3",
                    // `prevent_default` is what stops the browser doing its own
                    // navigation to `action`. Without it the handler runs and
                    // the page leaves anyway.
                    onsubmit: move |event| {
                        event.prevent_default();
                        submit(())
                    },
                    TextField {
                        label: "Email",
                        r#type: "email",
                        name: "email",
                        autocomplete: "email",
                        required: true,
                        value: email(),
                        oninput: move |event: FormEvent| email.set(event.value()),
                    }
                    TextField {
                        label: "Password",
                        r#type: "password",
                        name: "password",
                        autocomplete: "current-password",
                        required: true,
                        value: password(),
                        oninput: move |event: FormEvent| password.set(event.value()),
                    }
                    if let Some(message) = error() {
                        ErrorBanner { message }
                    }
                    Button {
                        r#type: "submit",
                        variant: Variant::Primary,
                        disabled: submitting(),
                        "Sign in"
                    }
                }
            }
            if let Some(message) = sign_in_notice() {
                div { class: "mt-4", ErrorBanner { message } }
            }
            div { class: "mt-4",
                LinkButton {
                    href: format!("{}/auth/oauth/google/start?return_to=/", rv2_client::api_base()),
                    variant: Variant::Outline,
                    class: "w-full",
                    "Continue with Google"
                }
            }
        }
    }
}

static SIGN_IN_SEARCH: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Called from `main` before `launch`. Read at render time instead, the query is gone.
pub fn capture_sign_in_search() {
    let search = web_sys::window()
        .and_then(|window| window.location().search().ok())
        .unwrap_or_default();
    let _ = SIGN_IN_SEARCH.set(search);
}

/// The notice the API puts in the sign-in URL when it refuses a Google sign-in.
fn sign_in_notice() -> Option<String> {
    SIGN_IN_SEARCH
        .get()?
        .contains("error=unverified_link")
        .then(|| {
            "This email has an account that hasn't been verified. Verify it to link Google."
                .to_string()
        })
}
