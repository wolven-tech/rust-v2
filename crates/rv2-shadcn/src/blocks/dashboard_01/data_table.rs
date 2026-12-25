//! The documents table of shadcn's `dashboard-01` block, on
//! [`super::table_model`]: sortable headers, row selection with a select-all
//! checkbox, column visibility, paging, and rows reordered by dragging their
//! handle or by ArrowUp/ArrowDown on it.

use dioxus::prelude::*;

use super::table_model::{DocRow, HIDEABLE, SortDir, TableModel, reorder_key};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::checkbox::{Checkbox, CheckedState};
use crate::components::drawer::{
    Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerDirection, DrawerFooter,
    DrawerHeader, DrawerTitle, DrawerTrigger,
};
use crate::components::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuSeparator, DropdownMenuTrigger, MenuItemVariant,
};
use crate::components::input::Input;
use crate::components::label::Label;
use crate::components::select::{
    Select, SelectContent, SelectItem, SelectSize, SelectTrigger, SelectValue,
};
use crate::components::sonner::{ToastKind, toast_loading, toast_update};
use crate::components::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
use crate::components::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use crate::icons::{
    IconChevronDown, IconChevronLeft, IconChevronRight, IconChevronsLeft, IconChevronsRight,
    IconCircleCheckFilled, IconDotsVertical, IconGripVertical, IconLayoutColumns, IconLoader,
    IconPlus,
};

fn save(header: &str) {
    let id = toast_loading(format!("Saving {header}"));
    toast_update(id, ToastKind::Success, "Done");
}

#[component]
fn SortHead(
    label: &'static str,
    column: &'static str,
    model: Signal<TableModel>,
    #[props(default)] right: bool,
) -> Element {
    let mut model = model;
    let sort = model.read().sort.clone();
    let aria = match &sort {
        Some((current, SortDir::Asc)) if current == column => "ascending",
        Some((current, SortDir::Desc)) if current == column => "descending",
        _ => "none",
    };
    rsx! {
        TableHead { aria_sort: aria,
            button {
                r#type: "button",
                class: if right { "sh:w-full sh:text-right sh:font-medium" } else { "sh:font-medium" },
                onclick: move |_| model.write().toggle_sort(column),
                "{label}"
            }
        }
    }
}

/// The section viewer: the header text opens a drawer with the row's fields.
#[component]
fn CellViewer(row: DocRow) -> Element {
    rsx! {
        Drawer {
            DrawerTrigger { class: "sh:w-fit sh:px-0 sh:text-left sh:text-foreground sh:underline-offset-4 sh:hover:underline", "{row.header}" }
            DrawerContent { direction: DrawerDirection::Right,
                DrawerHeader { class: "sh:gap-1",
                    DrawerTitle { "{row.header}" }
                    DrawerDescription { "Showing total visitors for the last 6 months" }
                }
                div { class: "sh:flex sh:flex-col sh:gap-4 sh:overflow-y-auto sh:px-4 sh:text-sm",
                    div { class: "sh:flex sh:flex-col sh:gap-3",
                        Label { html_for: "{row.id}-viewer-header", "Header" }
                        Input { id: "{row.id}-viewer-header", name: "header", value: row.header.clone() }
                    }
                    div { class: "sh:grid sh:grid-cols-2 sh:gap-4",
                        div { class: "sh:flex sh:flex-col sh:gap-3", Label { "Type" } span { "{row.kind}" } }
                        div { class: "sh:flex sh:flex-col sh:gap-3", Label { "Status" } span { "{row.status}" } }
                        div { class: "sh:flex sh:flex-col sh:gap-3", Label { "Target" } span { "{row.target}" } }
                        div { class: "sh:flex sh:flex-col sh:gap-3", Label { "Limit" } span { "{row.limit}" } }
                    }
                    div { class: "sh:flex sh:flex-col sh:gap-3", Label { "Reviewer" } span { "{row.reviewer}" } }
                }
                DrawerFooter {
                    Button { "Submit" }
                    DrawerClose { class: "sh:inline-flex sh:h-9 sh:items-center sh:justify-center sh:rounded-md sh:border sh:px-4 sh:text-sm", "Done" }
                }
            }
        }
    }
}

