//! The workspace frame model: menu and chat data, and the splitter widths, as pure functions the
//! component and the tests share.

/// Below this width (CSS px) the sidebar and the work area are drawers.
pub const NARROW_PX: f64 = 720.0;

/// Look of the frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FrameStyle {
    #[default]
    Inset,
    Flat,
}

impl FrameStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Inset => "inset",
            Self::Flat => "flat",
        }
    }
}

/// A resizable width: its default and its bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WidthRange {
    pub default: f64,
    pub min: f64,
    pub max: f64,
}

impl WidthRange {
    pub const fn new(default: f64, min: f64, max: f64) -> Self {
        Self { default, min, max }
    }
}

impl Default for WidthRange {
    fn default() -> Self {
        Self::new(264.0, 200.0, 420.0)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuIcon {
    #[default]
    Dot,
    Chat,
    Folder,
    Plug,
}

impl MenuIcon {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Dot => "dot",
            Self::Chat => "chat",
            Self::Folder => "folder",
            Self::Plug => "plug",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MenuItem {
    pub item_label: String,
    pub item_icon: MenuIcon,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MenuGroup {
    pub title: String,
    pub items: Vec<MenuItem>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FrameAccount {
    pub name: String,
    pub avatar_url: Option<String>,
    pub email: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChatRow {
    pub id: String,
    pub title: String,
    pub pinned: bool,
    pub unread: bool,
    pub project_id: Option<String>,
    pub section: Option<String>,
}

/// Chats split for the sidebar: pinned first, then the unpinned chats that belong to
/// no project, then the chats in each project in `project_list` order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatGroups {
    pub pinned: Vec<ChatRow>,
    pub recent: Vec<ChatRow>,
    pub by_project: Vec<(String, Vec<ChatRow>)>,
}

pub fn group_chats(chats: &[ChatRow], projects: &[String]) -> ChatGroups {
    let pinned: Vec<ChatRow> = chats.iter().filter(|c| c.pinned).cloned().collect();
    let recent: Vec<ChatRow> = chats
        .iter()
        .filter(|c| !c.pinned && c.project_id.is_none())
        .cloned()
        .collect();
    let by_project = projects
        .iter()
        .map(|p| {
            let rows = chats
                .iter()
                .filter(|c| !c.pinned && c.project_id.as_deref() == Some(p.as_str()))
                .cloned()
                .collect();
            (p.clone(), rows)
        })
        .collect();
    ChatGroups {
        pinned,
        recent,
        by_project,
    }
}

/// Clamps a width into `[min, max]`.
pub fn clamp_width(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

/// Width after a pointer drag. A work-area edge is dragged leftwards to grow, so it
/// is `invert`ed.
pub fn drag_width(start_width: f64, start_x: f64, x: f64, range: WidthRange, invert: bool) -> f64 {
    let delta = if invert { start_x - x } else { x - start_x };
    clamp_width(start_width + delta, range.min, range.max)
}

/// Width after a key on a focused splitter: arrows step by 16px (48px with Shift),
/// Home and End jump to the bounds. `None` for keys the splitter does not use.
/// `grow_key` is the arrow that grows the pane (`ArrowRight` for the sidebar).
pub fn resize_key(
    current: f64,
    key: &str,
    shift: bool,
    grow_key: &str,
    range: WidthRange,
) -> Option<f64> {
    let step = if shift { 48.0 } else { 16.0 };
    let next = match key {
        "Home" => range.min,
        "End" => range.max,
        k if k == grow_key => current + step,
        k if (k == "ArrowLeft" || k == "ArrowRight") && k != grow_key => current - step,
        _ => return None,
    };
    Some(clamp_width(next, range.min, range.max))
}

/// Width after a double-click on a splitter: back to the default.
pub fn reset_width(range: WidthRange) -> f64 {
    range.default
}
