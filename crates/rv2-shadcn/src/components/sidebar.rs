//! shadcn's `sidebar`: a collapsible application sidebar and its parts.
//!
//! - [`SidebarProvider`] holds the open state. Cmd/Ctrl+B toggles it through
//!   a window `keydown` listener held for the provider's lifetime, and a
//!   `matchMedia("(max-width: 767px)")` listener switches to the mobile sheet
//!   (ADR 006, S6).
//! - With `persist`, the state is written to the `sidebar_state` cookie on
//!   every change and read back on mount (S4, S5). It is off by default; the
//!   written value is one of two literals and a malformed cookie is ignored.
//!
//! Port losses: `asChild` on the menu buttons renders an `<a href>` (pass
//! `href`); on `SidebarGroupLabel` and `SidebarGroupAction` it is not ported.
//! The skeleton's width is fixed per index rather than random.

use dioxus::prelude::*;

use super::button::{Button, ButtonSize, ButtonVariant};
use super::input::Input;
use super::separator::Separator;
use super::sheet::{Sheet, SheetContent, SheetDescription, SheetHeader, SheetSide, SheetTitle};
use super::skeleton::Skeleton;
use super::tooltip::{Side, Tooltip, TooltipContent, TooltipTrigger};
use crate::class::{join, merge};
use crate::dom;
use crate::icons::PanelLeftIcon;
use crate::primitives::state::{Controllable, use_controllable};

/// The cookie the open state persists in.
pub const SIDEBAR_COOKIE_NAME: &str = "sidebar_state";
/// Seven days, in seconds.
pub const SIDEBAR_COOKIE_MAX_AGE: u32 = 60 * 60 * 24 * 7;
pub const SIDEBAR_WIDTH: &str = "16rem";
pub const SIDEBAR_WIDTH_MOBILE: &str = "18rem";
pub const SIDEBAR_WIDTH_ICON: &str = "3rem";
/// The media query below which the sidebar becomes a sheet.
pub const MOBILE_QUERY: &str = "(max-width: 767px)";

/// The exact cookie string written for `open`.
pub fn cookie_value(open: bool) -> String {
    format!("{SIDEBAR_COOKIE_NAME}={open}; path=/; max-age={SIDEBAR_COOKIE_MAX_AGE}")
}

/// The persisted state in a `document.cookie` string: `Some` only for exactly
/// `true` or `false`; anything else counts as absent.
pub fn parse_cookie(cookies: &str) -> Option<bool> {
    cookies.split(';').find_map(|pair| {
        let (name, value) = pair.trim().split_once('=')?;
        if name != SIDEBAR_COOKIE_NAME {
            return None;
        }
        match value {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        }
    })
}

/// Whether `key` with these modifiers is the toggle shortcut, Cmd/Ctrl+B.
pub fn is_toggle_shortcut(key: &str, meta: bool, ctrl: bool) -> bool {
    key == "b" && (meta || ctrl)
}

/// The sidebar's shared state, from [`use_sidebar`].
#[derive(Clone, Copy)]
pub struct SidebarContext {
    open: Controllable<bool>,
    open_mobile: Signal<bool>,
    is_mobile: Signal<bool>,
    persist: bool,
}

impl SidebarContext {
    /// `expanded` or `collapsed`.
    pub fn state(&self) -> &'static str {
        if self.open.get() {
            "expanded"
        } else {
            "collapsed"
        }
    }

    pub fn open(&self) -> bool {
        self.open.get()
    }

    pub fn is_mobile(&self) -> bool {
        (self.is_mobile)()
    }

    pub fn open_mobile(&self) -> bool {
        (self.open_mobile)()
    }

    pub fn set_open(&self, open: bool) {
        self.open.set(open);
        if self.persist {
            dom::set_cookie(&cookie_value(open));
        }
    }

    pub fn set_open_mobile(&self, open: bool) {
        let mut mobile = self.open_mobile;
        mobile.set(open);
    }

    /// Toggles the sheet on mobile and the sidebar otherwise.
    pub fn toggle(&self) {
        // Read into a local first: a `peek()` guard used as the argument lives
        // until the end of the statement, so the write inside panics with
        // `AlreadyBorrowed`.
        if *self.is_mobile.peek() {
            let open = !*self.open_mobile.peek();
            self.set_open_mobile(open);
        } else {
            let open = !self.open.peek();
            self.set_open(open);
        }
    }
}

