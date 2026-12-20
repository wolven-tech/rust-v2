//! The route table, and the route list the SSG build renders.

// Rust 1.100 reports a call inside the dioxus `Routable` derive expansion as
// unreachable; the derive output is not ours to change.
#![expect(unreachable_code)]

use dioxus::prelude::*;

use crate::collection::Collection;
use crate::library::{ComponentDetail, ComponentsIndex};
use crate::pages::{About, Home, Kit, Motion};
use crate::shell::NotFound;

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
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

/// The address of one component library item.
pub(crate) fn component_href(slug: &str) -> String {
    Route::ComponentDetail {
        slug: slug.to_owned(),
    }
    .to_string()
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
            .map(|entry| component_href(entry.slug)),
    );
    Ok(routes)
}

#[component]
pub(crate) fn App() -> Element {
    rsx! {
        document::Stylesheet { href: TAILWIND }
        Router::<Route> {}
    }
}
