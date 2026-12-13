//! A floor a plan sees below its cut, filled in the projection fill its view gives it: by category, filter or element, under
//! what is cut and less its shafts; as before where nothing gives one.

use serde_json::{Value, json};

use crate::engine::Session;
use crate::geom::P2;
use crate::graphics::testing::{PAPER, pixel, plan, run};
use crate::model::{Element, Id};
use crate::render::{POCHE, Rgb};

const GREEN: Rgb = Rgb(40, 160, 90);

/// A 10 x 8 m slab on Level 1, seen below its plan's cut: its id.
fn slab(s: &mut Session) -> Id {
    run(s, "floor", json!({"boundary": [[0, 0], [10000, 0], [10000, 8000], [0, 8000]]}));
    *s.model.elements.iter().find(|(_, e)| matches!(e, Element::Floor(_))).unwrap().0
}

fn graphics(s: &mut Session, p: Value) {
    let mut p = p;
    p["view"] = json!("Level 1");
    run(s, "graphics", p);
}

/// Inside the slab, clear of its outline.
const INSIDE: P2 = P2(3000.0, 2500.0);

#[test]
fn without_an_override_a_seen_slab_is_an_outline() {
    let mut s = Session::new();
    slab(&mut s);
    assert_eq!(pixel(&plan(&s, 100000), INSIDE), PAPER);
}

#[test]
fn the_categorys_projection_fill_fills_a_seen_slab() {
    let mut s = Session::new();
    slab(&mut s);
    graphics(&mut s, json!({"categories": {"floor": {"projection": {"fill": [40, 160, 90]}}}}));
    let d = plan(&s, 100000);
    assert_eq!(pixel(&d, INSIDE), GREEN);
    assert_eq!(pixel(&d, P2(9000.0, 7000.0)), GREEN, "the whole of it");
    assert_eq!(pixel(&d, P2(11000.0, 4000.0)), PAPER, "and nothing past it");
}

#[test]
fn a_filters_projection_fill_fills_a_seen_slab() {
    let mut s = Session::new();
    slab(&mut s);
    run(&mut s, "filter", json!({"name": "Slabs", "categories": ["floors"]}));
    graphics(&mut s, json!({"filters": [{"filter": "Slabs", "projection": {"fill": [40, 160, 90]}, "cut": {"fill": [40, 160, 90]}}]}));
    assert_eq!(pixel(&plan(&s, 100000), INSIDE), GREEN);
}

#[test]
fn an_elements_projection_fill_fills_it_and_halftone_lightens_it_once() {
    let mut s = Session::new();
    let id = slab(&mut s);
    graphics(&mut s, json!({"elements": {id.to_string(): {"projection": {"fill": [40, 160, 90]}}}}));
    assert_eq!(pixel(&plan(&s, 100000), INSIDE), GREEN);
    graphics(&mut s, json!({"elements": {id.to_string(): {"projection": {"fill": [40, 160, 90]}, "halftone": true}}}));
    let faded = crate::graphics::Fade::of(&s.model).apply(GREEN);
    assert_ne!(faded, GREEN);
    assert_eq!(pixel(&plan(&s, 100000), INSIDE), faded);
    graphics(&mut s, json!({"elements": {id.to_string(): {"projection": {"fill": [40, 160, 90], "no_fill": true}}}}));
    assert_eq!(pixel(&plan(&s, 100000), INSIDE), PAPER, "no fill keeps it an outline");
}

#[test]
fn what_is_cut_lies_over_the_fill_and_a_shaft_stays_open() {
    let mut s = Session::new();
    slab(&mut s);
    run(&mut s, "column", json!({"at": [6000, 4000]}));
    run(
        &mut s,
        "shaft",
        json!({"boundary": [[1000, 5000], [3000, 5000], [3000, 7000], [1000, 7000]], "base_offset": -500, "height": 2000}),
    );
    graphics(&mut s, json!({"categories": {"floor": {"projection": {"fill": [40, 160, 90]}}}}));
    let d = plan(&s, 100000);
    assert_eq!(pixel(&d, INSIDE), GREEN);
    assert_eq!(pixel(&d, P2(6000.0, 4000.0)), POCHE, "the cut column over the slab's fill");
    assert_ne!(pixel(&d, P2(1500.0, 5600.0)), GREEN, "the shaft's hole is not filled");
}