/// The nearest sidebar's state. Panics outside a [`SidebarProvider`], as the
/// original throws.
pub fn use_sidebar() -> SidebarContext {
    use_context::<SidebarContext>()
}

/// Whether the viewport is phone-sized, kept current by a media listener.
pub fn use_is_mobile() -> Signal<bool> {
    dom::use_media(MOBILE_QUERY)
}

/// Holds a sidebar's open state, its shortcut and its layout wrapper.
#[component]
pub fn SidebarProvider(
    #[props(default = true)] default_open: bool,
    /// Controlled when `Some`.
    #[props(default)]
    open: ReadSignal<Option<bool>>,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    /// Persist the state in the `sidebar_state` cookie (off by default).
    #[props(default)]
    persist: bool,
    #[props(default)] style: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let initial = if persist {
        parse_cookie(&dom::cookie()).unwrap_or(default_open)
    } else {
        default_open
    };
    let state = use_controllable(open, move || initial, on_open_change);
    let is_mobile = use_is_mobile();
    let open_mobile = use_signal(|| false);
    let sidebar = use_context_provider(|| SidebarContext {
        open: state,
        open_mobile,
        is_mobile,
        persist,
    });
    dom::use_window_listener("keydown", move |event| {
        if is_toggle_shortcut(&event.key, event.meta, event.ctrl) {
            sidebar.toggle();
        }
    });
    let style = format!(
        "--sh-sidebar-width: {SIDEBAR_WIDTH}; --sh-sidebar-width-icon: {SIDEBAR_WIDTH_ICON}; {}",
        style.unwrap_or_default()
    );
    rsx! {
        div {
            "data-slot": "sidebar-wrapper",
            style,
            class: merge("sh:group/sidebar-wrapper sh:flex sh:min-h-svh sh:w-full sh:has-data-[variant=inset]:bg-sidebar", &class),
            ..attributes,
            {children}
        }
    }
}

/// The edge a sidebar sits on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}

/// `variant` of [`Sidebar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarVariant {
    #[default]
    Sidebar,
    Floating,
    Inset,
}

/// How a sidebar collapses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarCollapsible {
    #[default]
    Offcanvas,
    Icon,
    None,
}

impl SidebarCollapsible {
    fn as_str(self) -> &'static str {
        match self {
            Self::Offcanvas => "offcanvas",
            Self::Icon => "icon",
            Self::None => "none",
        }
    }
}

