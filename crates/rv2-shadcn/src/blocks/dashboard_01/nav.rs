//! What dashboard-01's sidebar and header show: the product, the user and the
//! links. [`DashboardNav::demo`] is shadcn's original content.

use super::super::sidebar_07::nav_data::{User, demo_user};

/// The icon beside a sidebar link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavIcon {
    Dashboard,
    List,
    Chart,
    Folder,
    Users,
    Database,
    Report,
    Document,
    Settings,
    Help,
    Search,
}

/// One sidebar link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavItem {
    pub label: String,
    pub href: String,
    pub icon: NavIcon,
    /// Marks the link for the page being shown.
    pub active: bool,
}

impl NavItem {
    pub fn new(label: impl Into<String>, href: impl Into<String>, icon: NavIcon) -> Self {
        Self {
            label: label.into(),
            href: href.into(),
            icon,
            active: false,
        }
    }

    #[must_use]
    pub fn active(mut self) -> Self {
        self.active = true;
        self
    }
}

/// Everything dashboard-01 shows besides the cards, chart and table.
#[derive(Clone, Debug, PartialEq)]
pub struct DashboardNav {
    /// The name at the top of the sidebar, and where it links.
    pub product: String,
    pub product_href: String,
    /// The header's page title.
    pub title: String,
    pub user: User,
    pub main: Vec<NavItem>,
    /// Drawn under a "Documents" label; the group is left out when empty.
    pub documents: Vec<NavItem>,
    /// Drawn at the foot of the sidebar; left out when empty.
    pub secondary: Vec<NavItem>,
    /// A link at the header's right edge: its label and href.
    pub header_link: Option<(String, String)>,
    /// shadcn's demo controls, which act on nothing: Quick Create, Inbox,
    /// the documents' item menus and More, and the account menu's Upgrade,
    /// Account, Billing and Notifications items.
    pub demo_controls: bool,
}

impl DashboardNav {
    /// shadcn's original: Acme Inc., the demo user, and links to `#`.
    pub fn demo() -> Self {
        let item = |label: &str, icon| NavItem::new(label, "#", icon);
        Self {
            product: "Acme Inc.".into(),
            product_href: "#".into(),
            title: "Documents".into(),
            user: demo_user(),
            main: vec![
                item("Dashboard", NavIcon::Dashboard),
                item("Lifecycle", NavIcon::List),
                item("Analytics", NavIcon::Chart),
                item("Projects", NavIcon::Folder),
                item("Team", NavIcon::Users),
            ],
            documents: vec![
                item("Data Library", NavIcon::Database),
                item("Reports", NavIcon::Report),
                item("Word Assistant", NavIcon::Document),
            ],
            secondary: vec![
                item("Settings", NavIcon::Settings),
                item("Get Help", NavIcon::Help),
                item("Search", NavIcon::Search),
            ],
            header_link: Some(("GitHub".into(), "https://github.com/shadcn-ui/ui".into())),
            demo_controls: true,
        }
    }
}
