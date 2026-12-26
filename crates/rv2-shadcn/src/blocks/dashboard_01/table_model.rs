//! The data table's model for shadcn's `dashboard-01` block, in place of
//! `@tanstack/react-table` and `@dnd-kit`: sorting, row selection, paging,
//! column visibility and row reordering, all pure so they are tested alone.

use std::collections::BTreeSet;

/// Sort direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDir {
    Asc,
    Desc,
}

/// One row of the outline table.
#[derive(Clone, Debug, PartialEq)]
pub struct DocRow {
    pub id: u32,
    pub header: String,
    pub kind: String,
    pub status: String,
    pub target: String,
    pub limit: String,
    pub reviewer: String,
}

/// The columns a viewer may hide.
pub const HIDEABLE: [&str; 5] = ["type", "status", "target", "limit", "reviewer"];

/// The table's state: row order, selection, sort, page and hidden columns.
#[derive(Clone, Debug, PartialEq)]
pub struct TableModel {
    pub rows: Vec<DocRow>,
    pub selected: BTreeSet<u32>,
    pub sort: Option<(String, SortDir)>,
    pub page: usize,
    pub page_size: usize,
    pub hidden: BTreeSet<String>,
}

impl TableModel {
    pub fn new(rows: Vec<DocRow>, page_size: usize) -> Self {
        Self {
            rows,
            selected: BTreeSet::new(),
            sort: None,
            page: 0,
            page_size: page_size.max(1),
            hidden: BTreeSet::new(),
        }
    }

    fn key(row: &DocRow, column: &str) -> String {
        match column {
            "header" => row.header.clone(),
            "type" => row.kind.clone(),
            "status" => row.status.clone(),
            "target" => format!("{:>12}", row.target),
            "limit" => format!("{:>12}", row.limit),
            "reviewer" => row.reviewer.clone(),
            _ => format!("{:>12}", row.id),
        }
    }

    /// The rows in display order: the manual order, sorted when a sort is set.
    pub fn ordered(&self) -> Vec<&DocRow> {
        let mut rows: Vec<&DocRow> = self.rows.iter().collect();
        if let Some((column, dir)) = &self.sort {
            rows.sort_by(|a, b| {
                let order = Self::key(a, column).cmp(&Self::key(b, column));
                if *dir == SortDir::Asc {
                    order
                } else {
                    order.reverse()
                }
            });
        }
        rows
    }

    /// The rows of the current page.
    pub fn page_rows(&self) -> Vec<&DocRow> {
        self.ordered()
            .into_iter()
            .skip(self.page * self.page_size)
            .take(self.page_size)
            .collect()
    }

    pub fn page_count(&self) -> usize {
        self.rows.len().div_ceil(self.page_size).max(1)
    }

    pub fn can_previous(&self) -> bool {
        self.page > 0
    }

    pub fn can_next(&self) -> bool {
        self.page + 1 < self.page_count()
    }

    pub fn set_page(&mut self, page: usize) {
        self.page = page.min(self.page_count() - 1);
    }

    pub fn set_page_size(&mut self, size: usize) {
        self.page_size = size.max(1);
        self.set_page(self.page);
    }

    /// Cycles a column's sort: ascending, descending, off.
    pub fn toggle_sort(&mut self, column: &str) {
        self.sort = match &self.sort {
            Some((current, SortDir::Asc)) if current == column => {
                Some((column.to_string(), SortDir::Desc))
            }
            Some((current, SortDir::Desc)) if current == column => None,
            _ => Some((column.to_string(), SortDir::Asc)),
        };
    }

    pub fn toggle_row(&mut self, id: u32) {
        if !self.selected.remove(&id) {
            self.selected.insert(id);
        }
    }

    /// Whether every row of the current page is selected.
    pub fn page_all_selected(&self) -> bool {
        let page = self.page_rows();
        !page.is_empty() && page.iter().all(|row| self.selected.contains(&row.id))
    }

    /// Whether some, but not all, rows of the current page are selected.
    pub fn page_some_selected(&self) -> bool {
        let page = self.page_rows();
        page.iter().any(|row| self.selected.contains(&row.id)) && !self.page_all_selected()
    }

    /// Selects every row of the page, or clears them when all were selected.
    pub fn toggle_page(&mut self) {
        let ids: Vec<u32> = self.page_rows().iter().map(|row| row.id).collect();
        if self.page_all_selected() {
            for id in ids {
                self.selected.remove(&id);
            }
        } else {
            self.selected.extend(ids);
        }
    }

    pub fn toggle_column(&mut self, column: &str) {
        if !self.hidden.remove(column) {
            self.hidden.insert(column.to_string());
        }
    }

    pub fn is_visible(&self, column: &str) -> bool {
        !self.hidden.contains(column)
    }

    /// Moves row `id` by `delta` places in the manual order (drag or keyboard).
    pub fn move_row(&mut self, id: u32, delta: isize) {
        let Some(from) = self.rows.iter().position(|row| row.id == id) else {
            return;
        };
        let to = (from as isize + delta).clamp(0, self.rows.len() as isize - 1) as usize;
        let row = self.rows.remove(from);
        self.rows.insert(to, row);
    }

    /// Moves row `id` to where row `over` is, as a drop does.
    pub fn move_row_to(&mut self, id: u32, over: u32) {
        let (Some(from), Some(to)) = (
            self.rows.iter().position(|row| row.id == id),
            self.rows.iter().position(|row| row.id == over),
        ) else {
            return;
        };
        let row = self.rows.remove(from);
        self.rows.insert(to, row);
    }
}

/// The keyboard reorder for a focused drag handle: Alt+ArrowUp/ArrowDown (or
/// ArrowUp/ArrowDown while picked up) move one place; `None` for other keys.
pub fn reorder_key(key: &str) -> Option<isize> {
    match key {
        "ArrowUp" => Some(-1),
        "ArrowDown" => Some(1),
        _ => None,
    }
}
