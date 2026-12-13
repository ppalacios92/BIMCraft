//! The project's view title: how a viewport's name and scale are lettered under it on a sheet. Without one, the built-in
//! title: the name in our lettering over a rule, the scale under it. With one, the name in a text type of the project's
//! (bold or underlined as the type says, the rule its underline), and the scale under it in another, after a prefix
//! (`ESC 1 : 100`).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::model::{MAX_TEXT, Model};

/// The text types a view title letters in, and what goes before the scale.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewTitle {
    /// The text type of the view's name.
    pub name: String,
    /// The text type of the scale line; the name's where it gives none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<String>,
    /// What goes before the scale (`ESC `), nothing where it gives none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub scale_prefix: String,
}

impl ViewTitle {
    /// The text type of the scale line.
    pub fn scale_type(&self) -> &str {
        self.scale.as_deref().unwrap_or(&self.name)
    }

    /// Whether `m` has the text types it names.
    pub fn check(&self, m: &Model) -> Result<(), String> {
        for t in [self.name.as_str(), self.scale_type()] {
            if !m.text_types.contains_key(t) {
                let there: Vec<&str> = m.text_types.keys().map(String::as_str).collect();
                return Err(format!(
                    "the view title letters in text type `{t}`, which the project hasn't (it has: {}); make it with `text_type` or \
                     name another",
                    there.join(", ")
                ));
            }
        }
        if self.scale_prefix.chars().count() > MAX_TEXT {
            return Err(format!("the view title's `scale_prefix` holds up to {MAX_TEXT} characters"));
        }
        Ok(())
    }

    /// Follows text type `from` renamed `to`.
    pub fn renamed(&mut self, from: &str, to: &str) {
        if self.name == from {
            to.clone_into(&mut self.name);
        }
        if self.scale.as_deref() == Some(from) {
            self.scale = Some(to.to_string());
        }
    }
}

/// The `view_title` command: `{name, scale?, scale_prefix?}` sets the project's view title, null takes it away.
pub fn command(m: &mut Model, p: &Value) -> Result<Value, String> {
    m.view_title = if p.is_null() {
        None
    } else {
        let t: ViewTitle =
            serde_json::from_value(p.clone()).map_err(|e| format!("params are {{name, scale?, scale_prefix?}} or null: {e}"))?;
        t.check(m)?;
        Some(t)
    };
    Ok(json!({"view_title": m.view_title}))
}