/// An application sidebar that collapses off-canvas or to icons, and becomes
/// a sheet on phones.
#[component]
pub fn Sidebar(
    #[props(default)] side: SidebarSide,
    #[props(default)] variant: SidebarVariant,
    #[props(default)] collapsible: SidebarCollapsible,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let sidebar = use_sidebar();
    if collapsible == SidebarCollapsible::None {
        return rsx! {
            div {
                "data-slot": "sidebar",
                class: merge("sh:flex sh:h-full sh:w-(--sh-sidebar-width) sh:flex-col sh:bg-sidebar sh:text-sidebar-foreground", &class),
                ..attributes,
                {children}
            }
        };
    }
    if sidebar.is_mobile() {
        return rsx! {
            Sheet {
                open: Some(sidebar.open_mobile()),
                on_open_change: move |open| sidebar.set_open_mobile(open),
                SheetContent {
                    side: if side == SidebarSide::Left { SheetSide::Left } else { SheetSide::Right },
                    show_close_button: false,
                    style: "--sh-sidebar-width: {SIDEBAR_WIDTH_MOBILE};",
                    class: "sh:w-(--sh-sidebar-width) sh:bg-sidebar sh:p-0 sh:text-sidebar-foreground",
                    SheetHeader { class: "sh:sr-only",
                        SheetTitle { "Sidebar" }
                        SheetDescription { "Displays the mobile sidebar." }
                    }
                    div { "data-sidebar": "sidebar", "data-slot": "sidebar", "data-mobile": "true", class: "sh:flex sh:h-full sh:w-full sh:flex-col", {children} }
                }
            }
        };
    }
    let state = sidebar.state();
    let floating = matches!(variant, SidebarVariant::Floating | SidebarVariant::Inset);
    let variant_name = match variant {
        SidebarVariant::Sidebar => "sidebar",
        SidebarVariant::Floating => "floating",
        SidebarVariant::Inset => "inset",
    };
    let side_name = if side == SidebarSide::Left {
        "left"
    } else {
        "right"
    };
    rsx! {
        div {
            class: "sh:group sh:peer sh:hidden sh:text-sidebar-foreground sh:md:block",
            "data-state": state,
            "data-collapsible": if state == "collapsed" { collapsible.as_str() } else { "" },
            "data-variant": variant_name,
            "data-side": side_name,
            "data-slot": "sidebar",
            div {
                "data-slot": "sidebar-gap",
                class: join(&[
                    "sh:relative sh:w-(--sh-sidebar-width) sh:bg-transparent sh:transition-[width] sh:duration-200 sh:ease-linear sh:group-data-[collapsible=offcanvas]:w-0 sh:group-data-[side=right]:rotate-180",
                    if floating {
                        "sh:group-data-[collapsible=icon]:w-[calc(var(--sh-sidebar-width-icon)+(--spacing(4)))]"
                    } else {
                        "sh:group-data-[collapsible=icon]:w-(--sh-sidebar-width-icon)"
                    },
                ]),
            }
            div {
                "data-slot": "sidebar-container",
                class: merge(
                    &join(&[
                        "sh:fixed sh:inset-y-0 sh:top-[var(--sh-sidebar-top,0px)] sh:z-10 sh:hidden sh:w-(--sh-sidebar-width) sh:transition-[left,right,width] sh:duration-200 sh:ease-linear sh:md:flex",
                        if side == SidebarSide::Left {
                            "sh:left-0 sh:group-data-[collapsible=offcanvas]:left-[calc(var(--sh-sidebar-width)*-1)]"
                        } else {
                            "sh:right-0 sh:group-data-[collapsible=offcanvas]:right-[calc(var(--sh-sidebar-width)*-1)]"
                        },
                        if floating {
                            "sh:p-2 sh:group-data-[collapsible=icon]:w-[calc(var(--sh-sidebar-width-icon)+(--spacing(4))+2px)]"
                        } else {
                            "sh:group-data-[collapsible=icon]:w-(--sh-sidebar-width-icon) sh:group-data-[side=left]:border-r sh:group-data-[side=right]:border-l"
                        },
                    ]),
                    &class,
                ),
                ..attributes,
                div {
                    "data-sidebar": "sidebar",
                    "data-slot": "sidebar-inner",
                    class: "sh:flex sh:h-full sh:w-full sh:flex-col sh:bg-sidebar sh:group-data-[variant=floating]:rounded-lg sh:group-data-[variant=floating]:border sh:group-data-[variant=floating]:border-sidebar-border sh:group-data-[variant=floating]:shadow-sm",
                    {children}
                }
            }
        }
    }
}

/// The button that opens and closes the sidebar.
#[component]
pub fn SidebarTrigger(
    #[props(default)] class: Option<String>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    let sidebar = use_sidebar();
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Icon,
            class: merge("sh:size-7", &class),
            onclick: move |event| {
                if let Some(handler) = onclick {
                    handler.call(event);
                }
                sidebar.toggle();
            },
            PanelLeftIcon {}
            span { class: "sh:sr-only", "Toggle Sidebar" }
        }
    }
}

