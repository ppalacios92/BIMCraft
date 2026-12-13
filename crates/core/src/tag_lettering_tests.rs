//! Named text types on tags, room labels and view headings.

use crate::engine::Session;
use crate::model::Id;
use crate::render::{self, Prim};
use serde_json::{Value, json};

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command}: {e}"))
}

fn setup() -> Session {
    let mut s = Session::new();
    run(&mut s, "text_type", json!({"name":"Tag Font", "font":"IBM Plex Sans", "size":3.7, "bold":true, "color":[30,60,90]}));
    s
}

fn check_text(s: &Session, owner: Id, expected: usize) {
    let d = render::plan(&s.model, 100000, 1000, 800);
    let texts: Vec<_> = d
        .prims
        .iter()
        .zip(&d.owners)
        .filter_map(|(p, id)| match p {
            Prim::Text { layout, fallback, .. } if *id == Some(owner) => Some((layout, fallback)),
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), expected, "owner {owner} should use the text pipeline");
    for (layout, fallback) in texts {
        assert_eq!(layout.font, "IBM Plex Sans");
        assert_eq!(layout.size, 3.7);
        assert!(layout.lines.iter().flat_map(|l| &l.chars).all(|c| c.style.bold));
        assert!(fallback.iter().any(|p| matches!(p, Prim::Fill { color, .. } if *color == render::Rgb(30,60,90))));
    }
}

#[test]
fn tag_lettering_element_and_room_tags_use_the_named_type() {
    let mut s = setup();
    let host = run(&mut s, "column", json!({"at":[0,0]}))["id"].as_u64().unwrap();
    let room = run(&mut s, "room", json!({"point":[3000,3000],"name":"Office"}))["id"].as_u64().unwrap();
    for id in [host, room] {
        let tag = run(&mut s, "tag", json!({"ids":[id],"text_type":"Tag Font"}))["ids"][0].as_u64().unwrap();
        check_text(&s, tag, 1);
    }
}

#[test]
fn tag_lettering_automatic_room_labels_use_the_named_type() {
    let mut s = setup();
    let room = run(&mut s, "room", json!({"point":[3000,3000],"name":"Office","text_type":"Tag Font"}))["id"].as_u64().unwrap();
    check_text(&s, room, 3);
}

#[test]
fn tag_lettering_view_headings_use_the_named_type() {
    for kind in ["section", "elevation"] {
        let mut s = setup();
        run(&mut s, &format!("{kind}_type"), json!({"name":"Typed Head","text_type":"Tag Font","heading":{"label":"{name}"}}));
        let id = run(&mut s, kind, json!({"start":[0,0],"end":[4000,0],"name":"GENERAL Y-Y","type":"Typed Head"}))["id"].as_u64().unwrap();
        check_text(&s, id, 1);
    }
}

#[test]
fn tag_lettering_unknown_references_roll_back_and_used_types_cannot_be_deleted() {
    for kind in ["tag", "room", "section_type", "elevation_type"] {
        let mut s = setup();
        let host = run(&mut s, "column", json!({"at":[0,0]}))["id"].as_u64().unwrap();
        let mut p = match kind {
            "tag" => json!({"ids":[host]}),
            "room" => json!({"point":[3000,3000]}),
            _ => json!({"name":"Typed Head"}),
        };
        p["text_type"] = json!("Missing");
        let before = serde_json::to_value(&*s.model).unwrap();
        let history = s.history().len();
        assert!(s.execute(kind, &p).is_err(), "{kind} must refuse an unknown reference");
        assert_eq!(serde_json::to_value(&*s.model).unwrap(), before);
        assert_eq!(s.history().len(), history);
        p["text_type"] = json!("Tag Font");
        run(&mut s, kind, p);
        let before = serde_json::to_value(&*s.model).unwrap();
        assert!(s.execute("text_type", &json!({"name":"Tag Font","delete":true})).is_err(), "{kind} must keep its text type");
        assert_eq!(serde_json::to_value(&*s.model).unwrap(), before);
        run(&mut s, "text_type", json!({"name":"Tag Font","rename":"Renamed"}));
        assert!(s.model.check().is_ok());
    }
}