#[component]
fn Row(row: DocRow, model: Signal<TableModel>, dragging: Signal<Option<u32>>) -> Element {
    let mut model = model;
    let mut dragging = dragging;
    let visible = |column: &str| model.read().is_visible(column);
    let selected = model.read().selected.contains(&row.id);
    let id = row.id;
    let is_dragging = dragging() == Some(id);
    let (target_header, limit_header) = (row.header.clone(), row.header.clone());
    rsx! {
        tr {
            "data-slot": "table-row",
            "data-state": selected.then_some("selected"),
            "data-dragging": is_dragging,
            class: "sh:relative sh:z-0 sh:border-b sh:transition-colors sh:hover:bg-muted/50 sh:data-[state=selected]:bg-muted sh:data-[dragging=true]:z-10 sh:data-[dragging=true]:opacity-80",
            onpointerenter: move |_| {
                if let Some(from) = dragging()
                    && from != id
                {
                    model.write().move_row_to(from, id);
                }
            },
            TableCell {
                button {
                    r#type: "button",
                    "aria-label": "Drag to reorder",
                    "aria-roledescription": "sortable",
                    class: "sh:inline-flex sh:size-7 sh:cursor-grab sh:items-center sh:justify-center sh:rounded-md sh:text-muted-foreground sh:hover:bg-transparent",
                    onpointerdown: move |_| dragging.set(Some(id)),
                    onpointerup: move |_| dragging.set(None),
                    onkeydown: move |event: KeyboardEvent| {
                        if let Some(delta) = reorder_key(&event.key().to_string()) {
                            event.prevent_default();
                            model.write().move_row(id, delta);
                        }
                    },
                    IconGripVertical { class: "sh:size-3 sh:text-muted-foreground" }
                    span { class: "sh:sr-only", "Drag to reorder" }
                }
            }
            TableCell {
                div { class: "sh:flex sh:items-center sh:justify-center",
                    Checkbox {
                        checked: Some(CheckedState::from(selected)),
                        on_checked_change: move |_| model.write().toggle_row(id),
                        aria_label: "Select row",
                    }
                }
            }
            TableCell { CellViewer { row: row.clone() } }
            if visible("type") {
                TableCell {
                    div { class: "sh:w-32",
                        Badge { variant: BadgeVariant::Outline, class: "sh:px-1.5 sh:text-muted-foreground", "{row.kind}" }
                    }
                }
            }
            if visible("status") {
                TableCell {
                    Badge { variant: BadgeVariant::Outline, class: "sh:px-1.5 sh:text-muted-foreground",
                        if row.status == "Done" {
                            IconCircleCheckFilled { class: "sh:fill-success" }
                        } else {
                            IconLoader {}
                        }
                        "{row.status}"
                    }
                }
            }
            if visible("target") {
                TableCell {
                    form { onsubmit: move |event: FormEvent| { event.prevent_default(); save(&target_header); },
                        Label { html_for: "{row.id}-target", class: "sh:sr-only", "Target" }
                        Input {
                            id: "{row.id}-target",
                            name: "target",
                            value: row.target.clone(),
                            class: "sh:h-8 sh:w-16 sh:border-transparent sh:bg-transparent sh:text-right sh:shadow-none sh:hover:bg-input/30 sh:focus-visible:border sh:focus-visible:bg-background sh:dark:bg-transparent sh:dark:hover:bg-input/30 sh:dark:focus-visible:bg-input/30",
                        }
                    }
                }
            }
            if visible("limit") {
                TableCell {
                    form { onsubmit: move |event: FormEvent| { event.prevent_default(); save(&limit_header); },
                        Label { html_for: "{row.id}-limit", class: "sh:sr-only", "Limit" }
                        Input {
                            id: "{row.id}-limit",
                            name: "limit",
                            value: row.limit.clone(),
                            class: "sh:h-8 sh:w-16 sh:border-transparent sh:bg-transparent sh:text-right sh:shadow-none sh:hover:bg-input/30 sh:focus-visible:border sh:focus-visible:bg-background sh:dark:bg-transparent sh:dark:hover:bg-input/30 sh:dark:focus-visible:bg-input/30",
                        }
                    }
                }
            }
            if visible("reviewer") {
                TableCell {
                    if row.reviewer != "Assign reviewer" {
                        "{row.reviewer}"
                    } else {
                        Label { html_for: "{row.id}-reviewer", class: "sh:sr-only", "Reviewer" }
                        Select {
                            SelectTrigger { id: "{row.id}-reviewer", size: SelectSize::Sm, class: "sh:w-38 sh:**:data-[slot=select-value]:block sh:**:data-[slot=select-value]:truncate",
                                SelectValue { placeholder: "Assign reviewer" }
                            }
                            SelectContent { align: Align::End,
                                SelectItem { value: "Eddie Lake", "Eddie Lake" }
                                SelectItem { value: "Jamik Tashpulatov", "Jamik Tashpulatov" }
                            }
                        }
                    }
                }
            }
            TableCell {
                DropdownMenu {
                    DropdownMenuTrigger { as_child: true,
                        Button { variant: ButtonVariant::Ghost, size: ButtonSize::Icon, class: "sh:flex sh:size-8 sh:text-muted-foreground sh:data-[state=open]:bg-muted",
                            IconDotsVertical {}
                            span { class: "sh:sr-only", "Open menu" }
                        }
                    }
                    DropdownMenuContent { align: Align::End, class: "sh:w-32",
                        DropdownMenuItem { "Edit" }
                        DropdownMenuItem { "Make a copy" }
                        DropdownMenuItem { "Favorite" }
                        DropdownMenuSeparator {}
                        DropdownMenuItem { variant: MenuItemVariant::Destructive, "Delete" }
                    }
                }
            }
        }
    }
}

