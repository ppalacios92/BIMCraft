//! A schedule's style on a sheet: its title on a fill in a text type, its headings and body in theirs, its columns as wide as
//! its fields say, a hidden field with no column that still sorts and filters, and a unit in a heading instead of each cell.

use serde_json::{Value, json};

use crate::engine::Session;
use crate::model::{Element, Id};
use crate::render::{Drawing, Prim, Rgb};

fn run(s: &mut Session, c: &str, p: Value) -> Value {
    s.execute(c, &p).unwrap_or_else(|e| panic!("{c} {p}: {e}"))
}

/// Two rooms, Kitchen (18 m², number 1) and Living (30 m², number 10).
fn flat(s: &mut Session) {
    s.script(
        r#"wall {"points": [[0,0],[8000,0],[8000,6000],[0,6000]], "closed": true}
           wall {"points": [[5000,0],[5000,6000]], "type": "Interior - 100mm"}
           room {"point": [6500, 3000], "name": "Kitchen", "number": "1"}
           room {"point": [2000, 3000], "name": "Living", "number": "10"}"#,
    )
    .unwrap();
}

/// The text types of the example's schedules: the title 3.0 bold in white, the headings 2.5 bold, the body 2.5.
fn text_types(s: &mut Session) {
    run(s, "text_type", json!({"name": "Schedule Title", "size": 3.0, "bold": true, "color": [255, 255, 255]}));
    run(s, "text_type", json!({"name": "Schedule Heading", "size": 2.5, "bold": true}));
    run(s, "text_type", json!({"name": "Schedule Body", "size": 2.5}));
}

const BLUE: [u8; 3] = [56, 83, 164];

fn style() -> Value {
    json!({"title": "Schedule Title", "headings": "Schedule Heading", "body": "Schedule Body", "fill": BLUE})
}

/// Schedule `HO` of the rooms on sheet A101: its name, its area with the unit in the heading, and its number hidden, sorting
/// it the other way round. The sheet's id.
fn placed(s: &mut Session) -> Id {
    flat(s);
    text_types(s);
    run(
        s,
        "schedule",
        json!({
            "name": "HO", "category": "rooms", "style": style(),
            "fields": [{"name": "Name", "width": 40}, {"name": "Area", "width": 30, "unit_in_heading": true}, {"name": "Number", "hidden": true}],
            "sort": [{"field": "Number", "descending": true}],
        }),
    );
    run(s, "sheet", json!({}));
    run(s, "place", json!({"sheet": "A101", "view": "HO"}));
    s.model.elements.iter().find_map(|(id, e)| matches!(e, Element::Sheet(_)).then_some(*id)).unwrap()
}

/// Every lettering a drawing holds as text: its characters, its capitals' height (mm), whether it is bold, and its colour.
fn lettering(d: &Drawing) -> Vec<(String, f64, bool, Option<Rgb>)> {
    d.prims
        .iter()
        .filter_map(|p| match p {
            Prim::Text { layout, fallback, .. } => Some((
                layout.lines.iter().flat_map(|l| l.chars.iter().map(|c| c.ch)).collect(),
                layout.size,
                layout.lines.iter().flat_map(|l| &l.chars).all(|c| c.style.bold),
                fallback.iter().find_map(|f| match f {
                    Prim::Fill { color, .. } | Prim::Line { color, .. } => Some(*color),
                    _ => None,
                }),
            )),
            _ => None,
        })
        .collect()
}

/// The rectangles filled in `color`, px: left, top, right and bottom.
fn fills(d: &Drawing, color: [u8; 3]) -> Vec<[f32; 4]> {
    d.prims
        .iter()
        .filter_map(|p| match p {
            Prim::Fill { rings, color: c } if *c == Rgb(color[0], color[1], color[2]) => {
                let pts = rings.first()?;
                let xs = pts.iter().map(|p| p.0);
                let ys = pts.iter().map(|p| p.1);
                Some([
                    xs.clone().fold(f32::MAX, f32::min),
                    ys.clone().fold(f32::MAX, f32::min),
                    xs.fold(f32::MIN, f32::max),
                    ys.fold(f32::MIN, f32::max),
                ])
            }
            _ => None,
        })
        .collect()
}

