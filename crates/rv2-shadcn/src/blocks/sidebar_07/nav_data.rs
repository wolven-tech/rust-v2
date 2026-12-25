//! The sample data of shadcn's `sidebar-07` block, shared by the app-shell
//! sidebar blocks.

use dioxus::prelude::*;

use crate::icons::{
    AudioWaveformIcon, BookOpenIcon, BotIcon, CommandIcon, FrameIcon, GalleryVerticalEndIcon,
    MapIcon, PieChartIcon, Settings2Icon, SquareTerminalIcon,
};

/// Which icon an entry shows; a closed set, so data stays plain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavIcon {
    GalleryVerticalEnd,
    AudioWaveform,
    Command,
    SquareTerminal,
    Bot,
    BookOpen,
    Settings2,
    Frame,
    PieChart,
    Map,
}

/// Draws `icon` with `class`.
#[component]
pub fn NavIconView(icon: NavIcon, #[props(default)] class: Option<String>) -> Element {
    match icon {
        NavIcon::GalleryVerticalEnd => rsx! { GalleryVerticalEndIcon { class } },
        NavIcon::AudioWaveform => rsx! { AudioWaveformIcon { class } },
        NavIcon::Command => rsx! { CommandIcon { class } },
        NavIcon::SquareTerminal => rsx! { SquareTerminalIcon { class } },
        NavIcon::Bot => rsx! { BotIcon { class } },
        NavIcon::BookOpen => rsx! { BookOpenIcon { class } },
        NavIcon::Settings2 => rsx! { Settings2Icon { class } },
        NavIcon::Frame => rsx! { FrameIcon { class } },
        NavIcon::PieChart => rsx! { PieChartIcon { class } },
        NavIcon::Map => rsx! { MapIcon { class } },
    }
}

/// A team in the switcher.
#[derive(Clone, Debug, PartialEq)]
pub struct Team {
    pub name: String,
    pub logo: NavIcon,
    pub plan: String,
}

/// The signed-in user.
#[derive(Clone, Debug, PartialEq)]
pub struct User {
    pub name: String,
    pub email: String,
    pub avatar: Option<String>,
}

/// A link inside a section.
#[derive(Clone, Debug, PartialEq)]
pub struct NavLink {
    pub title: String,
    pub url: String,
}

/// A top-level section with its links.
#[derive(Clone, Debug, PartialEq)]
pub struct NavSection {
    pub title: String,
    pub url: String,
    pub icon: NavIcon,
    pub is_active: bool,
    pub items: Vec<NavLink>,
}

/// A project shortcut.
#[derive(Clone, Debug, PartialEq)]
pub struct Project {
    pub name: String,
    pub url: String,
    pub icon: NavIcon,
}

fn links(titles: &[&str]) -> Vec<NavLink> {
    titles
        .iter()
        .map(|title| NavLink {
            title: title.to_string(),
            url: "#".to_string(),
        })
        .collect()
}

pub fn demo_user() -> User {
    User {
        name: "shadcn".into(),
        email: "m@example.com".into(),
        avatar: None,
    }
}

pub fn demo_teams() -> Vec<Team> {
    vec![
        Team {
            name: "Acme Inc".into(),
            logo: NavIcon::GalleryVerticalEnd,
            plan: "Enterprise".into(),
        },
        Team {
            name: "Acme Corp.".into(),
            logo: NavIcon::AudioWaveform,
            plan: "Startup".into(),
        },
        Team {
            name: "Evil Corp.".into(),
            logo: NavIcon::Command,
            plan: "Free".into(),
        },
    ]
}

pub fn demo_sections() -> Vec<NavSection> {
    vec![
        NavSection {
            title: "Playground".into(),
            url: "#".into(),
            icon: NavIcon::SquareTerminal,
            is_active: true,
            items: links(&["History", "Starred", "Settings"]),
        },
        NavSection {
            title: "Models".into(),
            url: "#".into(),
            icon: NavIcon::Bot,
            is_active: false,
            items: links(&["Genesis", "Explorer", "Quantum"]),
        },
        NavSection {
            title: "Documentation".into(),
            url: "#".into(),
            icon: NavIcon::BookOpen,
            is_active: false,
            items: links(&["Introduction", "Get Started", "Tutorials", "Changelog"]),
        },
        NavSection {
            title: "Settings".into(),
            url: "#".into(),
            icon: NavIcon::Settings2,
            is_active: false,
            items: links(&["General", "Team", "Billing", "Limits"]),
        },
    ]
}

pub fn demo_projects() -> Vec<Project> {
    vec![
        Project {
            name: "Design Engineering".into(),
            url: "#".into(),
            icon: NavIcon::Frame,
        },
        Project {
            name: "Sales & Marketing".into(),
            url: "#".into(),
            icon: NavIcon::PieChart,
        },
        Project {
            name: "Travel".into(),
            url: "#".into(),
            icon: NavIcon::Map,
        },
    ]
}
