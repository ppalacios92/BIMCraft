//! Views, sheets and schedules hold the project's parameters, and the Project Browser groups them by those values.

use serde_json::{Value, json};

use crate::browser::{self, Tree};
use crate::engine::Session;
use crate::model::{Element, Model};

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
}

fn id(v: &Value) -> u64 {
    v["id"].as_u64().unwrap_or_else(|| panic!("no id in {v}"))
}

/// A project with a `Group` and a `View Use` parameter for views, sheets and schedules, and one of each.
fn project() -> (Session, u64, u64, u64) {
    let mut s = Session::new();
    let views = ["planview", "view3d", "section", "elevation", "detail", "sheet", "schedule"];
    run(&mut s, "parameter", json!({"name": "Group", "kind": "text", "categories": views}));
    run(&mut s, "parameter", json!({"name": "View Use", "kind": "text", "categories": views}));
    let sheet = id(&run(&mut s, "sheet", json!({"number": "EST-B-002", "name": "COLUMNAS", "size": "ISO A0"})));
    let section = id(&run(&mut s, "section", json!({"start": [0, -1000], "end": [8000, -1000]})));
    let schedule = id(&run(&mut s, "schedule", json!({"name": "HO.03 COLUMNAS", "category": "structuralcolumns"})));
    (s, sheet, section, schedule)
}

#[test]
fn views_sheets_and_schedules_hold_the_project_parameters_made_for_them() {
    let (mut s, sheet, section, schedule) = project();
    for target in [sheet, section, schedule] {
        run(&mut s, "modify", json!({"id": target, "params": {"Group": "B - 02. COLUMNAS"}}));
    }
    for target in [sheet, section, schedule] {
        let e = s.model.elements.get(target).unwrap_or_else(|| panic!("no element {target}"));
        assert_eq!(e.params().and_then(|p| p.get("Group")), Some(&json!("B - 02. COLUMNAS")), "{target}");
    }
    // A parameter made for walls only isn't a sheet's.
    run(&mut s, "parameter", json!({"name": "Fire Rating", "kind": "text", "categories": ["wall"]}));
    let err = s.execute("modify", &json!({"id": sheet, "params": {"Fire Rating": "1h"}})).unwrap_err();
    assert!(err.contains("isn't a parameter of sheets"), "{err}");
    // A number isn't text.
    let err = s.execute("modify", &json!({"id": section, "params": {"Group": 5}})).unwrap_err();
    assert!(err.contains("holds text"), "{err}");
}

#[test]
fn the_browser_groups_views_sheets_and_schedules_by_their_values() {
    let (mut s, sheet, section, schedule) = project();
    run(&mut s, "modify", json!({"id": sheet, "params": {"Group": "B - 02. COLUMNAS"}}));
    run(&mut s, "modify", json!({"id": schedule, "params": {"Group": "B - 05. CANTIDADES", "View Use": "DOC"}}));
    // Until it is organized, nothing groups.
    assert_eq!(browser::path(&s.model, Tree::Sheets, sheet), None);
    let r = run(
        &mut s,
        "browser_organization",
        json!({"views": {"group_by": ["Group", "View Use"]}, "sheets": {"group_by": ["Group"]}, "schedules": {"group_by": ["Group"]}}),
    );
    assert_eq!(r["views"]["group_by"], json!(["Group", "View Use"]));
    assert_eq!(browser::path(&s.model, Tree::Sheets, sheet), Some(vec!["B - 02. COLUMNAS".to_string()]));
    assert_eq!(browser::path(&s.model, Tree::Schedules, schedule), Some(vec!["B - 05. CANTIDADES".to_string()]));
    // A view with no value goes under the folder for none, at every level of grouping.
    let none = browser::NO_VALUE.to_string();
    assert_eq!(browser::path(&s.model, Tree::Views, section), Some(vec![none.clone(), none]));
    // It is the project's: kept in its file and read back.
    let text = serde_json::to_string(&s.model).unwrap();
    let (back, left_out) = Model::read(&text).unwrap();
    assert!(left_out.is_empty(), "{left_out:?}");
    assert_eq!(browser::path(&back, Tree::Sheets, sheet), Some(vec!["B - 02. COLUMNAS".to_string()]));
    // One undo takes it back.
    run(&mut s, "undo", json!({}));
    assert_eq!(browser::path(&s.model, Tree::Sheets, sheet), None);
    run(&mut s, "redo", json!({}));
    // `null` turns a tree's grouping off; the others stay.
    let r = run(&mut s, "browser_organization", json!({"sheets": null}));
    assert!(r["sheets"].is_null(), "{r}");
    assert_eq!(browser::path(&s.model, Tree::Sheets, sheet), None);
    assert!(browser::path(&s.model, Tree::Schedules, schedule).is_some());
}

#[test]
fn the_browser_groups_only_by_parameters_the_project_has() {
    let (mut s, _, _, _) = project();
    let err = s.execute("browser_organization", &json!({"views": {"group_by": ["Folder"]}})).unwrap_err();
    assert!(err.contains("`Folder` isn't a parameter of the project"), "{err}");
    let err = s.execute("browser_organization", &json!({"views": {"group_by": ["Group", "Group", "Group", "Group"]}})).unwrap_err();
    assert!(err.contains("up to 3"), "{err}");
    let err = s.execute("browser_organization", &json!({"views": {"group_by": ["Group"], "colour": 1}})).unwrap_err();
    assert!(err.contains("colour"), "{err}");
    // A parameter the grouping uses can't be deleted out from under it.
    run(&mut s, "browser_organization", json!({"sheets": {"group_by": ["Group"]}}));
    let err = s.execute("parameter", &json!({"name": "Group", "delete": true})).unwrap_err();
    assert!(err.contains("browser"), "{err}");
}

#[test]
fn a_levels_plans_that_are_not_views_of_their_own_are_filed_with_its_floor_plan() {
    let (mut s, ..) = project();
    run(&mut s, "browser_organization", json!({"views": {"group_by": ["Group"]}}));
    let level = s.model.elements.iter().find_map(|(id, e)| matches!(e, Element::Level(_)).then_some(*id)).unwrap();
    // Before its floor plan is a view of its own, the level's plans have no folder but none.
    assert_eq!(browser::path(&s.model, Tree::Views, level), Some(vec![browser::NO_VALUE.to_string()]));
    // Its floor plan renamed is a view, grouped; its ceiling plan, still the level's, goes where the floor plan goes.
    run(&mut s, "rename", json!({"level": level, "plan": "floor", "rename": "PLANTA ESTRUCTURAL L01"}));
    let floor = s.model.primary_plan(level, false).unwrap();
    run(&mut s, "modify", json!({"id": floor, "params": {"Group": "Z - TRABAJO"}}));
    assert_eq!(browser::path(&s.model, Tree::Views, level), Some(vec!["Z - TRABAJO".to_string()]));
}
