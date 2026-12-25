//! The KPI cards of shadcn's `dashboard-01` block.

use dioxus::prelude::*;

use crate::components::badge::{Badge, BadgeVariant};
use crate::components::card::{
    Card, CardAction, CardDescription, CardFooter, CardHeader, CardTitle,
};
use crate::icons::{IconTrendingDown, IconTrendingUp};

/// One KPI: its label, value, change and two lines of context.
#[derive(Clone, Debug, PartialEq)]
pub struct Kpi {
    pub label: String,
    pub value: String,
    pub change: String,
    pub up: bool,
    pub headline: String,
    pub detail: String,
}

fn kpi(label: &str, value: &str, change: &str, up: bool, headline: &str, detail: &str) -> Kpi {
    Kpi {
        label: label.into(),
        value: value.into(),
        change: change.into(),
        up,
        headline: headline.into(),
        detail: detail.into(),
    }
}

pub fn demo_kpis() -> Vec<Kpi> {
    vec![
        kpi(
            "Total Revenue",
            "$1,250.00",
            "+12.5%",
            true,
            "Trending up this month",
            "Visitors for the last 6 months",
        ),
        kpi(
            "New Customers",
            "1,234",
            "-20%",
            false,
            "Down 20% this period",
            "Acquisition needs attention",
        ),
        kpi(
            "Active Accounts",
            "45,678",
            "+12.5%",
            true,
            "Strong user retention",
            "Engagement exceed targets",
        ),
        kpi(
            "Growth Rate",
            "4.5%",
            "+4.5%",
            true,
            "Steady performance increase",
            "Meets growth projections",
        ),
    ]
}

/// Four KPI cards in a responsive grid.
#[component]
pub fn SectionCards(#[props(default = demo_kpis())] kpis: Vec<Kpi>) -> Element {
    rsx! {
        div { class: "sh:grid sh:grid-cols-1 sh:gap-4 sh:px-4 sh:*:data-[slot=card]:bg-linear-to-t sh:*:data-[slot=card]:from-primary/5 sh:*:data-[slot=card]:to-card sh:*:data-[slot=card]:shadow-xs sh:lg:px-6 sh:@xl/main:grid-cols-2 sh:@5xl/main:grid-cols-4 sh:dark:*:data-[slot=card]:bg-card",
            for card in kpis {
                Card { key: "{card.label}", class: "sh:@container/card",
                    CardHeader {
                        CardDescription { "{card.label}" }
                        CardTitle { class: "sh:text-2xl sh:font-semibold sh:tabular-nums sh:@[250px]/card:text-3xl", "{card.value}" }
                        CardAction {
                            Badge { variant: BadgeVariant::Outline,
                                if card.up { IconTrendingUp {} } else { IconTrendingDown {} }
                                "{card.change}"
                            }
                        }
                    }
                    CardFooter { class: "sh:flex-col sh:items-start sh:gap-1.5 sh:text-sm",
                        div { class: "sh:line-clamp-1 sh:flex sh:gap-2 sh:font-medium",
                            "{card.headline} "
                            if card.up { IconTrendingUp { class: "sh:size-4" } } else { IconTrendingDown { class: "sh:size-4" } }
                        }
                        div { class: "sh:text-muted-foreground", "{card.detail}" }
                    }
                }
            }
        }
    }
}
