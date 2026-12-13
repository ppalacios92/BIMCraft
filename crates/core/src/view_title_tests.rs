//! The project's view title: the text types a viewport's name and scale are lettered in under it on a sheet.

use serde_json::{Value, json};

use crate::engine::Session;
use crate::model::{Element, Id};
use crate::render::{Drawing, Prim};

fn run(s: &mut Session, c: &str, p: Value) -> Value {
    s.execute(c, &p).unwrap_or_else(|e| panic!("{c} {p}: {e}"))
}

/// A sheet A101 with a plan named `PLANTA L02` placed on it at 1 : 100.
fn sheet_with_a_plan(s: &mut Session) -> Id {
    let level = *s.model.elements.iter().find(|(_, e)| matches!(e, Element::Level(_))).unwrap().0;
    run(s, "modify", json!({"id": level, "name": "PLANTA L02"}));
    let plan = s.model.elements.iter().find_map(|(id, e)| matches!(e, Element::PlanView(_)).then_some(*id)).unwrap_or(level);
    assert_eq!(s.model.view_name(plan), Some("PLANTA L02"));
    run(s, "sheet", json!({}));
    run(s, "place", json!({"sheet": "A101", "view": plan, "scale": 100}));
    s.model.elements.iter().find_map(|(id, e)| matches!(e, Element::Sheet(_)).then_some(*id)).unwrap()
}

/// Every lettering a drawing holds as text: its characters, its capitals' height (mm), and whether it is underlined.
fn lettering(d: &Drawing) -> Vec<(String, f64, bool, bool)> {
    d.prims
        .iter()
        .filter_map(|p| match p {
            Prim::Text { layout, .. } => Some((
                layout.lines.iter().flat_map(|l| l.chars.iter().map(|c| c.ch)).collect(),
                layout.size,
                layout.lines.iter().flat_map(|l| &l.chars).all(|c| c.style.bold),
                layout.lines.iter().flat_map(|l| &l.chars).all(|c| c.style.underline),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn a_view_title_letters_the_name_and_the_scale_in_the_text_types_the_project_names() {
    let mut s = Session::new();
    let sheet = sheet_with_a_plan(&mut s);
    // Without a view title, the built-in one: nothing of it lettered as text.
    let before = lettering(&crate::sheet::draw(&s.model, sheet).unwrap());
    assert!(!before.iter().any(|(t, ..)| t.contains("PLANTA L02")), "{before:?}");

    run(&mut s, "text_type", json!({"name": "Title 4.0", "size": 4.0, "bold": true, "underline": true}));
    run(&mut s, "text_type", json!({"name": "Scale 2.0", "size": 2.0}));
    let r = run(&mut s, "view_title", json!({"name": "Title 4.0", "scale": "Scale 2.0", "scale_prefix": "ESC "}));
    assert_eq!(r["view_title"]["name"], "Title 4.0", "{r}");

    let after = lettering(&crate::sheet::draw(&s.model, sheet).unwrap());
    assert!(after.contains(&("PLANTA L02".to_string(), 4.0, true, true)), "the name in its type, bold and underlined: {after:?}");
    assert!(after.contains(&("ESC 1 : 100".to_string(), 2.0, false, false)), "the scale under it, after its prefix: {after:?}");

    // Saved and read back with the project.
    let (back, left_out) = crate::model::Model::read(&serde_json::to_string(&*s.model).unwrap()).unwrap();
    assert!(left_out.is_empty(), "{left_out:?}");
    assert_eq!(back.view_title, s.model.view_title);

    // Null gives the built-in title back.
    run(&mut s, "view_title", json!(null));
    assert!(s.model.view_title.is_none());
}

#[test]
fn a_view_title_names_text_types_the_project_has_and_keeps_them() {
    let mut s = Session::new();
    sheet_with_a_plan(&mut s);
    let e = s.execute("view_title", &json!({"name": "Nope", "scale": "Nope"})).unwrap_err();
    assert!(e.contains("Nope") && e.contains("text_type"), "{e}");
    assert!(s.execute("view_title", &json!({"name": "x", "colour": 1})).is_err(), "a misspelled key is an error");
    assert!(s.execute("view_title", &json!({"scale_prefix": "x".repeat(crate::model::MAX_TEXT + 1)})).is_err());
    assert!(s.model.view_title.is_none(), "nothing changed");

    // Removing a text type the title letters in is refused while it does.
    run(&mut s, "text_type", json!({"name": "Title 4.0", "size": 4.0}));
    run(&mut s, "view_title", json!({"name": "Title 4.0"}));
    assert!(s.execute("text_type", &json!({"name": "Title 4.0", "delete": true})).is_err());
    assert!(s.model.text_types.contains_key("Title 4.0"));
}

#[test]
fn a_3d_view_on_a_sheet_prints_its_scale_prefix_alone_and_leaves_the_title_blocks_scale_to_the_others() {
    let mut s = Session::new();
    let sheet = sheet_with_a_plan(&mut s);
    run(&mut s, "text_type", json!({"name": "Title 4.0", "size": 4.0, "bold": true, "underline": true}));
    run(&mut s, "text_type", json!({"name": "Scale 2.0", "size": 2.0}));
    run(&mut s, "view_title", json!({"name": "Title 4.0", "scale": "Scale 2.0", "scale_prefix": "ESC "}));
    run(&mut s, "place", json!({"sheet": "A101", "view": "{3D}", "scale": 250}));

    let letters = lettering(&crate::sheet::draw(&s.model, sheet).unwrap());
    assert!(letters.contains(&("ESC".to_string(), 2.0, false, false)), "the 3D view's title has no scale: {letters:?}");
    assert!(!letters.iter().any(|(t, ..)| t == "ESC 1 : 250"), "{letters:?}");
    assert!(letters.contains(&("ESC 1 : 100".to_string(), 2.0, false, false)), "the plan keeps its scale: {letters:?}");
    // The title block's scale is the plan's alone, not AS INDICATED.
    assert_eq!(crate::sheet::title_values(&s.model, sheet).get("SCALE").map(String::as_str), Some("1 : 100"));
}