#[test]
fn tag_lettering_omitted_types_keep_the_stroke_output() {
    let mut s = Session::new();
    let host = run(&mut s, "column", json!({"at":[0,0]}))["id"].as_u64().unwrap();
    let tag = run(&mut s, "tag", json!({"ids":[host]}))["ids"][0].as_u64().unwrap();
    let d = render::plan(&s.model, 100000, 1000, 800);
    let owned: Vec<_> = d.prims.iter().zip(&d.owners).filter(|(_, id)| **id == Some(tag)).collect();
    assert!(!owned.is_empty());
    assert!(owned.iter().all(|(p, _)| !matches!(p, Prim::Text { .. })));
}

#[test]
fn tag_lettering_references_follow_rename_file_round_trip_and_undo() {
    let mut s = setup();
    let host = run(&mut s, "column", json!({"at":[0,0]}))["id"].as_u64().unwrap();
    let tag = run(&mut s, "tag", json!({"ids":[host],"text_type":"Tag Font"}))["ids"][0].as_u64().unwrap();
    run(&mut s, "text_type", json!({"name":"Tag Font","rename":"Renamed"}));
    check_text(&s, tag, 1);
    let stored = s.model.to_json().unwrap();
    let (model, notes) = crate::model::Model::read(&stored).unwrap();
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(model.to_json().unwrap(), stored);
    assert!(model.check().is_ok());
    run(&mut s, "modify", json!({"id":tag,"text_type":null}));
    run(&mut s, "undo", json!({}));
    check_text(&s, tag, 1);
}

#[test]
fn tag_lettering_owned_heading_references_follow_a_standard_copy() {
    let s = setup();
    let mut definition = s.model.standard_definition().into_owned();
    definition.text_types.insert("Tag Font".into(), s.model.text_types["Tag Font"].clone());
    definition.section_types.insert("Head".into(), serde_json::from_value(json!({"text_type":"Tag Font"})).unwrap());
    definition.elevation_types.insert("Head".into(), serde_json::from_value(json!({"text_type":"Tag Font"})).unwrap());
    definition.name_owned_types("Copy");
    for t in definition
        .section_types
        .values()
        .filter_map(|t| t.text_type.as_ref())
        .chain(definition.elevation_types.values().filter_map(|t| t.text_type.as_ref()))
    {
        assert!(definition.text_types.contains_key(t));
    }
}

#[test]
fn tag_lettering_visual_before_and_after() {
    let Ok(folder) = std::env::var("BIMCRAFT_TAG_LETTERING_DUMP") else { return };
    std::fs::create_dir_all(&folder).unwrap();
    let mut s = setup();
    if crate::text::known("Arial Narrow").is_some() {
        run(&mut s, "text_type", json!({"name":"Tag Font","font":"Arial Narrow"}));
    }
    eprintln!("tag lettering visual font: {}", s.model.text_types["Tag Font"].font);
    run(&mut s, "type", json!({"category":"column","name":"COL 0.70X0.70 m (CH-01)","width":700,"depth":700}));
    let col = run(&mut s, "column", json!({"at":[2000,2000],"type":"COL 0.70X0.70 m (CH-01)"}))["id"].as_u64().unwrap();
    let tag = run(&mut s, "tag", json!({"ids":[col]}))["ids"][0].as_u64().unwrap();
    let room = run(&mut s, "room", json!({"point":[6000,4000],"name":"OFFICE"}))["id"].as_u64().unwrap();
    run(&mut s, "section", json!({"start":[0,0],"end":[8000,0],"name":"CORTE GENERAL Y-Y"}));
    run(&mut s, "elevation", json!({"start":[10000,0],"end":[10000,8000],"name":"ELEVATION EAST"}));
    let view = render::View { angle: 0.0, scale: 0.08, cx: 5000.0, cy: 3000.0, width: 1400, height: 900 };
    let before = render::png(&render::draw(&s.model, 100000, view)).unwrap();
    std::fs::write(std::path::Path::new(&folder).join("before.png"), &before).unwrap();
    run(&mut s, "modify", json!({"ids":[tag,room],"text_type":"Tag Font"}));
    let section = s.model.section_types.keys().next().unwrap().clone();
    let elevation = s.model.elevation_types.keys().next().unwrap().clone();
    run(&mut s, "section_type", json!({"name":section,"text_type":"Tag Font","heading":{"label":"{name}"}}));
    run(&mut s, "elevation_type", json!({"name":elevation,"text_type":"Tag Font","heading":{"label":"{name}"}}));
    let after = render::png(&render::draw(&s.model, 100000, view)).unwrap();
    assert_ne!(before, after);
    std::fs::write(std::path::Path::new(&folder).join("after.png"), after).unwrap();
}
