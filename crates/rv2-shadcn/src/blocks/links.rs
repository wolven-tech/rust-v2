//! Where a login or signup block's links go.

/// Each link a login or signup block can draw. A link left `None` is not
/// drawn: shadcn's originals point every one of them at `#`, which is a link
/// that goes nowhere. The brand link, when a block has one, defaults to `/`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuthLinks {
    /// The brand mark's link.
    pub home: Option<String>,
    pub forgot_password: Option<String>,
    /// From a login block to its signup page.
    pub sign_up: Option<String>,
    /// From a signup block to its login page.
    pub sign_in: Option<String>,
    /// The terms line is drawn only when both are given.
    pub terms: Option<String>,
    pub privacy: Option<String>,
}

impl AuthLinks {
    /// The brand mark's link, `/` unless set.
    pub fn home_href(&self) -> String {
        self.home.clone().unwrap_or_else(|| "/".to_string())
    }
}
