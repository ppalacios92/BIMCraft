//! The ribbon laid out as the reference workflow has it: its tabs in order, each tab's panels in order, the tools BIMCraft has
//! wired where they were, and the ones it lacks yet shown greyed from the one list of them (`missing::MISSING`).

use super::*;
use egui_kittest::kittest::NodeT;

/// The ribbon's tabs, left to right: the reference's, BIMCraft's own beside the discipline they belong to, and the contextual
/// Modify last.
const TAB_ORDER: [&str; 17] = [
    "Architecture",
    "Structure",
    "Steel",
    "Precast",
    "Systems",
    "Lightning Protection",
    "Data",
    "Insert",
    "Annotate",
    "Analyze",
    "Massing & Site",
    "Collaborate",
    "View",
    "Manage",
    "Add-Ins",
    "PyAddins",
    "Modify",
];

/// Each tab's panels, left to right, as the reference has them (BIMCraft's own panels where they stand among them).
const PANEL_ORDER: [(&str, &[&str]); 16] = [
    ("Architecture", &["Select", "Build", "Circulation", "Model", "Room & Area", "Opening", "Datum", "Work Plane"]),
    (
        "Structure",
        &[
            "Select",
            "Structure",
            "Connection",
            "Foundation",
            "Reinforcement",
            "Quantities",
            "Framing",
            "Model",
            "Opening",
            "Datum",
            "Work Plane",
        ],
    ),
    ("Steel", &["Select", "Connection", "Fabrication Elements", "Modifiers", "Parametric Cuts", "Work Plane"]),
    ("Precast", &["Segmentation", "Connections", "Reinforcement", "Fabrication", "Configuration", "Precast Updates"]),
    (
        "Systems",
        &[
            "Select",
            "HVAC",
            "Fabrication",
            "MEP Detailing",
            "P&ID Collaboration",
            "Mechanical",
            "Plumbing & Piping",
            "Electrical",
            "Symbols",
            "Model",
            "Work Plane",
        ],
    ),
    ("Lightning Protection", &["Select", "Capture & Descent", "Earthing"]),
    ("Data", &["Select", "Outlets & Equipment", "Cabling"]),
    ("Insert", &["Link", "Import", "Load from Library"]),
    ("Annotate", &["Select", "Dimension", "Detail", "Region", "Text", "Measure", "Tag", "Color Fill", "Symbols"]),
    (
        "Analyze",
        &[
            "Structural Analytical Model",
            "Spaces & Zones",
            "Reports & Schedules",
            "Check Systems",
            "Color Fill",
            "Energy Optimization",
            "Carbon Insights",
            "Electrical Analysis",
            "Route Analysis",
            "Work Plane",
            "Structural Analysis",
        ],
    ),
    ("Massing & Site", &["Conceptual Mass", "Model by Face", "Model Site", "Analysis", "Context"]),
    ("Collaborate", &["Communicate", "Manage Collaboration", "Synchronize", "Manage Models", "Coordinate", "Share"]),
    ("View", &["Graphics", "Presentation", "Create", "Sheet Composition", "Windows"]),
    (
        "Manage",
        &[
            "Settings",
            "Project Location",
            "Design Options",
            "Generative Design",
            "Manage Project",
            "Phasing",
            "Selection",
            "Inquiry",
            "Macros",
            "Visual Programming",
        ],
    ),
    ("Add-Ins", &["Plugins", "Assistant", "Transmit"]),
    ("Modify", &["Select", "Properties", "Clipboard", "Geometry", "Controls", "Modify", "Measure", "Create", "Phasing"]),
];

/// The app in a window wide enough that no tab hands a tool over to its panel's list: every tool has its button.
fn roomy(script: &str) -> Harness<'static, BimApp> {
    let mut h = app(script);
    h.set_size(vec2(6000.0, 900.0));
    h.run();
    h
}

/// The left edge of the node labelled `label` nearest the window's top: a tab, over any tool or panel of the same name.
fn top_left(h: &Harness<BimApp>, label: &str) -> Option<egui::Rect> {
    h.get_all_by_label(label).map(|n| n.rect()).min_by(|a, b| a.top().total_cmp(&b.top()))
}

/// Opens the ribbon tab `label` (a tab named as a tool is, Modify, is the top one).
fn open_tab(h: &mut Harness<BimApp>, label: &str) {
    let at = top_left(h, label).unwrap_or_else(|| panic!("no tab {label}"));
    click_at(h, at.center());
}

