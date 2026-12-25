//! shadcn's `dashboard-01` block: an inset app shell with KPI cards, an
//! interactive area chart and a sortable, selectable, paged, reorderable
//! data table.
//!
//! Port losses: `@tanstack/react-table` and `@dnd-kit` are replaced by
//! [`table_model`]; drag reorder moves a row onto the row the pointer
//! enters rather than animating the gap. The section viewer drawer shows the
//! row's fields without the original's embedded chart. `toast.promise`
//! becomes a loading toast settled by [`crate::components::sonner`].

use dioxus::prelude::*;

pub mod app_sidebar;
pub mod chart_area_interactive;
pub mod data;
pub mod data_table;
pub mod nav;
pub mod section_cards;
pub mod site_header;
pub mod table_model;

pub use app_sidebar::AppSidebar;
pub use chart_area_interactive::ChartAreaInteractive;
pub use data_table::DataTable;
pub use nav::{DashboardNav, NavIcon, NavItem};
pub use section_cards::SectionCards;
pub use site_header::SiteHeader;
pub use table_model::{DocRow, TableModel};

use crate::components::sidebar::{SidebarInset, SidebarProvider, SidebarVariant};
use crate::components::sonner::Toaster;

/// A dashboard: KPI cards, a visitors chart and the documents table.
#[component]
pub fn Dashboard01(
    #[props(default = data::demo_rows())] rows: Vec<DocRow>,
    /// The product, user and links; shadcn's demo by default.
    #[props(default = DashboardNav::demo())]
    nav: DashboardNav,
    /// The account menu's Log out; without it the item is not drawn.
    #[props(default)]
    on_log_out: Option<EventHandler<()>>,
) -> Element {
    rsx! {
        SidebarProvider { style: "--sh-sidebar-width: calc(var(--sh-spacing) * 72); --sh-header-height: calc(var(--sh-spacing) * 12);",
            AppSidebar { variant: SidebarVariant::Inset, nav: nav.clone(), on_log_out }
            SidebarInset {
                SiteHeader { title: nav.title.clone(), link: nav.header_link.clone() }
                div { class: "sh:flex sh:flex-1 sh:flex-col",
                    div { class: "sh:@container/main sh:flex sh:flex-1 sh:flex-col sh:gap-2",
                        div { class: "sh:flex sh:flex-col sh:gap-4 sh:py-4 sh:md:gap-6 sh:md:py-6",
                            SectionCards {}
                            div { class: "sh:px-4 sh:lg:px-6", ChartAreaInteractive {} }
                            DataTable { rows }
                        }
                    }
                }
            }
        }
        Toaster {}
    }
}
