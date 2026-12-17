//! The route table, and the route list the SSG build renders.

// Rust 1.100 reports a call inside the dioxus `Routable` derive expansion as
// unreachable; the derive output is not ours to change.
#![expect(unreachable_code)]

use dioxus::prelude::*;

use crate::collection::Collection;
use crate::library::{ComponentDetail, ComponentsIndex};
use crate::pages::{About, Home, Kit, Motion};

const TAILWIND: Asset = asset!("/assets/tailwind.css");

#[derive(Clone, Debug, PartialEq, Routable)]
pub(crate) enum Route {
    #[route("/")]
    Home {},
    #[route("/about")]
    About {},
    #[route("/motion")]
    Motion {},
    #[route("/kit")]
    Kit {},
    #[route("/a2ui")]
    Collection {},
    #[route("/components")]
    ComponentsIndex {},
    #[route("/components/:slug")]
    ComponentDetail { slug: String },
}

#[server(endpoint = "static_routes", output = server_fn::codec::Json)]
async fn static_routes() -> Result<Vec<String>, ServerFnError> {
    let mut routes: Vec<String> = Route::static_routes()
        .iter()
        .map(ToString::to_string)
        .collect();
    routes.extend(
        rv2_gallery::registry::ENTRIES
            .iter()
            .map(|entry| format!("/components/{}", entry.slug)),
    );
    Ok(routes)
}

#[component]
pub(crate) fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: TAILWIND }
        Router::<Route> {}
    }
}
