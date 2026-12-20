use rv2_a2ui::{ActionRequest, CATALOG_ID, ComponentDef as Def, ServerMessage, Surfaces, catalog};
use rv2_a2ui_dioxus::Edit;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const LIMIT: &str = "Keep this field within 128 bytes. Edit it again or reset.";
const RANGE: &str = "Enter a whole number from 1 to 999.";
const PENDING: &str = "—";

/// The component id of each example's one editable field.
pub const FIELD: &str = "field";

/// The picker's groups. Together they list every catalog component once.
pub const GROUPS: &[(&str, &[&str])] = &[
    ("Input", &["Button", "TextField", "UnitField"]),
    ("Reading", &["Heading", "Text", "Callout", "Stamp"]),
    ("Layout", &["Card", "Column", "Grid"]),
    ("Output", &["Meter", "StatStrip", "ResultPanel"]),
];

pub struct Preview {
    pub id: String,
    pub generation: u64,
    pub spec: &'static catalog::ComponentSpec,
    pub opening: String,
    pub action: Option<String>,
    pub response: Option<String>,
    pub error: Option<&'static str>,
}

fn nodes(name: &str) -> Vec<Def> {
    let root = Def::new("root", name);
    let text = |id: &str, value: &str| Def::new(id, "Text").prop("text", value);
    let quantity = || {
        Def::new(FIELD, "UnitField")
            .prop("label", "Print quantity")
            .prop("suffix", "copies")
            .bind("value", "/copies")
    };
    let column = Def::new("root", "Column");
    match name {
        "Button" | "ResultPanel" => vec![
            column.children([FIELD, "go", "result"]),
            quantity(),
            Def::new("go", "Button")
                .prop("label", "Calculate sheets")
                .prop("action", json!({"event":{"name":"calculate", "context":{"copies":{"path":"/copies"}}}})),
            Def::new("result", "ResultPanel")
                .prop("label", "Sheets")
                .prop("context", "2 per copy")
                .bind("value", "/answer")
        ],
        "TextField" => vec![
            column.children([FIELD, "echo"]),
            Def::new(FIELD, name)
                .prop("label", "Job title")
                .bind("value", "/title"),
            Def::new("echo", "Heading")
                .prop("level", 3)
                .prop("size", "card")
                .bind("text", "/title"),
        ],
        "UnitField" => vec![
            column.children([FIELD, "echo"]),
            quantity(),
            Def::new("echo", "Text")
                .bind("text", "/copies"),
        ],
        "Heading" => vec![
            root.prop("level", 3)
                .bind("text", "/title"),
        ],
        "Text" => vec![
            root.prop("text", "Fold each sheet along the grain. Leave a 3 mm bleed around the cover so the ink runs to the trimmed edge."),
        ],
        "Stamp" => vec![
            root.prop("text", "Proof approved")
                .prop("verdict", "clear"),
        ],
        "Callout" => vec![
            root.prop("title", "Paper running low")
                .prop("verdict", "caution")
                .prop("text", "Only 16 sheets remain. Load 4 more to finish the run."),
        ],
        "Card" => vec![
            root.children(["paper", "count"]),
            text("paper", "Uncoated ivory · 120 gsm"),
            text("count", "20 sheets"),
        ],
        "Column" => vec![
            root.children(["load", "proof", "fold"]),
            text("load", "1. Load the paper"),
            text("proof", "2. Check the proof"),
            text("fold", "3. Fold the sheets"),
        ],
        "Grid" => vec![
            root.prop("columns", 2).children(["cover", "inside"]),
            Def::new("cover", "Card").children(["stock"]),
            text("stock", "Cover · 240 gsm"),
            Def::new("inside", "Card").children(["pages"]),
            text("pages", "Pages · 120 gsm"),
        ],
        "Meter" => vec![
            root.prop("label", "Paper used")
                .prop("value", 20)
                .prop("max", 50)
                .prop("readout", "20 of 50 sheets"),
        ],
        "StatStrip" => vec![
            root.prop("stats", json!([{"label":"Copies", "value":"10"},{"label":"Sheets", "value":"20"}])),
        ],
        _ => vec![]
    }
}