/// A thin strip on the sidebar's edge that toggles it when clicked.
#[component]
pub fn SidebarRail(#[props(default)] class: Option<String>) -> Element {
    let sidebar = use_sidebar();
    rsx! {
        button {
            r#type: "button",
            "data-sidebar": "rail",
            "data-slot": "sidebar-rail",
            "aria-label": "Toggle Sidebar",
            tabindex: "-1",
            title: "Toggle Sidebar",
            onclick: move |_| sidebar.toggle(),
            class: merge(
                "sh:absolute sh:inset-y-0 sh:z-20 sh:hidden sh:w-4 sh:-translate-x-1/2 sh:transition-all sh:ease-linear sh:group-data-[side=left]:-right-4 sh:group-data-[side=right]:left-0 sh:after:absolute sh:after:inset-y-0 sh:after:left-1/2 sh:after:w-[2px] sh:hover:after:bg-sidebar-border sh:sm:flex sh:in-data-[side=left]:cursor-w-resize sh:in-data-[side=right]:cursor-e-resize sh:[[data-side=left][data-state=collapsed]_&]:cursor-e-resize sh:[[data-side=right][data-state=collapsed]_&]:cursor-w-resize sh:group-data-[collapsible=offcanvas]:translate-x-0 sh:group-data-[collapsible=offcanvas]:after:left-full sh:hover:group-data-[collapsible=offcanvas]:bg-sidebar sh:[[data-side=left][data-collapsible=offcanvas]_&]:-right-2 sh:[[data-side=right][data-collapsible=offcanvas]_&]:-left-2",
                &class,
            ),
        }
    }
}

/// The page content beside the sidebar.
#[component]
pub fn SidebarInset(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        main {
            "data-slot": "sidebar-inset",
            class: merge(
                "sh:relative sh:flex sh:w-full sh:flex-1 sh:flex-col sh:bg-background sh:md:peer-data-[variant=inset]:m-2 sh:md:peer-data-[variant=inset]:ml-0 sh:md:peer-data-[variant=inset]:rounded-xl sh:md:peer-data-[variant=inset]:shadow-sm sh:md:peer-data-[variant=inset]:peer-data-[state=collapsed]:ml-2",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// A compact search field inside the sidebar.
#[component]
pub fn SidebarInput(
    #[props(default)] placeholder: Option<String>,
    #[props(default)] id: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(default)] oninput: Option<EventHandler<FormEvent>>,
) -> Element {
    rsx! {
        Input { id, placeholder, oninput, class: merge("sh:h-8 sh:w-full sh:bg-background sh:shadow-none", &class) }
    }
}

/// The sidebar's top area.
#[component]
pub fn SidebarHeader(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div { "data-slot": "sidebar-header", "data-sidebar": "header", class: merge("sh:flex sh:flex-col sh:gap-2 sh:p-2", &class), ..attributes, {children} }
    }
}

/// The sidebar's bottom area.
#[component]
pub fn SidebarFooter(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div { "data-slot": "sidebar-footer", "data-sidebar": "footer", class: merge("sh:flex sh:flex-col sh:gap-2 sh:p-2", &class), ..attributes, {children} }
    }
}

/// A rule between sidebar sections.
#[component]
pub fn SidebarSeparator(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        Separator { class: merge("sh:mx-2 sh:w-auto sh:bg-sidebar-border", &class) }
    }
}

/// The sidebar's scrolling middle.
#[component]
pub fn SidebarContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "sidebar-content",
            "data-sidebar": "content",
            class: merge("sh:flex sh:min-h-0 sh:flex-1 sh:flex-col sh:gap-2 sh:overflow-auto sh:group-data-[collapsible=icon]:overflow-hidden", &class),
            ..attributes,
            {children}
        }
    }
}

/// A titled section of the sidebar.
#[component]
pub fn SidebarGroup(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div { "data-slot": "sidebar-group", "data-sidebar": "group", class: merge("sh:relative sh:flex sh:w-full sh:min-w-0 sh:flex-col sh:p-2", &class), ..attributes, {children} }
    }
}