#[test]
fn the_ribbons_tabs_come_in_the_reference_order() {
    let h = roomy("");
    let lefts: Vec<f32> =
        TAB_ORDER.iter().map(|tab| top_left(&h, tab).unwrap_or_else(|| panic!("the {tab} tab is missing")).left()).collect();
    for (i, pair) in lefts.windows(2).enumerate() {
        assert!(pair[0] < pair[1], "{} comes before {}: {lefts:?}", TAB_ORDER[i], TAB_ORDER[i + 1]);
    }
    // Plumbing and Electrical are the Systems tab's panels now, as the reference has them; Massing is Massing & Site.
    for gone in ["Plumbing", "Massing"] {
        assert!(h.query_by_label(gone).is_none(), "{gone} is no tab of its own");
    }
}

#[test]
fn every_tab_shows_its_panels_in_the_reference_order() {
    let mut h = roomy("");
    for (tab, panels) in PANEL_ORDER {
        open_tab(&mut h, tab);
        let lefts: Vec<f32> = (panels.iter())
            .map(|p| {
                let name = format!("{p} ▾");
                h.get_all_by_label(&name).map(|n| n.rect().left()).next().unwrap_or_else(|| panic!("{tab} has no {p} panel"))
            })
            .collect();
        for (i, pair) in lefts.windows(2).enumerate() {
            assert!(pair[0] < pair[1], "on {tab}, {} comes before {}: {lefts:?}", panels[i], panels[i + 1]);
        }
    }
}

#[test]
fn a_panel_of_each_tab_has_its_buttons() {
    let mut h = roomy("");
    let panels: [(&str, &[&str]); 15] = [
        ("Architecture", &["Wall", "Door", "Window", "Component", "Column", "Roof", "Ceiling", "Floor", "Curtain System", "Mullion"]),
        ("Structure", &["Beam", "Wall", "Column", "Floor: Structural", "Truss", "Brace", "Beam System"]),
        ("Steel", &["Plate", "Bolts", "Welds"]),
        ("Precast", &["Mounting Parts", "Shop Drawings", "CAM Export"]),
        ("Systems", &["Duct", "Pipe", "Pipe Fitting", "Pipe Accessory", "Plumbing Fixture", "Sprinkler", "Wire", "Conduit"]),
        ("Insert", &["Link Model", "Link CAD", "Point Cloud", "Link PDF", "Link Image", "Manage Links", "Load Family"]),
        ("Annotate", &["Aligned", "Detail Line", "Text", "Tag by Category", "Keynote", "Span Direction"]),
        ("Analyze", &["Analytical Member", "Space", "Schedule/Quantities", "Check Pipe Systems", "Path of Travel"]),
        ("Massing & Site", &["Show Mass", "Mass", "Place Mass", "Property Line", "Toposolid", "Graded Region"]),
        ("Collaborate", &["Co-Work", "Worksets", "Synchronize with Central", "Interference Check", "Shared Views"]),
        ("View", &["View Templates", "Visibility/Graphics", "Render", "Plan Views", "Sheet", "Switch Windows"]),
        ("Manage", &["Materials", "Object Styles", "Location", "Rotate Project North", "Warnings", "Visual Programming"]),
        ("Add-Ins", &["Plugins", "Assistant", "Transmit Model"]),
        ("Lightning Protection", &["Down Conductor", "Earthing Conductor"]),
        ("Modify", &["Paint", "Pin", "Unpin", "Create Similar", "Array", "Measure", "Activate Controls"]),
    ];
    for (tab, tools) in panels {
        open_tab(&mut h, tab);
        for tool in tools {
            assert!(h.query_by_label(tool).is_some(), "{tab} has no {tool} button");
        }
    }
}

#[test]
fn every_tool_not_in_bimcraft_yet_is_greyed_where_the_reference_has_it_and_does_nothing() {
    let mut h = roomy(SAMPLE);
    let before = (*h.state().session.model).clone();
    for m in crate::missing::MISSING {
        open_tab(&mut h, m.tab);
        let node = h.get_by_label(m.label);
        assert!(node.accesskit_node().is_disabled(), "{} > {} > {} is greyed", m.tab, m.panel, m.label);
        let at = node.rect().center();
        click_at(&mut h, at);
        assert!(matches!(h.state().tool, Tool::Modify), "{} starts no tool", m.label);
    }
    assert!(*h.state().session.model == before, "the placeholders changed nothing in the model");
}

