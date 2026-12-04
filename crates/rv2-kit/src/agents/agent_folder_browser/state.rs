use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Pick {
    pub(super) id: String,
    pub(super) file: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Menu {
    pub(super) id: String,
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) active: usize,
}

/// An icon moved off its default grid cell, keyed by folder path.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Placed {
    pub(super) folder: Vec<String>,
    pub(super) id: String,
    pub(super) x: f64,
    pub(super) y: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Drag {
    pub(super) id: String,
    pub(super) sx: f64,
    pub(super) sy: f64,
    pub(super) ox: f64,
    pub(super) oy: f64,
    pub(super) touch: bool,
    pub(super) draggable: bool,
    pub(super) moved: bool,
    pub(super) token: usize,
}

/// A visible child. List view nests the children of expanded folders under them.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Row {
    pub(super) id: String,
    pub(super) depth: usize,
    pub(super) parent: Option<String>,
    pub(super) entry: FinderEntry,
    pub(super) open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Bar {
    Hidden,
    Shimmer,
    Value(u32),
}

/// Everything one rendered item needs, computed before the rsx.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct View {
    pub(super) id: String,
    pub(super) dom: String,
    pub(super) name: String,
    pub(super) label: String,
    pub(super) file: bool,
    pub(super) tag: Option<&'static str>,
    pub(super) status_text: String,
    pub(super) model: String,
    pub(super) tokens: String,
    pub(super) size: String,
    pub(super) bar: Bar,
    pub(super) depth: usize,
    pub(super) open: bool,
    pub(super) expandable: bool,
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) selected: bool,
    pub(super) focused: bool,
    pub(super) logo: Option<String>,
}

/// The signals and callbacks the handlers share. Every field is `Copy`.
#[derive(Clone, Copy)]
pub(super) struct Ui {
    pub(super) uid: usize,
    pub(super) path: Signal<Vec<String>>,
    pub(super) back: Signal<Vec<Vec<String>>>,
    pub(super) forward: Signal<Vec<Vec<String>>>,
    pub(super) selected: Signal<Option<Pick>>,
    pub(super) quick: Signal<Option<String>>,
    pub(super) menu: Signal<Option<Menu>>,
    pub(super) focus: Signal<Option<String>>,
    pub(super) expanded: Signal<Vec<String>>,
    pub(super) view: Signal<FinderView>,
    pub(super) query: Signal<String>,
    pub(super) arranged: Signal<Vec<Placed>>,
    pub(super) drag: Signal<Option<Drag>>,
    pub(super) mounted: Signal<Vec<(String, MountedEvent)>>,
    pub(super) on_open: Option<EventHandler<FinderAgent>>,
    pub(super) on_open_file: Option<EventHandler<(FinderFile, FinderAgent)>>,
    pub(super) on_select: Option<EventHandler<(Option<FinderAgent>, Option<FinderFile>)>>,
    pub(super) on_action: Option<EventHandler<(FinderAction, FinderAgent, Option<FinderFile>)>>,
    pub(super) on_arrange: Option<EventHandler<(Vec<ItemPosition>, Option<FinderAgent>)>>,
}

impl Ui {
    pub(super) fn dom(self, id: &str) -> String {
        item_dom(self.uid, id)
    }

    pub(super) fn set_view(mut self, view: FinderView) {
        self.view.set(view);
    }

    pub(super) fn set_query(mut self, text: String) {
        self.query.set(text);
    }

    pub(super) fn close_menu(mut self) {
        self.menu.set(None);
    }

    pub(super) fn focus_row(mut self, id: &str) {
        self.focus.set(Some(id.to_string()));
        focus_id(&self.dom(id));
    }

    pub(super) fn remember(mut self, id: String, el: MountedEvent) {
        let mut list = self.mounted.write();
        list.retain(|(k, _)| *k != id);
        list.push((id, el));
    }

    pub(super) fn toggle_expand(mut self, id: &str) {
        let mut open = (self.expanded)();
        match open.iter().position(|k| k == id) {
            Some(at) => {
                open.remove(at);
            }
            None => open.push(id.to_string()),
        }
        self.expanded.set(open);
    }