/// A sidebar group's small heading.
#[component]
pub fn SidebarGroupLabel(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "sidebar-group-label",
            "data-sidebar": "group-label",
            class: merge(
                "sh:flex sh:h-8 sh:shrink-0 sh:items-center sh:rounded-md sh:px-2 sh:text-xs sh:font-medium sh:text-sidebar-foreground/70 sh:ring-sidebar-ring sh:outline-hidden sh:transition-[margin,opacity] sh:duration-200 sh:ease-linear sh:focus-visible:ring-2 sh:[&>svg]:size-4 sh:[&>svg]:shrink-0 sh:group-data-[collapsible=icon]:-mt-8 sh:group-data-[collapsible=icon]:opacity-0",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// A small icon button in a sidebar group's heading.
#[component]
pub fn SidebarGroupAction(
    #[props(default)] class: Option<String>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        button {
            r#type: "button",
            "data-slot": "sidebar-group-action",
            "data-sidebar": "group-action",
            class: merge(
                "sh:absolute sh:top-3.5 sh:right-3 sh:flex sh:aspect-square sh:w-5 sh:items-center sh:justify-center sh:rounded-md sh:p-0 sh:text-sidebar-foreground sh:ring-sidebar-ring sh:outline-hidden sh:transition-transform sh:hover:bg-sidebar-accent sh:hover:text-sidebar-accent-foreground sh:focus-visible:ring-2 sh:[&>svg]:size-4 sh:[&>svg]:shrink-0 sh:after:absolute sh:after:-inset-2 sh:md:after:hidden sh:group-data-[collapsible=icon]:hidden",
                &class,
            ),
            onclick: move |event| {
                if let Some(handler) = onclick {
                    handler.call(event);
                }
            },
            ..attributes,
            {children}
        }
    }
}

/// The body of a sidebar group.
#[component]
pub fn SidebarGroupContent(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div { "data-slot": "sidebar-group-content", "data-sidebar": "group-content", class: merge("sh:w-full sh:text-sm", &class), ..attributes, {children} }
    }
}

/// A list of sidebar menu items.
#[component]
pub fn SidebarMenu(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        ul { "data-slot": "sidebar-menu", "data-sidebar": "menu", class: merge("sh:flex sh:w-full sh:min-w-0 sh:flex-col sh:gap-1", &class), ..attributes, {children} }
    }
}

/// One entry of a sidebar menu.
#[component]
pub fn SidebarMenuItem(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        li { "data-slot": "sidebar-menu-item", "data-sidebar": "menu-item", class: merge("sh:group/menu-item sh:relative", &class), ..attributes, {children} }
    }
}

/// `variant` of [`SidebarMenuButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarMenuButtonVariant {
    #[default]
    Default,
    Outline,
}

/// `size` of [`SidebarMenuButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarMenuButtonSize {
    #[default]
    Default,
    Sm,
    Lg,
}

/// shadcn's `sidebarMenuButtonVariants`.
pub fn sidebar_menu_button_variants(
    variant: SidebarMenuButtonVariant,
    size: SidebarMenuButtonSize,
) -> String {
    join(&[
        "sh:peer/menu-button sh:flex sh:w-full sh:items-center sh:gap-2 sh:overflow-hidden sh:rounded-md sh:p-2 sh:text-left sh:text-sm sh:ring-sidebar-ring sh:outline-hidden sh:transition-[width,height,padding] sh:group-has-data-[sidebar=menu-action]/menu-item:pr-8 sh:group-data-[collapsible=icon]:size-8! sh:group-data-[collapsible=icon]:p-2! sh:hover:bg-sidebar-accent sh:hover:text-sidebar-accent-foreground sh:focus-visible:ring-2 sh:active:bg-sidebar-accent sh:active:text-sidebar-accent-foreground sh:disabled:pointer-events-none sh:disabled:opacity-50 sh:aria-disabled:pointer-events-none sh:aria-disabled:opacity-50 sh:data-[active=true]:bg-sidebar-accent sh:data-[active=true]:font-medium sh:data-[active=true]:text-sidebar-accent-foreground sh:data-[state=open]:hover:bg-sidebar-accent sh:data-[state=open]:hover:text-sidebar-accent-foreground sh:[&>span:last-child]:truncate sh:[&>svg]:size-4 sh:[&>svg]:shrink-0",
        match variant {
            SidebarMenuButtonVariant::Default => {
                "sh:hover:bg-sidebar-accent sh:hover:text-sidebar-accent-foreground"
            }
            SidebarMenuButtonVariant::Outline => {
                "sh:bg-background sh:shadow-[0_0_0_1px_var(--sh-color-sidebar-border)] sh:hover:bg-sidebar-accent sh:hover:text-sidebar-accent-foreground sh:hover:shadow-[0_0_0_1px_var(--sh-color-sidebar-accent)]"
            }
        },
        match size {
            SidebarMenuButtonSize::Default => "sh:h-8 sh:text-sm",
            SidebarMenuButtonSize::Sm => "sh:h-7 sh:text-xs",
            SidebarMenuButtonSize::Lg => "sh:h-12 sh:text-sm sh:group-data-[collapsible=icon]:p-0!",
        },
    ])
}

