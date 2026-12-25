//! shadcn's `table`.

use dioxus::prelude::*;

use crate::class::merge;

/// A data table in a horizontally scrolling container.
#[component]
pub fn Table(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div { "data-slot": "table-container", class: "sh:relative sh:w-full sh:overflow-x-auto",
            table {
                "data-slot": "table",
                class: merge("sh:w-full sh:caption-bottom sh:text-sm", &class),
                ..attributes,
                {children}
            }
        }
    }
}

/// The table's header rows.
#[component]
pub fn TableHeader(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        thead {
            "data-slot": "table-header",
            class: merge("sh:[&_tr]:border-b", &class),
            ..attributes,
            {children}
        }
    }
}

/// The table's body rows.
#[component]
pub fn TableBody(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        tbody {
            "data-slot": "table-body",
            class: merge("sh:[&_tr:last-child]:border-0", &class),
            ..attributes,
            {children}
        }
    }
}

/// The table's footer rows, such as totals.
#[component]
pub fn TableFooter(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        tfoot {
            "data-slot": "table-footer",
            class: merge("sh:border-t sh:bg-muted/50 sh:font-medium sh:[&>tr]:last:border-b-0", &class),
            ..attributes,
            {children}
        }
    }
}

/// One table row; data-state=selected highlights it.
#[component]
pub fn TableRow(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        tr {
            "data-slot": "table-row",
            class: merge("sh:border-b sh:transition-colors sh:hover:bg-muted/50 sh:has-aria-expanded:bg-muted/50 sh:data-[state=selected]:bg-muted", &class),
            ..attributes,
            {children}
        }
    }
}

/// A column heading cell.
#[component]
pub fn TableHead(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        th {
            "data-slot": "table-head",
            class: merge("sh:h-10 sh:px-2 sh:text-left sh:align-middle sh:font-medium sh:whitespace-nowrap sh:text-foreground sh:[&:has([role=checkbox])]:pr-0 sh:[&>[role=checkbox]]:translate-y-[2px]", &class),
            ..attributes,
            {children}
        }
    }
}

/// A body cell.
#[component]
pub fn TableCell(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        td {
            "data-slot": "table-cell",
            class: merge("sh:p-2 sh:align-middle sh:whitespace-nowrap sh:[&:has([role=checkbox])]:pr-0 sh:[&>[role=checkbox]]:translate-y-[2px]", &class),
            ..attributes,
            {children}
        }
    }
}

/// The table's caption, under it.
#[component]
pub fn TableCaption(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        caption {
            "data-slot": "table-caption",
            class: merge("sh:mt-4 sh:text-sm sh:text-muted-foreground", &class),
            ..attributes,
            {children}
        }
    }
}
