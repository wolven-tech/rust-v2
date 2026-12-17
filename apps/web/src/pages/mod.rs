//! One module per route body. The chrome they share is `crate::shell`.

mod about;
mod home;
mod kit;
mod motion;

pub(crate) use about::About;
pub(crate) use home::Home;
pub(crate) use kit::Kit;
pub(crate) use motion::Motion;