/// A sidebar menu entry's button, or link with `href`; with `tooltip`, a
/// tooltip shows its label while the sidebar is collapsed to icons.
#[component]
pub fn SidebarMenuButton(
    #[props(default)] href: Option<String>,
    #[props(default)] is_active: bool,
    #[props(default)] variant: SidebarMenuButtonVariant,
    #[props(default)] size: SidebarMenuButtonSize,
    #[props(default)] tooltip: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let sidebar = use_sidebar();
    let size_name = match size {
        SidebarMenuButtonSize::Default => "default",
        SidebarMenuButtonSize::Sm => "sm",
        SidebarMenuButtonSize::Lg => "lg",
    };
    let class = merge(&sidebar_menu_button_variants(variant, size), &class);
    let button = match href {
        Some(href) => rsx! {
            a {
                href,
                "data-slot": "sidebar-menu-button",
                "data-sidebar": "menu-button",
                "data-size": size_name,
                "data-active": is_active,
                class,
                onclick: move |event| {
                    if let Some(handler) = onclick {
                        handler.call(event);
                    }
                },
                ..attributes,
                {children}
            }
        },
        None => rsx! {
            button {
                r#type: "button",
                "data-slot": "sidebar-menu-button",
                "data-sidebar": "menu-button",
                "data-size": size_name,
                "data-active": is_active,
                class,
                onclick: move |event| {
                    if let Some(handler) = onclick {
                        handler.call(event);
                    }
                },
                ..attributes,
                {children}
            }
        },
    };
    let Some(tooltip) = tooltip else {
        return button;
    };
    let show = sidebar.state() == "collapsed" && !sidebar.is_mobile();
    rsx! {
        Tooltip {
            TooltipTrigger { as_child: true, {button} }
            if show {
                TooltipContent { side: Side::Right, "{tooltip}" }
            }
        }
    }
}

/// A small action button at a sidebar menu entry's end.
#[component]
pub fn SidebarMenuAction(
    /// Shows only while the entry is hovered or focused (desktop).
    #[props(default)]
    show_on_hover: bool,
    #[props(default)] class: Option<String>,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        button {
            r#type: "button",
            "data-slot": "sidebar-menu-action",
            "data-sidebar": "menu-action",
            class: merge(
                &join(&[
                    "sh:absolute sh:top-1.5 sh:right-1 sh:flex sh:aspect-square sh:w-5 sh:items-center sh:justify-center sh:rounded-md sh:p-0 sh:text-sidebar-foreground sh:ring-sidebar-ring sh:outline-hidden sh:transition-transform sh:peer-hover/menu-button:text-sidebar-accent-foreground sh:hover:bg-sidebar-accent sh:hover:text-sidebar-accent-foreground sh:focus-visible:ring-2 sh:[&>svg]:size-4 sh:[&>svg]:shrink-0 sh:after:absolute sh:after:-inset-2 sh:md:after:hidden sh:peer-data-[size=sm]/menu-button:top-1 sh:peer-data-[size=default]/menu-button:top-1.5 sh:peer-data-[size=lg]/menu-button:top-2.5 sh:group-data-[collapsible=icon]:hidden",
                    if show_on_hover {
                        "sh:group-focus-within/menu-item:opacity-100 sh:group-hover/menu-item:opacity-100 sh:peer-data-[active=true]/menu-button:text-sidebar-accent-foreground sh:data-[state=open]:opacity-100 sh:md:opacity-0"
                    } else {
                        ""
                    },
                ]),
                &class,
            ),
            onclick: move |event| {
                if let Some(handler) = onclick {
                    handler.call(event);
                }
            },
            ..attributes,
            {children}
        }
    }
}

