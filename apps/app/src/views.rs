//! Views.
//!
//! State management follows §6.4: `use_signal` for local state,
//! `use_context_provider` at the shell for the session, `use_resource` for
//! server data. Deliberately **no** Redux-shaped global store and no
//! react-query equivalent.

use dioxus::prelude::*;
use rv2_api_types::{CreatePostRequest, ListPostsQuery, PostView, SessionView};
use rv2_kit::screens::workspace_frame_inset::{MenuIcon, MenuItem, WorkspaceFrame};
use rv2_shadcn::blocks::AuthLinks;
use rv2_shadcn::blocks::dashboard_01::{Dashboard01, DashboardNav, NavIcon, NavItem};
use rv2_shadcn::blocks::login_01::{Login01, Login01Form};
use rv2_shadcn::blocks::sidebar_07::nav_data::User;
use rv2_shadcn::blocks::signup_01::{Signup01, Signup01Form};
use rv2_shadcn::components::button::{
    Button as ShadcnButton, ButtonVariant as ShadcnButtonVariant,
};
use rv2_ui::{
    Button, Card, Container, EmptyState, ErrorBanner, NavLink, PageHeader, ProductHeader, Skeleton,
    TEXT_LINK, TextArea, TextField, Variant,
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
        Route::Signup {} => "signup",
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
        // The header's height is set once here: the header takes it, and
        // dashboard-01's viewport-fixed sidebar starts below it.
        div {
            class: "min-h-screen bg-ground text-ink",
            style: "--rv2-app-header-h: calc(4.5rem + 1px); --sh-sidebar-top: var(--rv2-app-header-h);",
            ProductHeader {
                class: "h-(--rv2-app-header-h)",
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
            // Each page brings its own frame and width: dashboard-01 its
            // sidebar, the others the kit's workspace frame.
            main {
                if let Some(message) = sign_out_error() {
                    Container { class: "pt-6",
                        ErrorBanner { message: "Sign-out failed, so you are still signed in: {message}" }
                    }
                }
                match &*bootstrap.read() {
                    Some(Err(error)) => rsx! {
                        Container { class: "py-8",
                            ErrorBanner {
                                message: "Could not reach the API: {error}",
                                onretry: move |_| bootstrap.restart(),
                            }
                        }
                    },
                    _ => rsx! { Outlet::<Route> {} },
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

/// The dashboard: shadcn's dashboard-01, with its own sidebar carrying this
/// app's name, the signed-in user and the routes that exist.
#[component]
pub fn Dashboard() -> Element {
    let navigator = use_navigator();
    let Session(mut session) = use_context::<Session>();
    let email = session
        .read()
        .as_ref()
        .map(|current| current.email.clone())
        .unwrap_or_default();
    let name = email.split('@').next().unwrap_or_default().to_string();
    let nav = DashboardNav {
        product: PUBLIC_PRODUCT_NAME.to_string(),
        product_href: Route::Dashboard {}.to_string(),
        title: "Dashboard".to_string(),
        user: User {
            name,
            email,
            avatar: None,
        },
        main: vec![
            NavItem::new(
                "Dashboard",
                Route::Dashboard {}.to_string(),
                NavIcon::Dashboard,
            )
            .active(),
            NavItem::new("Posts", Route::Posts {}.to_string(), NavIcon::List),
            NavItem::new("Runway", Route::Runway {}.to_string(), NavIcon::Chart),
        ],
        documents: Vec::new(),
        secondary: Vec::new(),
        header_link: None,
        demo_controls: false,
    };
    let log_out = move |()| {
        spawn(async move {
            if rv2_client::sign_out().await.is_ok() {
                session.set(None);
                navigator.replace(Route::Login {});
            }
        });
    };
    rsx! {
        Dashboard01 { nav, on_log_out: log_out }
    }
}

/// The workspace frame's rail: the app's routes, opened by label.
pub(crate) fn frame_menu() -> Vec<MenuItem> {
    ["Dashboard", "Posts", "Runway"]
        .into_iter()
        .map(|label| MenuItem {
            item_label: label.to_string(),
            item_icon: MenuIcon::Dot,
        })
        .collect()
}

/// The route a frame rail label names.
pub(crate) fn frame_route(label: &str) -> Option<Route> {
    match label {
        "Dashboard" => Some(Route::Dashboard {}),
        "Posts" => Some(Route::Posts {}),
        "Runway" => Some(Route::Runway {}),
        _ => None,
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
    let navigator = use_navigator();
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
        WorkspaceFrame {
            workspace_name: PUBLIC_PRODUCT_NAME,
            menu_items: frame_menu(),
            current_item: "Posts".to_string(),
            on_navigate: move |label: String| {
                if let Some(route) = frame_route(&label) {
                    navigator.push(route);
                }
            },
            default_sidebar_open: false,
            default_panel_open: false,
            side_cards: false,
            // The frame's default Share and more controls have nothing to do here.
            top_bar_actions: rsx! {},
            top_bar_title: rsx! { "Posts" },
            content: rsx! { Container { class: "py-6",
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
            } },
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
    let navigator = use_navigator();
    rsx! {
        WorkspaceFrame {
            workspace_name: PUBLIC_PRODUCT_NAME,
            menu_items: frame_menu(),
            current_item: "Posts".to_string(),
            on_navigate: move |label: String| {
                if let Some(route) = frame_route(&label) {
                    navigator.push(route);
                }
            },
            default_sidebar_open: false,
            default_panel_open: false,
            side_cards: false,
            // The frame's default Share and more controls have nothing to do here.
            top_bar_actions: rsx! {},
            top_bar_title: rsx! { "{post.title}" },
            content: rsx! {
                Container { class: "py-6",
                    PageHeader { title: post.title.clone() }
                    Card { p { class: "whitespace-pre-wrap text-sm text-ink-muted", "{post.content}" } }
                }
            },
        }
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

    let email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut submitting = use_signal(|| false);

    let submit = move |form: Login01Form| async move {
        submitting.set(true);
        error.set(None);
        match rv2_client::sign_in(&form.email, &form.password).await {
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
        if let Some(message) = sign_in_notice() {
            div { class: "mx-auto max-w-sm px-6 pt-6", ErrorBanner { message } }
        }
        // `LoginForm` calls `prevent_default` on submit, which is what stops
        // the browser doing its own navigation to the form's action.
        Login01 {
            email,
            password,
            on_submit: move |form: Login01Form| {
                spawn(submit(form));
            },
            error: error(),
            busy: submitting(),
            // No password reset flow exists, so no forgot-password link.
            links: AuthLinks {
                sign_up: Some(Route::Signup {}.to_string()),
                ..AuthLinks::default()
            },
            // A shadcn button, so the slot follows the block's theme.
            oauth: rsx! {
                ShadcnButton {
                    href: format!("{}/auth/oauth/google/start?return_to=/", rv2_client::api_base()),
                    variant: ShadcnButtonVariant::Outline,
                    "Continue with Google"
                }
            },
        }
    }
}

/// Credential sign-up. better-auth sets the session cookie on sign-up as it
/// does on sign-in, so a new account lands on the dashboard signed in.
#[component]
pub fn Signup() -> Element {
    let navigator = use_navigator();

    let name = use_signal(String::new);
    let email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut confirm_password = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut submitting = use_signal(|| false);

    let submit = move |form: Signup01Form| async move {
        if form.password != form.confirm_password {
            error.set(Some("The passwords do not match.".to_string()));
            return;
        }
        submitting.set(true);
        error.set(None);
        match rv2_client::sign_up(&form.name, &form.email, &form.password).await {
            Ok(()) => {
                password.set(String::new());
                confirm_password.set(String::new());
                navigator.replace(Route::Dashboard {});
            }
            Err(error_response) => error.set(Some(error_response.to_string())),
        }
        submitting.set(false);
    };

    rsx! {
        Signup01 {
            name,
            email,
            password,
            confirm_password,
            on_submit: move |form: Signup01Form| {
                spawn(submit(form));
            },
            error: error(),
            busy: submitting(),
            links: AuthLinks {
                sign_in: Some(Route::Login {}.to_string()),
                ..AuthLinks::default()
            },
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
