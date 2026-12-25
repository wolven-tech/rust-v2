//! Demos for rv2-shadcn's command, combobox, calendar, chart and sidebar.

use dioxus::prelude::*;
use rv2_shadcn::components::calendar::{Calendar, CalendarMode, Date, DateRange};
use rv2_shadcn::components::chart::*;
use rv2_shadcn::components::combobox::*;
use rv2_shadcn::components::command::*;
use rv2_shadcn::components::sidebar::*;
use rv2_shadcn::icons::{FileIcon, InfoIcon, SearchIcon};

use super::Demo;

pub fn CalendarDemo() -> Element {
    let mut day = use_signal(|| Date::new(2026, 12, 23));
    let mut range = use_signal(|| DateRange {
        from: Date::new(2026, 12, 8),
        to: Date::new(2026, 12, 12),
    });
    rsx! {
        Demo { name: "Calendar",
            div { class: "gl-row",
                Calendar { selected: day(), today: Date::new(2026, 12, 23), on_select: move |picked| day.set(Some(picked)) }
                Calendar { mode: CalendarMode::Range, range: range(), on_range_select: move |picked| range.set(picked) }
            }
        }
    }
}

pub fn ChartDemo() -> Element {
    let config = vec![
        ChartSeries::new("desktop", "Desktop", "var(--sh-color-chart-1)"),
        ChartSeries::new("mobile", "Mobile", "var(--sh-color-chart-2)"),
    ];
    let data: Vec<ChartRow> = [
        ("Jan", 186.0, 80.0),
        ("Feb", 305.0, 200.0),
        ("Mar", 237.0, 120.0),
        ("Apr", 73.0, 190.0),
        ("May", 209.0, 130.0),
        ("Jun", 214.0, 140.0),
    ]
    .into_iter()
    .map(|(label, desktop, mobile)| ChartRow {
        label: label.to_string(),
        values: vec![
            ("desktop".to_string(), desktop),
            ("mobile".to_string(), mobile),
        ],
    })
    .collect();
    let keys = vec!["mobile".to_string(), "desktop".to_string()];
    rsx! {
        Demo { name: "ChartContainer", wide: true,
            div { class: "gl-stack", style: "max-width: none;",
                ChartContainer { config: config.clone(),
                    ChartTooltip { data: data.clone(),
                        AreaChart { data: data.clone(), keys: keys.clone(), stacked: true }
                        ChartTooltipContent {}
                    }
                    ChartLegend { ChartLegendContent {} }
                }
                ChartContainer { config: config.clone(),
                    BarChart { data: data.clone(), keys: keys.clone() }
                }
                ChartContainer { config,
                    LineChart { data, keys }
                }
            }
        }
    }
}

pub fn ComboboxDemo() -> Element {
    let frameworks = [
        ("next", "Next.js"),
        ("svelte", "SvelteKit"),
        ("nuxt", "Nuxt.js"),
        ("remix", "Remix"),
        ("astro", "Astro"),
    ];
    rsx! {
        Demo { name: "Combobox",
            div { class: "gl-stack",
                Combobox {
                    ComboboxInput { placeholder: "Select a framework" }
                    ComboboxContent {
                        ComboboxList {
                            for (value , label) in frameworks {
                                ComboboxItem { key: "{value}", value, label, "{label}" }
                            }
                        }
                        ComboboxEmpty { "No framework found." }
                    }
                }
                Combobox { multiple: true, default_value: vec!["next".to_string()],
                    ComboboxChips {
                        ComboboxChosenChips {}
                        ComboboxChipsInput { placeholder: "Add framework" }
                    }
                    ComboboxContent {
                        ComboboxList {
                            for (value , label) in frameworks {
                                ComboboxItem { key: "{value}", value, label, "{label}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn CommandDemo() -> Element {
    rsx! {
        Demo { name: "Command",
            div { style: "border: 1px solid #0000001a; border-radius: 8px; max-width: 450px;",
                Command {
                    CommandInput { placeholder: "Type a command or search..." }
                    CommandList {
                        CommandEmpty { "No results found." }
                        CommandGroup { heading: "Suggestions",
                            CommandItem { value: "Calendar", InfoIcon {} span { "Calendar" } }
                            CommandItem { value: "Search Emoji", keywords: vec!["smile".to_string()], SearchIcon {} span { "Search Emoji" } }
                            CommandItem { value: "Calculator", disabled: true, span { "Calculator" } }
                        }
                        CommandSeparator {}
                        CommandGroup { heading: "Settings",
                            CommandItem { value: "Profile", FileIcon {} span { "Profile" } CommandShortcut { "⌘P" } }
                            CommandItem { value: "Billing", span { "Billing" } CommandShortcut { "⌘B" } }
                        }
                    }
                }
            }
        }
    }
}

pub fn SidebarDemo() -> Element {
    rsx! {
        Demo { name: "SidebarProvider", wide: true,
            div { style: "position: relative; height: 360px; overflow: hidden; border-radius: 8px; transform: translateZ(0);",
                SidebarProvider { style: "min-height: 100%;",
                    Sidebar { collapsible: SidebarCollapsible::Icon,
                        SidebarHeader { SidebarInput { placeholder: "Search" } }
                        SidebarContent {
                            SidebarGroup {
                                SidebarGroupLabel { "Application" }
                                SidebarGroupContent {
                                    SidebarMenu {
                                        for (label , active) in [("Home", true), ("Inbox", false), ("Calendar", false), ("Search", false)] {
                                            SidebarMenuItem { key: "{label}",
                                                SidebarMenuButton { is_active: active, tooltip: label, FileIcon {} span { "{label}" } }
                                                if label == "Inbox" {
                                                    SidebarMenuBadge { "24" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        SidebarRail {}
                    }
                    SidebarInset {
                        header { style: "display: flex; align-items: center; gap: 8px; padding: 8px 16px; border-bottom: 1px solid #0000001a;",
                            SidebarTrigger {}
                            span { "Press ⌘B to toggle" }
                        }
                        div { class: "gl-canvas", style: "margin: 16px;", "Page content" }
                    }
                }
            }
        }
    }
}