#[test]
fn missing_tools_are_listed_once_and_say_so() {
    let mut seen = std::collections::BTreeSet::new();
    for m in crate::missing::MISSING {
        assert!(seen.insert((m.tab, m.label)), "{} > {} is listed twice", m.tab, m.label);
        assert!(TAB_ORDER.contains(&m.tab), "{} is a tab", m.tab);
        let panels = PANEL_ORDER.iter().find(|(t, _)| *t == m.tab).map(|(_, p)| *p).unwrap_or_default();
        assert!(panels.contains(&m.panel), "{} is a panel of {}", m.panel, m.tab);
    }
    assert_eq!(crate::lang::t(crate::missing::NOT_YET), "Not available yet");
}

#[test]
fn tools_bimcraft_has_start_from_their_new_place() {
    let mut h = roomy(SAMPLE);
    open_tab(&mut h, "Systems");
    press(&mut h, "Pipe");
    assert!(matches!(h.state().tool, Tool::Run("pipe", _)), "Systems > Pipe");
    open_tab(&mut h, "Systems");
    press(&mut h, "Duct");
    assert!(matches!(h.state().tool, Tool::Run("duct", _)), "Systems > Duct");
    open_tab(&mut h, "Systems");
    press(&mut h, "Wire");
    assert!(matches!(h.state().tool, Tool::Run("wire", _)), "Systems > Wire");
    open_tab(&mut h, "Structure");
    press(&mut h, "Wall");
    assert!(matches!(h.state().tool, Tool::Wall(_)), "Structure > Wall");
    open_tab(&mut h, "Architecture");
    press(&mut h, "Model Group");
    assert!(matches!(h.state().tool, Tool::ModelGroup), "Architecture > Model Group");
    open_tab(&mut h, "Architecture");
    press(&mut h, "Level");
    assert!(matches!(h.state().tool, Tool::Level), "Architecture > Datum > Level");
    open_tab(&mut h, "Collaborate");
    press(&mut h, "Co-Work");
    assert!(h.state().cowork_dialog.is_some(), "Collaborate > Co-Work");
    h.state_mut().cowork_dialog = None;
    open_tab(&mut h, "Add-Ins");
    press(&mut h, "Plugins");
    assert!(h.state().plugins_dialog, "Add-Ins > Plugins");
    h.state_mut().plugins_dialog = false;
    open_tab(&mut h, "Analyze");
    press(&mut h, "Schedule/Quantities");
    assert!(h.state().new_schedule.is_some(), "Analyze > Schedule/Quantities");
    h.state_mut().new_schedule = None;
    open_tab(&mut h, "Manage");
    press(&mut h, "Rotate Project North");
    assert!(matches!(h.state().tool, Tool::RotateNorth { .. }), "Manage > Rotate Project North");
    h.state_mut().set_tool(Tool::Modify);
    // A wall selected: Pin from the Modify tab pins it, as PN does.
    let wall = h.state().session.model.elements.iter().find(|(_, e)| matches!(e, Element::Wall(_))).map(|(id, _)| *id);
    let wall = wall.expect("the sample has walls");
    h.state_mut().selection = vec![wall];
    h.run();
    open_tab(&mut h, "Modify");
    press(&mut h, "Pin");
    assert!(h.state().session.model.is_pinned(wall), "Modify > Pin");
}

/// The window at 1920 by 1080 on the sample, the ribbon on each tab, saved where `BIMCRAFT_RIBBON_DUMP` says (only then):
/// `ribbon.png` is the whole window on Architecture, `ribbon-<tab>.png` the ribbon's strip on each tab.
#[test]
#[ignore = "saves screenshots for looking at"]
fn ribbon_layout_screenshots() {
    let Ok(folder) = std::env::var("BIMCRAFT_RIBBON_DUMP") else { return };
    let folder = std::path::PathBuf::from(folder);
    std::fs::create_dir_all(&folder).unwrap();
    let mut h = app(SAMPLE);
    h.set_size(vec2(1920.0, 1080.0));
    h.run();
    let save = |h: &mut Harness<BimApp>, name: &str, whole: bool| {
        // The pointer off to the side, where it lights nothing.
        let size = h.ctx.content_rect().size();
        h.hover_at(pos2(size.x - 10.0, size.y - 10.0));
        h.run();
        let picture = h.render().unwrap();
        let picture = if whole { picture } else { image::imageops::crop_imm(&picture, 0, 0, picture.width(), 200).to_image() };
        picture.save(folder.join(format!("{name}.png"))).unwrap();
    };
    for tab in TAB_ORDER {
        open_tab(&mut h, tab);
        let name = tab.to_lowercase().replace(" & ", "-").replace(' ', "-");
        save(&mut h, &format!("ribbon-{name}"), false);
    }
    open_tab(&mut h, "Architecture");
    save(&mut h, "ribbon", true);
}
