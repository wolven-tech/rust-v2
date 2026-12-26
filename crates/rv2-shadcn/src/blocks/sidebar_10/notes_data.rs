//! The sample data of shadcn's `sidebar-10` block.

/// A page with an emoji, as notes apps show them.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub name: String,
    pub emoji: String,
    pub url: String,
}

/// A workspace and its pages.
#[derive(Clone, Debug, PartialEq)]
pub struct Workspace {
    pub name: String,
    pub emoji: String,
    pub pages: Vec<Page>,
}

fn page(emoji: &str, name: &str) -> Page {
    Page {
        name: name.into(),
        emoji: emoji.into(),
        url: "#".into(),
    }
}

pub fn demo_favorites() -> Vec<Page> {
    vec![
        page("📊", "Project Management & Task Tracking"),
        page("🍳", "Family Recipe Collection & Meal Planning"),
        page("💪", "Fitness Tracker & Workout Routines"),
        page("📚", "Book Notes & Reading List"),
        page("🌱", "Sustainable Gardening Tips & Plant Care"),
        page("🗣️", "Language Learning Progress & Resources"),
        page("🏠", "Home Renovation Ideas & Budget Tracker"),
        page("💰", "Personal Finance & Investment Portfolio"),
        page("🎬", "Movie & TV Show Watchlist with Reviews"),
        page("✅", "Daily Habit Tracker & Goal Setting"),
    ]
}

pub fn demo_workspaces() -> Vec<Workspace> {
    let workspace = |emoji: &str, name: &str, pages: Vec<Page>| Workspace {
        name: name.into(),
        emoji: emoji.into(),
        pages,
    };
    vec![
        workspace(
            "🏠",
            "Personal Life Management",
            vec![
                page("📔", "Daily Journal & Reflection"),
                page("🍏", "Health & Wellness Tracker"),
                page("🌟", "Personal Growth & Learning Goals"),
            ],
        ),
        workspace(
            "💼",
            "Professional Development",
            vec![
                page("🎯", "Career Objectives & Milestones"),
                page("🧠", "Skill Acquisition & Training Log"),
                page("🤝", "Networking Contacts & Events"),
            ],
        ),
        workspace(
            "🎨",
            "Creative Projects",
            vec![
                page("✍️", "Writing Ideas & Story Outlines"),
                page("🖼️", "Art & Design Portfolio"),
                page("🎵", "Music Composition & Practice Log"),
            ],
        ),
        workspace(
            "🏡",
            "Home Management",
            vec![
                page("💰", "Household Budget & Expense Tracking"),
                page("🏠", "Home Maintenance Schedule & Tasks"),
                page("📅", "Family Calendar & Event Planning"),
            ],
        ),
        workspace(
            "🧳",
            "Travel & Adventure",
            vec![
                page("🗺️", "Trip Planning & Itineraries"),
                page("🌎", "Travel Bucket List & Inspiration"),
                page("📸", "Travel Journal & Photo Gallery"),
            ],
        ),
    ]
}