    /// Sets the selection and reports it.
    pub(super) fn select(mut self, top: &[FinderEntry], pick: Option<Pick>) {
        if let Some(p) = &pick {
            self.focus.set(Some(p.id.clone()));
        }
        self.selected.set(pick);
        self.report_select(top);
    }

    pub(super) fn report_select(self, top: &[FinderEntry]) {
        let Some(handler) = self.on_select else {
            return;
        };
        let path = (self.path)();
        match (self.selected)().and_then(|p| find_entry(top, &path, &p.id)) {
            Some(FinderEntry::Agent(agent)) => handler.call((Some(agent), None)),
            Some(FinderEntry::File(file)) => handler.call((folder_at(top, &path), Some(file))),
            None => handler.call((None, None)),
        }
    }

    pub(super) fn go(mut self, top: &[FinderEntry], to: Vec<String>) {
        let current = (self.path)();
        if current == to {
            return;
        }
        self.back.write().push(current);
        self.forward.set(Vec::new());
        self.enter(top, to);
    }

    /// Moves into `to` without touching history. The first child is selected.
    pub(super) fn enter(mut self, top: &[FinderEntry], to: Vec<String>) {
        let first = ordered(children_at(top, &to))
            .into_iter()
            .next()
            .map(|e| Pick {
                id: entry_id(&e).to_string(),
                file: matches!(e, FinderEntry::File(_)),
            });
        self.path.set(to);
        self.query.set(String::new());
        self.quick.set(None);
        self.menu.set(None);
        self.expanded.set(Vec::new());
        self.select(top, first);
    }

    pub(super) fn back(mut self, top: &[FinderEntry]) {
        let prev = self.back.write().pop();
        let Some(prev) = prev else {
            return;
        };
        let current = (self.path)();
        self.forward.write().push(current);
        self.enter(top, prev);
    }

    pub(super) fn forward(mut self, top: &[FinderEntry]) {
        let next = self.forward.write().pop();
        let Some(next) = next else {
            return;
        };
        let current = (self.path)();
        self.back.write().push(current);
        self.enter(top, next);
    }

    pub(super) fn up(self, top: &[FinderEntry]) {
        if let Some((_, parent)) = (self.path)().split_last() {
            self.go(top, parent.to_vec());
        }
    }

    pub(super) fn open_item(self, top: &[FinderEntry], id: &str) {
        let path = (self.path)();
        match find_entry(top, &path, id) {
            Some(FinderEntry::Agent(agent)) => {
                let mut next = path.clone();
                next.push(agent.id.clone());
                if let Some(handler) = self.on_open {
                    handler.call(agent);
                }
                self.go(top, next);
            }
            Some(FinderEntry::File(file)) => self.open_quick(top, file),
            None => {}
        }
    }

    pub(super) fn open_quick(mut self, top: &[FinderEntry], file: FinderFile) {
        let path = (self.path)();
        self.quick.set(Some(file.id.clone()));
        self.selected.set(Some(Pick {
            id: file.id.clone(),
            file: true,
        }));
        self.focus.set(Some(file.id.clone()));
        if let (Some(handler), Some(parent)) = (self.on_open_file, folder_at(top, &path)) {
            handler.call((file, parent));
        }
        self.report_select(top);
    }

    /// Closes Quick Look and returns focus to the file it showed.
    pub(super) fn close_quick(mut self) {
        let Some(id) = (self.quick)() else {
            return;
        };
        self.quick.set(None);
        focus_after_frame(&self.dom(&id));
    }

    pub(super) fn act(self, top: &[FinderEntry], action: FinderAction, id: &str) {
        let path = (self.path)();
        let Some(entry) = find_entry(top, &path, id) else {
            return;
        };
        match action {
            FinderAction::Open => self.open_item(top, id),
            FinderAction::QuickLook => {
                if let FinderEntry::File(file) = &entry {
                    self.open_quick(top, file.clone());
                }
            }
            FinderAction::Info => self.select(
                top,
                Some(Pick {
                    id: id.to_string(),
                    file: matches!(entry, FinderEntry::File(_)),
                }),
            ),
            _ => {}
        }
        let Some(handler) = self.on_action else {
            return;
        };
        match entry {
            FinderEntry::Agent(agent) => handler.call((action, agent, None)),
            FinderEntry::File(file) => {
                if let Some(parent) = folder_at(top, &path) {
                    handler.call((action, parent, Some(file)));
                }
            }
        }
    }

