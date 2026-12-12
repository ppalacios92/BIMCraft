//! How the Project Browser organizes the project's views, sheets and schedules: each tree may be grouped, up to three
//! levels deep, by the values its rows hold of the project's parameters (a `Group` parameter with `A - 01. DESCRIPTION`,
//! `B - 02. COLUMNS`…). A tree with no grouping is listed as the browser always has, by kind.
//!
//! What a row's folders are is worked out here, so any front end groups the same way; the desktop only draws the tree.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::ids::Id;
use crate::model::{Element, Model};

/// The deepest grouping a tree takes.
pub const MAX_LEVELS: usize = 3;
/// The folder of a row that holds no value of a parameter the tree is grouped by.
pub const NO_VALUE: &str = "(none)";

/// One of the browser's trees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tree {
    /// Plans, 3D views, sections, elevations and details.
    Views,
    Sheets,
    Schedules,
}

/// How one tree is grouped: by the values of these parameters, the first the outer folder.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grouping {
    pub group_by: Vec<String>,
}

/// The project's browser organization: a grouping for each tree, none where it is listed by kind.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Organization {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub views: Option<Grouping>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheets: Option<Grouping>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedules: Option<Grouping>,
}

impl Organization {
    pub fn is_default(&self) -> bool {
        *self == Organization::default()
    }

    /// The grouping of `tree`, if it has one.
    pub fn of(&self, tree: Tree) -> Option<&Grouping> {
        match tree {
            Tree::Views => self.views.as_ref(),
            Tree::Sheets => self.sheets.as_ref(),
            Tree::Schedules => self.schedules.as_ref(),
        }
    }

    /// Every grouping with the name of its tree, for checks and messages.
    fn named(&self) -> [(&'static str, Option<&Grouping>); 3] {
        [("views", self.views.as_ref()), ("sheets", self.sheets.as_ref()), ("schedules", self.schedules.as_ref())]
    }

    /// Whether any tree is grouped by parameter `name`.
    pub fn uses(&self, name: &str) -> bool {
        self.named().iter().any(|(_, g)| g.is_some_and(|g| g.group_by.iter().any(|n| n == name)))
    }

    /// Its rules: each grouping one to [`MAX_LEVELS`] deep, each level a different parameter of the project.
    pub fn check(&self, m: &Model) -> Result<(), String> {
        for (tree, grouping) in self.named() {
            let Some(g) = grouping else { continue };
            let who = format!("the browser's {tree}");
            if g.group_by.is_empty() || g.group_by.len() > MAX_LEVELS {
                return Err(format!("{who}: group by one parameter and up to {MAX_LEVELS}, or give null to list them by kind"));
            }
            for (i, name) in g.group_by.iter().enumerate() {
                if g.group_by[..i].contains(name) {
                    return Err(format!("{who}: `{name}` is given twice"));
                }
                if !m.parameters.contains_key(name) {
                    return Err(format!(
                        "{who}: `{name}` isn't a parameter of the project; make it with `parameter`, or group the browser by another"
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn json(&self) -> Value {
        let one = |g: Option<&Grouping>| g.map_or(Value::Null, |g| json!({"group_by": g.group_by}));
        json!({"views": one(self.views.as_ref()), "sheets": one(self.sheets.as_ref()), "schedules": one(self.schedules.as_ref())})
    }
}

/// The text a value shows as in a folder's name: text as it is, a number as it reads, yes or no.
fn shown(v: &Value) -> String {
    match v {
        Value::String(s) if !s.trim().is_empty() => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(true) => "Yes".into(),
        Value::Bool(false) => "No".into(),
        _ => NO_VALUE.into(),
    }
}

/// Whether `e` is a row of `tree`.
fn of_tree(e: &Element, tree: Tree) -> bool {
    match tree {
        Tree::Views => {
            matches!(e, Element::PlanView(_) | Element::View3D(_) | Element::Section(_) | Element::Elevation(_) | Element::DetailView(_))
        }
        Tree::Sheets => matches!(e, Element::Sheet(_)),
        Tree::Schedules => matches!(e, Element::Schedule(_)),
    }
}

/// The folders element `id` is listed in, outer first, in `tree` as the project organizes it: none where the tree is listed
/// by kind, or `id` isn't one of its rows. A row with no value of a parameter is in [`NO_VALUE`] at that level.
pub fn path(m: &Model, tree: Tree, id: Id) -> Option<Vec<String>> {
    let grouping = m.browser.of(tree)?;
    // A level stands in the views tree for its plans that are not views of their own yet (its ceiling plan, say): they go
    // where its floor plan goes, once that is a view.
    let id = match m.elements.get(id) {
        Some(Element::Level(_)) if tree == Tree::Views => m.primary_plan(id, false).unwrap_or(id),
        _ => id,
    };
    if matches!(m.elements.get(id), Some(Element::Level(_))) && tree == Tree::Views {
        return Some(vec![NO_VALUE.to_string(); grouping.group_by.len()]);
    }
    let e = m.elements.get(id).filter(|e| of_tree(e, tree))?;
    let params = e.params();
    Some(grouping.group_by.iter().map(|name| params.and_then(|p| p.get(name)).map_or_else(|| NO_VALUE.to_string(), shown)).collect())
}

/// The `browser_organization` command: each tree given is grouped by its `group_by`, or with `null` listed by kind again;
/// the trees not given stay as they are. Its reply is the whole organization.
pub fn command(m: &mut Model, p: &Value) -> Result<Value, String> {
    let o = p.as_object().ok_or("params are {views?, sheets?, schedules?}")?;
    if let Some(k) = o.keys().find(|k| !["views", "sheets", "schedules"].contains(&k.as_str())) {
        return Err(format!("`{k}` isn't one of its keys: views, sheets, schedules"));
    }
    let mut next = m.browser.clone();
    for (key, slot) in [("views", &mut next.views), ("sheets", &mut next.sheets), ("schedules", &mut next.schedules)] {
        match o.get(key) {
            None => {}
            Some(Value::Null) => *slot = None,
            Some(v) => {
                let g: Grouping =
                    serde_json::from_value(v.clone()).map_err(|e| format!("`{key}` is {{group_by: [parameter, …]}} or null: {e}"))?;
                *slot = Some(g);
            }
        }
    }
    m.browser = next;
    Ok(m.browser.json())
}
