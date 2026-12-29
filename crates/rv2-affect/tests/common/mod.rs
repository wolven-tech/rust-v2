//! The SSR helper every test file here shares.

use dioxus::prelude::*;

/// Renders a component to HTML without a browser.
pub fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

/// A mounted component whose listeners a test can send events to.
pub struct Mounted {
    pub dom: VirtualDom,
    listeners: Vec<(String, dioxus::dioxus_core::ElementId)>,
}

impl Mounted {
    pub fn new(app: fn() -> Element) -> Self {
        dioxus::html::set_event_converter(Box::new(dioxus::html::SerializedHtmlEventConverter));
        let mut dom = VirtualDom::new(app);
        let edits = dom.rebuild_to_vec().edits;
        let mut mounted = Self {
            dom,
            listeners: Vec::new(),
        };
        mounted.record(edits);
        mounted
    }

    fn record(&mut self, edits: Vec<dioxus::dioxus_core::Mutation>) {
        for edit in edits {
            if let dioxus::dioxus_core::Mutation::NewEventListener { name, id } = edit {
                self.listeners.push((name, id));
            }
        }
    }

    /// Applies the renders that pending state changes cause, without running spawned tasks.
    pub fn render(&mut self) {
        let edits = self.dom.render_immediate_to_vec().edits;
        self.record(edits);
    }

    /// Runs effects and tasks and applies the renders they cause.
    pub fn settle(&mut self) {
        for _ in 0..10 {
            self.dom.process_events();
            self.render();
        }
    }

    /// Sends `name` to the `nth` element that registered a listener for it.
    pub fn send(&mut self, name: &str, nth: usize, data: std::rc::Rc<dyn std::any::Any>) {
        let id = self
            .listeners
            .iter()
            .filter(|(n, _)| n == name)
            .map(|(_, id)| *id)
            .nth(nth)
            .unwrap_or_else(|| panic!("no listener number {nth} for {name}"));
        self.dom
            .runtime()
            .handle_event(name, Event::new(data, true), id);
    }

    pub fn html(&self) -> String {
        dioxus_ssr::render(&self.dom)
    }
}

pub fn key_data(key: Key) -> std::rc::Rc<dyn std::any::Any> {
    use dioxus::html::{Code, Location, Modifiers, PlatformEventData, SerializedKeyboardData};
    let data = SerializedKeyboardData::new(
        key,
        Code::Unidentified,
        Location::Standard,
        false,
        Modifiers::empty(),
        false,
    );
    std::rc::Rc::new(PlatformEventData::new(Box::new(data)))
}

pub fn focus_data() -> std::rc::Rc<dyn std::any::Any> {
    use dioxus::html::{PlatformEventData, SerializedFocusData};
    std::rc::Rc::new(PlatformEventData::new(Box::new(
        SerializedFocusData::default(),
    )))
}

pub fn mouse_data() -> std::rc::Rc<dyn std::any::Any> {
    use dioxus::html::{PlatformEventData, SerializedMouseData};
    std::rc::Rc::new(PlatformEventData::new(Box::new(
        SerializedMouseData::default(),
    )))
}
