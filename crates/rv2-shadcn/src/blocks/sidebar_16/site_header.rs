//! The site header of shadcn's `sidebar-16` block.

use dioxus::prelude::*;

use crate::components::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::label::Label;
use crate::components::separator::{Orientation, Separator};
use crate::components::sidebar::{SidebarInput, use_sidebar};
use crate::icons::{SearchIcon, SidebarIcon};

/// The sticky page header: the sidebar toggle, the breadcrumb and search.
#[component]
pub fn SiteHeader() -> Element {
    let sidebar = use_sidebar();
    rsx! {
        header { class: "sh:sticky sh:top-0 sh:z-50 sh:flex sh:w-full sh:items-center sh:border-b sh:bg-background",
            div { class: "sh:flex sh:h-(--sh-header-height) sh:w-full sh:items-center sh:gap-2 sh:px-4",
                Button { class: "sh:h-8 sh:w-8", variant: ButtonVariant::Ghost, size: ButtonSize::Icon, aria_label: "Toggle Sidebar", onclick: move |_| sidebar.toggle(),
                    SidebarIcon {}
                }
                Separator { orientation: Orientation::Vertical, class: "sh:mr-2 sh:h-4" }
                Breadcrumb { class: "sh:hidden sh:sm:block",
                    BreadcrumbList {
                        BreadcrumbItem { BreadcrumbLink { href: "#", "Build Your Application" } }
                        BreadcrumbSeparator {}
                        BreadcrumbItem { BreadcrumbPage { "Data Fetching" } }
                    }
                }
                form { role: "search", class: "sh:w-full sh:sm:ml-auto sh:sm:w-auto",
                    onsubmit: move |event: FormEvent| event.prevent_default(),
                    div { class: "sh:relative",
                        Label { html_for: "site-search", class: "sh:sr-only", "Search" }
                        SidebarInput { id: "site-search", placeholder: "Type to search...", class: "sh:h-8 sh:pl-7" }
                        SearchIcon { class: "sh:pointer-events-none sh:absolute sh:top-1/2 sh:left-2 sh:size-4 sh:-translate-y-1/2 sh:opacity-50 sh:select-none" }
                    }
                }
            }
        }
    }
}