pub fn validate(name: &str, id: &str, nodes: Vec<Def>) -> Result<(String, Surfaces), &'static str> {
    let selected: BTreeSet<_> = nodes
        .iter()
        .filter(|n| n.component == name)
        .map(|n| n.id.clone())
        .collect();
    let count = nodes.len();
    let messages = [
        ServerMessage::create_surface(id, CATALOG_ID),
        ServerMessage::update_data_model(
            id,
            "/",
            json!({"copies":"10","answer":PENDING,"title":"Botanical field notes"}),
        ),
        ServerMessage::update_components(id, nodes),
    ];
    let mut store = Surfaces::new();
    store
        .apply_all(&messages)
        .map_err(|_| "Invalid opening messages")?;
    let surface = store.get(id).ok_or("Missing surface")?;
    let mut seen = BTreeSet::new();
    let mut todo = vec!["root"];
    while let Some(id) = todo.pop() {
        if !seen.insert(id) {
            return Err("Repeated node");
        }
        todo.extend(
            surface
                .node(id)
                .ok_or("Missing node")?
                .children()
                .iter()
                .map(String::as_str),
        );
    }
    if selected.is_empty() || seen.len() != count {
        return Err("Incomplete example");
    }
    let lines = messages
        .iter()
        .map(serde_json::to_string)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| "Cannot encode messages")?;
    Ok((lines.join("\n"), store))
}

impl Preview {
    pub fn open(name: &str, generation: u64) -> Result<(Self, Surfaces), &'static str> {
        let spec = catalog::spec(name).ok_or("Unknown component")?;
        let id = format!("print-{generation}");
        let (opening, store) = validate(name, &id, nodes(name))?;
        Ok((
            Self {
                id,
                generation,
                spec,
                opening,
                action: None,
                response: None,
                error: None,
            },
            store,
        ))
    }

    /// A refused paste leaves the model unchanged. The browser has already
    /// changed the input, so the host needs the accepted draft to restore it.
    pub fn edit(&mut self, store: &mut Surfaces, edit: &Edit) -> Option<String> {
        let path = match self.spec.name {
            "Button" | "ResultPanel" | "UnitField" => "/copies",
            "TextField" => "/title",
            _ => return None,
        };
        if self.id != edit.surface_id || edit.component_id != FIELD || path != edit.path {
            return None;
        }
        let surface = store.get_mut(&self.id)?;
        self.action = None;
        self.response = None;
        surface
            .set_value("/answer", json!(PENDING))
            .expect("declared answer");
        if edit.value.len() > 128 {
            self.error = Some(LIMIT);
            return Some(surface.data().pointer(path)?.as_str()?.to_owned());
        }
        surface
            .set_value(path, json!(edit.value))
            .expect("declared draft");
        self.error = None;
        None
    }

    pub fn submit(&mut self, store: &mut Surfaces, request: ActionRequest) {
        if !matches!(self.spec.name, "Button" | "ResultPanel")
            || self.error == Some(LIMIT)
            || self.id != request.surface_id
            || request.name != "calculate"
            || request.source_component_id != "go"
            || request.context.len() != 1
        {
            return;
        }
        let Some(s) = store.get(&self.id) else { return };
        let Some(Value::String(copies)) = request.context.get("copies") else {
            return;
        };
        if s.data()["copies"].as_str() != Some(copies.as_str()) {
            return;
        }
        self.action = Some(
            json!({"name":request.name,"surfaceId":request.surface_id,
            "sourceComponentId":request.source_component_id,"context":request.context})
            .to_string(),
        );
        let Some(q) = copies
            .parse::<u16>()
            .ok()
            .filter(|q| (1..=999).contains(q) && copies.bytes().all(|b| b.is_ascii_digit()))
        else {
            self.error = Some(RANGE);
            return;
        };
        let update =
            ServerMessage::update_data_model(&self.id, "/answer", json!((2 * q).to_string()));
        if store.apply(&update).is_err() {
            self.error = Some("Cannot update this example. Reset to retry.");
            return;
        }
        self.error = None;
        self.response = Some(serde_json::to_string(&update).expect("string update"));
    }
}