    pub(super) fn open_menu(mut self, id: &str, x: f64, y: f64) {
        self.menu.set(Some(Menu {
            id: id.to_string(),
            x,
            y,
            active: 0,
        }));
    }

    /// Keyboard open: under the focused item's top edge, as the platform places it.
    pub(super) fn open_menu_at_focus(self, id: &str) {
        let el = self
            .mounted
            .read()
            .iter()
            .find(|(k, _)| k == id)
            .map(|(_, m)| m.clone());
        let Some(el) = el else {
            return;
        };
        let mut menu = self.menu;
        let id = id.to_string();
        spawn(async move {
            if let Ok(rect) = el.get_client_rect().await {
                menu.set(Some(Menu {
                    id,
                    x: rect.origin.x + 12.0,
                    y: rect.origin.y + rect.size.height.min(26.0),
                    active: 0,
                }));
            }
        });
    }

    /// Pointer down on an item: selects it and starts a drag, or a touch hold.
    pub(super) fn press(
        mut self,
        top: &[FinderEntry],
        id: &str,
        client: (f64, f64),
        at: (f64, f64),
        draggable: bool,
        touch: bool,
    ) {
        let file = matches!(
            find_entry(top, &(self.path)(), id),
            Some(FinderEntry::File(_))
        );
        self.select(
            top,
            Some(Pick {
                id: id.to_string(),
                file,
            }),
        );
        let token = next_id();
        self.drag.set(Some(Drag {
            id: id.to_string(),
            sx: client.0,
            sy: client.1,
            ox: at.0,
            oy: at.1,
            touch,
            draggable,
            moved: false,
            token,
        }));
        if touch {
            let mut ui = self;
            let id = id.to_string();
            spawn(async move {
                sleep(HOLD_MS).await;
                let held = (ui.drag)().is_some_and(|d| d.token == token && !d.moved);
                if held {
                    ui.drag.set(None);
                    ui.open_menu(&id, client.0, client.1);
                }
            });
        }
    }

    pub(super) fn drag_move(mut self, client: (f64, f64)) {
        let Some(mut d) = (self.drag)() else {
            return;
        };
        let (dx, dy) = (client.0 - d.sx, client.1 - d.sy);
        let dist = dx.abs() + dy.abs();
        if d.touch {
            if dist > SLOP {
                self.drag.set(None);
            }
            return;
        }
        if !d.draggable || (!d.moved && dist < 3.0) {
            return;
        }
        d.moved = true;
        let path = (self.path)();
        self.set_position(&path, &d.id, (d.ox + dx).max(0.0), (d.oy + dy).max(0.0));
        self.drag.set(Some(d));
    }

    pub(super) fn set_position(mut self, path: &[String], id: &str, x: f64, y: f64) {
        let mut list = self.arranged.write();
        match list
            .iter_mut()
            .find(|p| p.folder.as_slice() == path && p.id == id)
        {
            Some(p) => {
                p.x = x;
                p.y = y;
            }
            None => list.push(Placed {
                folder: path.to_vec(),
                id: id.to_string(),
                x,
                y,
            }),
        }
    }

    /// Pointer up or leave. A moved icon reports the position of every item in the folder.
    pub(super) fn drag_end(mut self, top: &[FinderEntry], all: &[FinderEntry], cols: usize) {
        let Some(d) = (self.drag)() else {
            return;
        };
        self.drag.set(None);
        if !d.moved {
            return;
        }
        let Some(handler) = self.on_arrange else {
            return;
        };
        let path = (self.path)();
        let arranged = (self.arranged)();
        let positions: Vec<ItemPosition> = all
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let (x, y) = place(&arranged, &path, entry_id(e), i, cols);
                ItemPosition {
                    id: entry_id(e).to_string(),
                    x,
                    y,
                }
            })
            .collect();
        handler.call((positions, folder_at(top, &path)));
    }
}