#[test]
fn a_styled_schedule_letters_its_title_on_its_fill_and_its_headings_and_body_in_their_text_types() {
    let mut s = Session::new();
    let sheet = placed(&mut s);
    let d = crate::sheet::draw(&s.model, sheet).unwrap();
    let text = lettering(&d);
    let white = Some(Rgb(255, 255, 255));
    assert!(text.contains(&("HO".to_string(), 3.0, true, white)), "the title, 3.0 bold, white: {text:?}");
    assert!(text.iter().any(|(t, size, bold, _)| t == "Name" && *size == 2.5 && *bold), "a heading, 2.5 bold: {text:?}");
    assert!(text.iter().any(|(t, size, bold, _)| t == "Kitchen" && *size == 2.5 && !*bold), "a cell, 2.5: {text:?}");
    // The unit in the heading, and the cells bare numbers.
    assert!(text.iter().any(|(t, ..)| t == "Area (m²)"), "{text:?}");
    assert!(text.iter().any(|(t, ..)| t == "18.00") && !text.iter().any(|(t, ..)| t.contains("18.00 m²")), "{text:?}");
    // The hidden field has no column.
    assert!(!text.iter().any(|(t, ..)| t == "Number"), "{text:?}");

    // The title's row filled, across the table: 40 + 30 mm, at the sheet's 5 px a mm.
    let blue = fills(&d, BLUE);
    assert_eq!(blue.len(), 1, "{blue:?}");
    let [left, top, right, _] = blue[0];
    assert!((right - left - 70.0 * crate::sheet::DENSITY as f32).abs() < 1.0, "70 mm wide: {:?}", blue[0]);
    // The title is lettered over it: its fallback inside the fill.
    let title_inside = d.prims.iter().any(|p| match p {
        Prim::Text { layout, fallback, .. } if layout.lines.iter().flat_map(|l| &l.chars).map(|c| c.ch).collect::<String>() == "HO" => {
            fallback.iter().all(|f| match f {
                Prim::Fill { rings, .. } => rings.iter().flatten().all(|p| p.0 >= left && p.0 <= right && p.1 >= top),
                _ => true,
            })
        }
        _ => false,
    });
    assert!(title_inside, "the title over its fill");
    // A rule between the two columns, 40 mm from the table's left.
    let at = left + 40.0 * crate::sheet::DENSITY as f32;
    let between =
        d.prims.iter().any(|p| matches!(p, Prim::Line { pts, .. } if pts.len() == 2 && pts.iter().all(|q| (q.0 - at).abs() < 1.0)));
    assert!(between, "a column rule at {at}");
    // Its paper: 70 mm wide.
    let id = crate::schedule::named(&s.model, "HO").unwrap();
    let Some(Element::Schedule(sc)) = s.model.elements.get(id) else { panic!("HO") };
    assert!((crate::sheet::schedule_size(&s.model, sc).0 - 70.0).abs() < 0.5);
}

#[test]
fn a_hidden_field_has_no_column_but_still_sorts_and_filters() {
    let mut s = Session::new();
    flat(&mut s);
    let fields = json!(["Name", "Area", {"name": "Number", "hidden": true}]);
    let r = run(
        &mut s,
        "schedule",
        json!({"name": "Rooms", "category": "rooms", "fields": fields, "sort": [{"field": "Number", "descending": true}]}),
    );
    assert_eq!(r["columns"], json!(["Name", "Area (m²)"]), "{r}");
    // By its number the other way round: Living (10) first, as the name alone wouldn't.
    assert_eq!(r["rows"], json!([["Living", 30.0], ["Kitchen", 18.0]]), "{r}");
    let r = run(&mut s, "schedule", json!({"name": "Rooms", "filters": [{"field": "Number", "op": "equals", "value": "1"}]}));
    assert_eq!(r["rows"], json!([["Kitchen", 18.0]]), "{r}");
}

#[test]
fn a_schedule_without_a_style_is_drawn_as_before_in_our_lettering() {
    let mut s = Session::new();
    flat(&mut s);
    run(&mut s, "schedule", json!({"name": "Plain", "category": "rooms", "fields": ["Name", "Area"]}));
    run(&mut s, "sheet", json!({}));
    run(&mut s, "place", json!({"sheet": "A101", "view": "Plain"}));
    let sheet = s.model.elements.iter().find_map(|(id, e)| matches!(e, Element::Sheet(_)).then_some(*id)).unwrap();
    let d = crate::sheet::draw(&s.model, sheet).unwrap();
    let text = lettering(&d);
    assert!(!text.iter().any(|(t, ..)| t == "Plain" || t == "Kitchen"), "no text type's lettering: {text:?}");
    assert!(fills(&d, BLUE).is_empty());
}