/// A count at a sidebar menu entry's end.
#[component]
pub fn SidebarMenuBadge(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-slot": "sidebar-menu-badge",
            "data-sidebar": "menu-badge",
            class: merge(
                "sh:pointer-events-none sh:absolute sh:right-1 sh:flex sh:h-5 sh:min-w-5 sh:items-center sh:justify-center sh:rounded-md sh:px-1 sh:text-xs sh:font-medium sh:text-sidebar-foreground sh:tabular-nums sh:select-none sh:peer-hover/menu-button:text-sidebar-accent-foreground sh:peer-data-[active=true]/menu-button:text-sidebar-accent-foreground sh:peer-data-[size=sm]/menu-button:top-1 sh:peer-data-[size=default]/menu-button:top-1.5 sh:peer-data-[size=lg]/menu-button:top-2.5 sh:group-data-[collapsible=icon]:hidden",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// A placeholder menu entry while the menu loads.
#[component]
pub fn SidebarMenuSkeleton(
    #[props(default)] show_icon: bool,
    /// Varies the text bar's width (50–89%).
    #[props(default)]
    index: usize,
    #[props(default)] class: Option<String>,
) -> Element {
    let width = 50 + (index * 37) % 40;
    rsx! {
        div {
            "data-slot": "sidebar-menu-skeleton",
            "data-sidebar": "menu-skeleton",
            class: merge("sh:flex sh:h-8 sh:items-center sh:gap-2 sh:rounded-md sh:px-2", &class),
            if show_icon {
                Skeleton { class: "sh:size-4 sh:rounded-md" }
            }
            Skeleton { class: "sh:h-4 sh:max-w-(--sh-skeleton-width) sh:flex-1", style: "--sh-skeleton-width: {width}%;" }
        }
    }
}

/// A nested list under a sidebar menu entry.
#[component]
pub fn SidebarMenuSub(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        ul {
            "data-slot": "sidebar-menu-sub",
            "data-sidebar": "menu-sub",
            class: merge(
                "sh:mx-3.5 sh:flex sh:min-w-0 sh:translate-x-px sh:flex-col sh:gap-1 sh:border-l sh:border-sidebar-border sh:px-2.5 sh:py-0.5 sh:group-data-[collapsible=icon]:hidden",
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}

/// One entry of a nested sidebar list.
#[component]
pub fn SidebarMenuSubItem(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        li { "data-slot": "sidebar-menu-sub-item", "data-sidebar": "menu-sub-item", class: merge("sh:group/menu-sub-item sh:relative", &class), ..attributes, {children} }
    }
}

/// `size` of [`SidebarMenuSubButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarMenuSubButtonSize {
    Sm,
    #[default]
    Md,
}

/// A link in a nested sidebar list.
#[component]
pub fn SidebarMenuSubButton(
    #[props(default)] href: String,
    #[props(default)] size: SidebarMenuSubButtonSize,
    #[props(default)] is_active: bool,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (size_name, size_class) = match size {
        SidebarMenuSubButtonSize::Sm => ("sm", "sh:text-xs"),
        SidebarMenuSubButtonSize::Md => ("md", "sh:text-sm"),
    };
    rsx! {
        a {
            href,
            "data-slot": "sidebar-menu-sub-button",
            "data-sidebar": "menu-sub-button",
            "data-size": size_name,
            "data-active": is_active,
            class: merge(
                &join(&[
                    "sh:flex sh:h-7 sh:min-w-0 sh:-translate-x-px sh:items-center sh:gap-2 sh:overflow-hidden sh:rounded-md sh:px-2 sh:text-sidebar-foreground sh:ring-sidebar-ring sh:outline-hidden sh:hover:bg-sidebar-accent sh:hover:text-sidebar-accent-foreground sh:focus-visible:ring-2 sh:active:bg-sidebar-accent sh:active:text-sidebar-accent-foreground sh:disabled:pointer-events-none sh:disabled:opacity-50 sh:aria-disabled:pointer-events-none sh:aria-disabled:opacity-50 sh:[&>span:last-child]:truncate sh:[&>svg]:size-4 sh:[&>svg]:shrink-0 sh:[&>svg]:text-sidebar-accent-foreground sh:data-[active=true]:bg-sidebar-accent sh:data-[active=true]:text-sidebar-accent-foreground sh:group-data-[collapsible=icon]:hidden",
                    size_class,
                ]),
                &class,
            ),
            ..attributes,
            {children}
        }
    }
}
