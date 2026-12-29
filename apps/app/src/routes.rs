//! Routing (§6.3).
//!
//! [`Shell`] is the auth gate: a `use_resource` over `GET /me`
//! (`rv2_client::get_session`) that redirects to `/login` when it resolves to
//! `None`. Better Auth's own `/auth/get-session` is not mounted.

use dioxus::prelude::*;
use uuid::Uuid;

use crate::runway::Runway;
use crate::views::{Dashboard, Login, PostDetail, Posts, Shell, Signup};

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[layout(Shell)]
    #[route("/")]
    Dashboard {},
    #[route("/posts")]
    Posts {},
    #[route("/posts/:id")]
    PostDetail { id: Uuid },
    #[route("/runway")]
    Runway {},
    #[end_layout]
    #[route("/login")]
    Login {},
    #[route("/signup")]
    Signup {},
}