#[test]
fn a_style_and_its_fields_are_kept_in_the_file_and_follow_a_renamed_text_type() {
    let mut s = Session::new();
    placed(&mut s);
    let style_of = |s: &Session| {
        s.model.elements.values().find_map(|e| match e {
            Element::Schedule(sc) if sc.name == "HO" => Some((sc.style.clone(), sc.fields.clone())),
            _ => None,
        })
    };
    let (back, left_out) = crate::model::Model::read(&serde_json::to_string(&*s.model).unwrap()).unwrap();
    assert!(left_out.is_empty(), "{left_out:?}");
    let kept = back.elements.values().find_map(|e| match e {
        Element::Schedule(sc) if sc.name == "HO" => Some((sc.style.clone(), sc.fields.clone())),
        _ => None,
    });
    assert_eq!(kept, style_of(&s));
    // A file from before styles: a schedule with none, read as it was.
    let old = json!({"name": "Old", "of": "room", "fields": [{"name": "Name"}]});
    let sc: crate::model::Schedule = serde_json::from_value(old).unwrap();
    assert!(sc.style.is_none() && !sc.fields[0].hidden && sc.fields[0].width.is_none());

    run(&mut s, "text_type", json!({"name": "Schedule Title", "rename": "Titulo 3.0"}));
    let (style, _) = style_of(&s).unwrap();
    assert_eq!(style.unwrap().title, "Titulo 3.0");
    // A text type the style letters in can't be taken away while it does.
    assert!(s.execute("text_type", &json!({"name": "Schedule Body", "delete": true})).is_err());
    assert!(s.model.text_types.contains_key("Schedule Body"));
    // Null takes the style away.
    run(&mut s, "schedule", json!({"name": "HO", "style": null}));
    assert!(style_of(&s).unwrap().0.is_none());
}

#[test]
fn a_style_or_a_field_given_wrong_is_refused_and_changes_nothing() {
    let mut s = Session::new();
    flat(&mut s);
    text_types(&mut s);
    run(&mut s, "schedule", json!({"name": "S", "category": "rooms", "fields": ["Name", "Area"]}));
    let before = (*s.model).clone();
    let with_style = |style: Value| json!({"name": "S", "style": style});
    let with_fields = |fields: Value| json!({"name": "S", "fields": fields});
    for (p, says) in [
        (with_style(json!({"title": "Nope", "headings": "Schedule Heading", "body": "Schedule Body"})), "Nope"),
        (with_style(json!({"title": "Schedule Title", "headings": "Schedule Heading", "body": "Schedule Body", "fill": "blue"})), "fill"),
        (
            with_style(json!({"title": "Schedule Title", "headings": "Schedule Heading", "body": "Schedule Body", "fill": [300, 0, 0]})),
            "fill",
        ),
        (with_style(json!({"title": "Schedule Title", "headings": "Schedule Heading", "body": "Schedule Body", "colour": 1})), "colour"),
        (with_style(json!("x")), "style"),
        (with_fields(json!([{"name": "Name", "width": -5}])), "width"),
        (with_fields(json!([{"name": "Name", "width": 0}])), "width"),
        (with_fields(json!([{"name": "Name", "width": 1e9}])), "width"),
        (with_fields(json!([{"name": "Name", "width": "wide"}])), "width"),
        (with_fields(json!([{"name": "Name", "hidden": "yes"}])), "hidden"),
        (with_fields(json!([{"name": "Name", "hidden": true}, {"name": "Area", "hidden": true}])), "hidden"),
        (with_fields(json!([{"name": "Name", "unit_in_heading": true}])), "unit"),
    ] {
        let e = s.execute("schedule", &p).unwrap_err();
        assert!(e.contains(says), "{p}: {e}");
    }
    assert!(*s.model == before, "nothing changed");
    // A width is mm on paper, a reasonable one taken.
    let r = run(&mut s, "schedule", json!({"name": "S", "fields": [{"name": "Name", "width": 25.5}, "Area"]}));
    assert_eq!(r["columns"], json!(["Name", "Area (m²)"]));
    // The fill also as #rrggbb.
    run(
        &mut s,
        "schedule",
        json!({"name": "S", "style": {"title": "Schedule Title", "headings": "Schedule Heading", "body": "Schedule Body", "fill": "#3853a4"}}),
    );
    let fill = s.model.elements.values().find_map(|e| match e {
        Element::Schedule(sc) if sc.name == "S" => sc.style.as_ref().and_then(|st| st.fill),
        _ => None,
    });
    assert_eq!(fill, Some(BLUE));
}
