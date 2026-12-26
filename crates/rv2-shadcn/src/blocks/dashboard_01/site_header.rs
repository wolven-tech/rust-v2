//! The header of shadcn's `dashboard-01` block.

use dioxus::prelude::*;

use crate::class::merge;
use crate::components::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::separator::{Orientation, Separator};
use crate::components::sidebar::SidebarTrigger;

/// The page header: the sidebar trigger and the page title.
#[component]
pub fn SiteHeader(
    #[props(default = "Documents".to_string())] title: String,
    /// A link at the right edge: its label and href.
    #[props(default)]
    link: Option<(String, String)>,
) -> Element {
    rsx! {
        header { class: "sh:flex sh:h-(--sh-header-height) sh:shrink-0 sh:items-center sh:gap-2 sh:border-b sh:transition-[width,height] sh:ease-linear sh:group-has-data-[collapsible=icon]/sidebar-wrapper:h-(--sh-header-height)",
            div { class: "sh:flex sh:w-full sh:items-center sh:gap-1 sh:px-4 sh:lg:gap-2 sh:lg:px-6",
                SidebarTrigger { class: "sh:-ml-1" }
                Separator { orientation: Orientation::Vertical, class: "sh:mx-2 sh:data-[orientation=vertical]:h-4" }
                h1 { class: "sh:text-base sh:font-medium", "{title}" }
                if let Some((label, href)) = link {
                    div { class: "sh:ml-auto sh:flex sh:items-center sh:gap-2",
                        a { href, rel: "noopener noreferrer", target: "_blank", class: merge(&button_variants(ButtonVariant::Ghost, ButtonSize::Sm), &Some("sh:hidden sh:sm:flex sh:dark:text-foreground".to_string())), "{label}" }
                    }
                }
            }
        }
    }
}