/// The documents table with its view tabs, column menu and pager.
#[component]
pub fn DataTable(rows: Vec<DocRow>) -> Element {
    let mut model = use_signal(|| TableModel::new(rows, 10));
    let dragging = use_signal(|| None::<u32>);
    let view = model.read();
    let page_rows: Vec<DocRow> = view.page_rows().into_iter().cloned().collect();
    let all = view.page_all_selected();
    let some = view.page_some_selected();
    let selected = view.selected.len();
    let total = view.rows.len();
    let page = view.page + 1;
    let pages = view.page_count();
    let (can_previous, can_next) = (view.can_previous(), view.can_next());
    let page_size = view.page_size;
    let visibility: Vec<(&'static str, bool)> = HIDEABLE
        .iter()
        .map(|column| (*column, view.is_visible(column)))
        .collect();
    drop(view);
    let select_all = if all {
        CheckedState::Checked
    } else if some {
        CheckedState::Indeterminate
    } else {
        CheckedState::Unchecked
    };
    rsx! {
        Tabs { default_value: "outline", class: "sh:w-full sh:flex-col sh:justify-start sh:gap-6",
            div { class: "sh:flex sh:items-center sh:justify-between sh:px-4 sh:lg:px-6",
                Label { html_for: "view-selector", class: "sh:sr-only", "View" }
                Select { default_value: "outline",
                    SelectTrigger { id: "view-selector", size: SelectSize::Sm, class: "sh:flex sh:w-fit sh:@4xl/main:hidden",
                        SelectValue { placeholder: "Select a view" }
                    }
                    SelectContent {
                        SelectItem { value: "outline", text_value: "Outline", "Outline" }
                        SelectItem { value: "past-performance", text_value: "Past Performance", "Past Performance" }
                        SelectItem { value: "key-personnel", text_value: "Key Personnel", "Key Personnel" }
                        SelectItem { value: "focus-documents", text_value: "Focus Documents", "Focus Documents" }
                    }
                }
                TabsList { class: "sh:hidden sh:**:data-[slot=badge]:size-5 sh:**:data-[slot=badge]:rounded-full sh:**:data-[slot=badge]:bg-muted-foreground/30 sh:**:data-[slot=badge]:px-1 sh:@4xl/main:flex",
                    TabsTrigger { value: "outline", "Outline" }
                    TabsTrigger { value: "past-performance", "Past Performance " Badge { variant: BadgeVariant::Secondary, "3" } }
                    TabsTrigger { value: "key-personnel", "Key Personnel " Badge { variant: BadgeVariant::Secondary, "2" } }
                    TabsTrigger { value: "focus-documents", "Focus Documents" }
                }
                div { class: "sh:flex sh:items-center sh:gap-2",
                    DropdownMenu {
                        DropdownMenuTrigger { as_child: true,
                            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm,
                                IconLayoutColumns {}
                                span { class: "sh:hidden sh:lg:inline", "Customize Columns" }
                                span { class: "sh:lg:hidden", "Columns" }
                                IconChevronDown {}
                            }
                        }
                        DropdownMenuContent { align: Align::End, class: "sh:w-56",
                            for (column , on) in visibility.clone() {
                                DropdownMenuCheckboxItem {
                                    key: "{column}",
                                    class: "sh:capitalize",
                                    checked: on,
                                    on_checked_change: move |_| model.write().toggle_column(column),
                                    "{column}"
                                }
                            }
                        }
                    }
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm,
                        IconPlus {}
                        span { class: "sh:hidden sh:lg:inline", "Add Section" }
                    }
                }
            }
            TabsContent { value: "outline", class: "sh:relative sh:flex sh:flex-col sh:gap-4 sh:overflow-auto sh:px-4 sh:lg:px-6",
                div { class: "sh:overflow-hidden sh:rounded-lg sh:border",
                    Table {
                        TableHeader { class: "sh:sticky sh:top-0 sh:z-10 sh:bg-muted",
                            TableRow {
                                TableHead {}
                                TableHead {
                                    div { class: "sh:flex sh:items-center sh:justify-center",
                                        Checkbox {
                                            checked: Some(select_all),
                                            on_checked_change: move |_| model.write().toggle_page(),
                                            aria_label: "Select all",
                                        }
                                    }
                                }
                                SortHead { label: "Header", column: "header", model }
                                for (column , on) in visibility {
                                    if on {
                                        match column {
                                            "type" => rsx! { SortHead { label: "Section Type", column, model } },
                                            "status" => rsx! { SortHead { label: "Status", column, model } },
                                            "target" => rsx! { SortHead { label: "Target", column, model, right: true } },
                                            "limit" => rsx! { SortHead { label: "Limit", column, model, right: true } },
                                            _ => rsx! { SortHead { label: "Reviewer", column, model } },
                                        }
                                    }
                                }
                                TableHead {}
                            }
                        }
                        TableBody { class: "sh:**:data-[slot=table-cell]:first:w-8",
                            if page_rows.is_empty() {
                                TableRow { TableCell { class: "sh:h-24 sh:text-center", "No results." } }
                            }
                            for row in page_rows {
                                Row { key: "{row.id}", row: row.clone(), model, dragging }
                            }
                        }
                    }
                }
                div { class: "sh:flex sh:items-center sh:justify-between sh:px-4",
                    div { class: "sh:hidden sh:flex-1 sh:text-sm sh:text-muted-foreground sh:lg:flex", "{selected} of {total} row(s) selected." }
                    div { class: "sh:flex sh:w-full sh:items-center sh:gap-8 sh:lg:w-fit",
                        div { class: "sh:hidden sh:items-center sh:gap-2 sh:lg:flex",
                            Label { html_for: "rows-per-page", class: "sh:text-sm sh:font-medium", "Rows per page" }
                            Select {
                                value: Some(page_size.to_string()),
                                on_value_change: move |value: String| model.write().set_page_size(value.parse().unwrap_or(10)),
                                SelectTrigger { id: "rows-per-page", size: SelectSize::Sm, class: "sh:w-20", SelectValue {} }
                                SelectContent {
                                    for size in [10, 20, 30, 40, 50] {
                                        SelectItem { key: "{size}", value: "{size}", "{size}" }
                                    }
                                }
                            }
                        }
                        div { class: "sh:flex sh:w-fit sh:items-center sh:justify-center sh:text-sm sh:font-medium", "Page {page} of {pages}" }
                        div { class: "sh:ml-auto sh:flex sh:items-center sh:gap-2 sh:lg:ml-0",
                            Button { variant: ButtonVariant::Outline, class: "sh:hidden sh:h-8 sh:w-8 sh:p-0 sh:lg:flex", disabled: !can_previous, onclick: move |_| model.write().set_page(0),
                                span { class: "sh:sr-only", "Go to first page" }
                                IconChevronsLeft {}
                            }
                            Button { variant: ButtonVariant::Outline, size: ButtonSize::Icon, class: "sh:size-8", disabled: !can_previous, onclick: move |_| { let at = model.read().page; model.write().set_page(at.saturating_sub(1)); },
                                span { class: "sh:sr-only", "Go to previous page" }
                                IconChevronLeft {}
                            }
                            Button { variant: ButtonVariant::Outline, size: ButtonSize::Icon, class: "sh:size-8", disabled: !can_next, onclick: move |_| { let at = model.read().page; model.write().set_page(at + 1); },
                                span { class: "sh:sr-only", "Go to next page" }
                                IconChevronRight {}
                            }
                            Button { variant: ButtonVariant::Outline, class: "sh:hidden sh:size-8 sh:lg:flex", size: ButtonSize::Icon, disabled: !can_next, onclick: move |_| { let last = model.read().page_count() - 1; model.write().set_page(last); },
                                span { class: "sh:sr-only", "Go to last page" }
                                IconChevronsRight {}
                            }
                        }
                    }
                }
            }
            TabsContent { value: "past-performance", class: "sh:flex sh:flex-col sh:px-4 sh:lg:px-6",
                div { class: "sh:aspect-video sh:w-full sh:flex-1 sh:rounded-lg sh:border sh:border-dashed" }
            }
            TabsContent { value: "key-personnel", class: "sh:flex sh:flex-col sh:px-4 sh:lg:px-6",
                div { class: "sh:aspect-video sh:w-full sh:flex-1 sh:rounded-lg sh:border sh:border-dashed" }
            }
            TabsContent { value: "focus-documents", class: "sh:flex sh:flex-col sh:px-4 sh:lg:px-6",
                div { class: "sh:aspect-video sh:w-full sh:flex-1 sh:rounded-lg sh:border sh:border-dashed" }
            }
        }
    }
}
