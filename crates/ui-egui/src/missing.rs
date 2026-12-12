//! The tools the ribbon shows where the reference workflow has them but BIMCraft has no function for yet: each a greyed button
//! that says "Not available yet", in its tab's panel, after the tools BIMCraft has. This is the one list of them: giving one a
//! function is taking its line out here and drawing its working button in the panel's code.
//!
//! Every ribbon panel draws its missing tools after its own ([`crate::ribbon::panel`] asks [`tools`] for them, by its tab's and
//! its own English name); a panel that has nothing else is [`panel`]. They are spare: a narrow window hands them over to the
//! panel's list before any tool that works ([`crate::ribbon::spare_next`]).

use bimcraft_i18n::msg;
use egui::Ui;

use crate::icons::Icon;
use crate::lang::t;
use crate::ribbon;

/// What a missing tool's tooltip says.
pub(crate) const NOT_YET: &str = msg!("Not available yet");

/// A tool the ribbon shows greyed: on the tab and in the panel named (their English names, as the ribbon's keys are), with
/// its label and icon. A label is unique in its tab, and is not a working tool's anywhere: Edit Tools hides tools by name.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Missing {
    pub tab: &'static str,
    pub panel: &'static str,
    pub label: &'static str,
    pub icon: Icon,
    /// Drawn small, stacked three high with its name beside its icon, in a panel of small buttons (Modify's).
    pub small: bool,
}

const fn m(tab: &'static str, panel: &'static str, label: &'static str, icon: Icon) -> Missing {
    Missing { tab, panel, label, icon, small: false }
}

/// A missing tool drawn small (see [`Missing::small`]).
const fn s(tab: &'static str, panel: &'static str, label: &'static str, icon: Icon) -> Missing {
    Missing { tab, panel, label, icon, small: true }
}

/// Every missing tool, tab by tab and panel by panel in the ribbon's order, each panel's in the reference's order.
pub(crate) const MISSING: &[Missing] = &[
    // Architecture
    m("Architecture", "Build", msg!("Curtain System"), Icon::CurtainGridVertical),
    m("Architecture", "Build", msg!("Curtain Grid"), Icon::CurtainGridHorizontal),
    m("Architecture", "Build", msg!("Mullion"), Icon::CurtainSegment),
    m("Architecture", "Model", msg!("Model Text"), Icon::ModelText),
    m("Architecture", "Model", msg!("Model Line"), Icon::Line),
    m("Architecture", "Room & Area", msg!("Tag Room"), Icon::Tag),
    m("Architecture", "Room & Area", msg!("Area"), Icon::Room),
    m("Architecture", "Room & Area", msg!("Area Boundary"), Icon::RoomSeparator),
    m("Architecture", "Room & Area", msg!("Tag Area"), Icon::Tag),
    m("Architecture", "Opening", msg!("Opening by Face"), Icon::PickFaces),
    m("Architecture", "Opening", msg!("Wall Opening"), Icon::Wall),
    m("Architecture", "Opening", msg!("Vertical Opening"), Icon::Shaft),
    m("Architecture", "Work Plane", msg!("Show Work Plane"), Icon::ShowWorkPlane),
    m("Architecture", "Work Plane", msg!("Viewer"), Icon::View3D),
    // Structure
    m("Structure", "Structure", msg!("Truss"), Icon::Truss),
    m("Structure", "Structure", msg!("Brace"), Icon::Beam),
    m("Structure", "Structure", msg!("Beam System"), Icon::Frame),
    m("Structure", "Connection", msg!("Steel Connection"), Icon::Bolt),
    m("Structure", "Connection", msg!("Connection Automation"), Icon::Script),
    m("Structure", "Foundation", msg!("Foundation Slab"), Icon::Floor),
    m("Structure", "Reinforcement", msg!("Area Reinforcement"), Icon::Rebar),
    m("Structure", "Reinforcement", msg!("Path Reinforcement"), Icon::Rebar),
    m("Structure", "Reinforcement", msg!("Fabric Area"), Icon::FillPatterns),
    m("Structure", "Reinforcement", msg!("Fabric Sheet"), Icon::Rectangle),
    m("Structure", "Reinforcement", msg!("Rebar Cover"), Icon::Offset),
    m("Structure", "Reinforcement", msg!("Rebar Coupler"), Icon::Connector),
    m("Structure", "Model", msg!("Model Text"), Icon::ModelText),
    m("Structure", "Model", msg!("Model Line"), Icon::Line),
    m("Structure", "Opening", msg!("Opening by Face"), Icon::PickFaces),
    m("Structure", "Opening", msg!("Wall Opening"), Icon::Wall),
    m("Structure", "Opening", msg!("Vertical Opening"), Icon::Shaft),
    m("Structure", "Work Plane", msg!("Show Work Plane"), Icon::ShowWorkPlane),
    m("Structure", "Work Plane", msg!("Viewer"), Icon::View3D),
    // Steel
    m("Steel", "Connection", msg!("Steel Connection"), Icon::Bolt),
    m("Steel", "Connection", msg!("Connection Automation"), Icon::Script),
    m("Steel", "Fabrication Elements", msg!("Plate"), Icon::Rectangle),
    m("Steel", "Fabrication Elements", msg!("Bolts"), Icon::Bolt),
    m("Steel", "Fabrication Elements", msg!("Welds"), Icon::Weld),
    m("Steel", "Modifiers", msg!("Corner Cut"), Icon::Fillet),
    m("Steel", "Modifiers", msg!("Cope Skewed"), Icon::Trim),
    m("Steel", "Modifiers", msg!("Shorten"), Icon::TrimSingle),
    m("Steel", "Modifiers", msg!("Contour Cut"), Icon::Polyline),
    m("Steel", "Parametric Cuts", msg!("Cope"), Icon::Trim),
    m("Steel", "Parametric Cuts", msg!("Miter"), Icon::Angular),
    m("Steel", "Parametric Cuts", msg!("Cut Through"), Icon::Cut),
    m("Steel", "Parametric Cuts", msg!("Cut By"), Icon::VoidForms),
    m("Steel", "Work Plane", msg!("Show Work Plane"), Icon::ShowWorkPlane),
    m("Steel", "Work Plane", msg!("Viewer"), Icon::View3D),
    // Precast
    m("Precast", "Segmentation", msg!("Split into Panels"), Icon::Split),
    m("Precast", "Connections", msg!("Mounting Parts"), Icon::Connector),
    m("Precast", "Reinforcement", msg!("Panel Reinforcement"), Icon::Rebar),
    m("Precast", "Reinforcement", msg!("Custom Fabric Sheet"), Icon::Rectangle),
    m("Precast", "Fabrication", msg!("Shop Drawings"), Icon::Sheet),
    m("Precast", "Fabrication", msg!("CAM Export"), Icon::Save),
    m("Precast", "Configuration", msg!("Precast Configuration"), Icon::Settings),
    m("Precast", "Precast Updates", msg!("Enable/Disable Updates"), Icon::Reload),
    // Systems
    m("Systems", "HVAC", msg!("Duct Placeholder"), Icon::Line),
    m("Systems", "HVAC", msg!("Duct Fitting"), Icon::Fitting),
    m("Systems", "HVAC", msg!("Duct Accessory"), Icon::Accessory),
    m("Systems", "HVAC", msg!("Convert to Flex Duct"), Icon::Spline),
    m("Systems", "HVAC", msg!("Flex Duct"), Icon::Spline),
    m("Systems", "HVAC", msg!("Diffuser"), Icon::Duct),
    m("Systems", "Fabrication", msg!("Fabrication Part"), Icon::Component),
    m("Systems", "Fabrication", msg!("Multi-Point Routing"), Icon::Polyline),
    m("Systems", "MEP Detailing", msg!("Ductwork Stiffener"), Icon::Duct),
    m("Systems", "P&ID Collaboration", msg!("P&ID Modeler"), Icon::Schedule),
    m("Systems", "Mechanical", msg!("Mechanical Equipment"), Icon::Equipment),
    m("Systems", "Mechanical", msg!("Mechanical Control Device"), Icon::Device),
    m("Systems", "Plumbing & Piping", msg!("Pipe Placeholder"), Icon::Line),
    m("Systems", "Plumbing & Piping", msg!("Parallel Pipes"), Icon::Offset),
    m("Systems", "Plumbing & Piping", msg!("Plumbing Equipment"), Icon::Equipment),
    m("Systems", "Plumbing & Piping", msg!("Sprinkler"), Icon::Fixture),
    m("Systems", "Electrical", msg!("Parallel Conduits"), Icon::Offset),
    m("Systems", "Electrical", msg!("Cable Tray Fitting"), Icon::Fitting),
    m("Systems", "Electrical", msg!("Conduit Fitting"), Icon::Fitting),
    m("Systems", "Model", msg!("Model Text"), Icon::ModelText),
    m("Systems", "Model", msg!("Model Line"), Icon::Line),
    m("Systems", "Work Plane", msg!("Show Work Plane"), Icon::ShowWorkPlane),
    m("Systems", "Work Plane", msg!("Viewer"), Icon::View3D),
    // Insert
    m("Insert", "Link", msg!("Link Topography"), Icon::FromMap),
    m("Insert", "Link", msg!("DWF Markup"), Icon::RevisionCloud),
    m("Insert", "Link", msg!("Decal"), Icon::Image),
    m("Insert", "Link", msg!("Coordination Model"), Icon::Link),
    m("Insert", "Import", msg!("Import gbXML"), Icon::ImportCad),
    m("Insert", "Load from Library", msg!("Load Online Family"), Icon::LoadFamily),
    m("Insert", "Load from Library", msg!("Load as Group"), Icon::ModelGroup),
    m("Insert", "Load from Library", msg!("Insert from File"), Icon::Open),
    // Annotate
    m("Annotate", "Detail", msg!("Detail Component"), Icon::Component),
    m("Annotate", "Text", msg!("Check Spelling"), Icon::Check),
    m("Annotate", "Text", msg!("Find/Replace"), Icon::Search),
    m("Annotate", "Tag", msg!("Beam Annotations"), Icon::Tag),
    m("Annotate", "Tag", msg!("Multi-Category"), Icon::Tag),
    m("Annotate", "Tag", msg!("Material Tag"), Icon::Tag),
    m("Annotate", "Tag", msg!("Area Tag"), Icon::Tag),
    m("Annotate", "Tag", msg!("Room Tag"), Icon::Tag),
    m("Annotate", "Tag", msg!("Space Tag"), Icon::Tag),
    m("Annotate", "Tag", msg!("Tread Number"), Icon::Stair),
    m("Annotate", "Tag", msg!("Multi-Rebar"), Icon::Rebar),
    m("Annotate", "Tag", msg!("Keynote"), Icon::Tag),
    m("Annotate", "Color Fill", msg!("Duct Legend"), Icon::Legend),
    m("Annotate", "Color Fill", msg!("Pipe Legend"), Icon::Legend),
    m("Annotate", "Color Fill", msg!("Color Fill Legend"), Icon::Legend),
    m("Annotate", "Symbols", msg!("Symbol"), Icon::Spot),
    m("Annotate", "Symbols", msg!("Span Direction"), Icon::SlopeArrow),
    m("Annotate", "Symbols", msg!("Beam Symbol"), Icon::Beam),
    m("Annotate", "Symbols", msg!("Stair Path"), Icon::Stair),
    m("Annotate", "Symbols", msg!("Area Symbol"), Icon::Rebar),
    m("Annotate", "Symbols", msg!("Path Symbol"), Icon::Rebar),
    m("Annotate", "Symbols", msg!("Fabric Symbol"), Icon::Rebar),
    m("Annotate", "Symbols", msg!("Rebar Symbol"), Icon::Rebar),
    // Analyze
    m("Analyze", "Structural Analytical Model", msg!("Analytical Member"), Icon::Line),
    m("Analyze", "Structural Analytical Model", msg!("Analytical Panel"), Icon::Rectangle),
    m("Analyze", "Structural Analytical Model", msg!("Analytical Link"), Icon::Link),
    m("Analyze", "Structural Analytical Model", msg!("Boundary Conditions"), Icon::Footing),
    m("Analyze", "Structural Analytical Model", msg!("Loads"), Icon::Load),
    m("Analyze", "Structural Analytical Model", msg!("Analytical Automation"), Icon::Script),
    m("Analyze", "Spaces & Zones", msg!("Space"), Icon::Room),
    m("Analyze", "Spaces & Zones", msg!("Space Separator"), Icon::RoomSeparator),
    m("Analyze", "Spaces & Zones", msg!("Space Tag"), Icon::Tag),
    m("Analyze", "Spaces & Zones", msg!("Space Naming"), Icon::Text),
    m("Analyze", "Spaces & Zones", msg!("Zone"), Icon::Room),
    m("Analyze", "Reports & Schedules", msg!("Duct Pressure Loss Report"), Icon::Schedule),
    m("Analyze", "Reports & Schedules", msg!("Pipe Pressure Loss Report"), Icon::Schedule),
    m("Analyze", "Check Systems", msg!("Check Duct Systems"), Icon::Check),
    m("Analyze", "Check Systems", msg!("Check Pipe Systems"), Icon::Check),
    m("Analyze", "Check Systems", msg!("Check Circuits"), Icon::Check),
    m("Analyze", "Check Systems", msg!("Show Disconnects"), Icon::Connector),
    m("Analyze", "Color Fill", msg!("Duct Legend"), Icon::Legend),
    m("Analyze", "Color Fill", msg!("Pipe Legend"), Icon::Legend),
    m("Analyze", "Color Fill", msg!("Color Fill Legend"), Icon::Legend),
    m("Analyze", "Energy Optimization", msg!("Energy Settings"), Icon::Settings),
    m("Analyze", "Energy Optimization", msg!("Create Energy Model"), Icon::Mass),
    m("Analyze", "Energy Optimization", msg!("Generate"), Icon::Reload),
    m("Analyze", "Energy Optimization", msg!("Optimize"), Icon::Check),
    m("Analyze", "Carbon Insights", msg!("Analyze Carbon"), Icon::Check),
    m("Analyze", "Carbon Insights", msg!("View Carbon"), Icon::Visibility),
    m("Analyze", "Electrical Analysis", msg!("Load Areas"), Icon::Room),
    m("Analyze", "Electrical Analysis", msg!("Area Based Load Boundary"), Icon::RoomSeparator),
    m("Analyze", "Electrical Analysis", msg!("Electrical Analytical Loads"), Icon::Wire),
    m("Analyze", "Route Analysis", msg!("Path of Travel"), Icon::Polyline),
    m("Analyze", "Route Analysis", msg!("Multiple Paths"), Icon::Polyline),
    m("Analyze", "Route Analysis", msg!("One Way"), Icon::Line),
    m("Analyze", "Route Analysis", msg!("People Content"), Icon::Component),
    m("Analyze", "Route Analysis", msg!("Reveal Obstacles"), Icon::Visibility),
    m("Analyze", "Work Plane", msg!("Show Work Plane"), Icon::ShowWorkPlane),
    m("Analyze", "Work Plane", msg!("Viewer"), Icon::View3D),
    m("Analyze", "Structural Analysis", msg!("Results Manager"), Icon::Schedule),
    m("Analyze", "Structural Analysis", msg!("Results Explorer"), Icon::Search),
    // Massing & Site
    m("Massing & Site", "Conceptual Mass", msg!("Place Mass"), Icon::Mass),
    m("Massing & Site", "Conceptual Mass", msg!("3D Sketch"), Icon::Spline),
    m("Massing & Site", "Model by Face", msg!("Curtain System by Face"), Icon::PickFaces),
    m("Massing & Site", "Model by Face", msg!("Toposolid by Face"), Icon::PickFaces),
    m("Massing & Site", "Model Site", msg!("Toposolid"), Icon::FromMap),
    m("Massing & Site", "Model Site", msg!("Site Component"), Icon::Component),
    m("Massing & Site", "Model Site", msg!("Parking Component"), Icon::Component),
    m("Massing & Site", "Model Site", msg!("Label Contours"), Icon::Text),
    m("Massing & Site", "Analysis", msg!("Graded Region"), Icon::FilledRegion),
    // Collaborate
    m("Collaborate", "Communicate", msg!("Editing Requests"), Icon::Cowork),
    m("Collaborate", "Manage Collaboration", msg!("Collaborate in Cloud"), Icon::Link),
    m("Collaborate", "Manage Collaboration", msg!("Worksets"), Icon::Options),
    m("Collaborate", "Manage Collaboration", msg!("Active Workset"), Icon::Options),
    m("Collaborate", "Manage Collaboration", msg!("Gray Inactive Workset Graphics"), Icon::Halftone),
    m("Collaborate", "Synchronize", msg!("Synchronize with Central"), Icon::Reload),
    m("Collaborate", "Synchronize", msg!("Reload Latest"), Icon::Reload),
    m("Collaborate", "Synchronize", msg!("Relinquish All Mine"), Icon::Undo),
    m("Collaborate", "Manage Models", msg!("Worksharing Monitor"), Icon::Visibility),
    m("Collaborate", "Manage Models", msg!("Show History"), Icon::Schedule),
    m("Collaborate", "Manage Models", msg!("Restore Backup"), Icon::Open),
    m("Collaborate", "Manage Models", msg!("Publish Settings"), Icon::Settings),
    m("Collaborate", "Coordinate", msg!("Copy/Monitor"), Icon::Copy),
    m("Collaborate", "Coordinate", msg!("Coordination Review"), Icon::Check),
    m("Collaborate", "Coordinate", msg!("Coordination Settings"), Icon::Settings),
    m("Collaborate", "Coordinate", msg!("Reconcile Hosting"), Icon::Attach),
    m("Collaborate", "Coordinate", msg!("Coordination Model Changes"), Icon::Check),
    m("Collaborate", "Share", msg!("Shared Views"), Icon::View3D),
    // View
    m("View", "Graphics", msg!("Show Hidden Lines"), Icon::Visibility),
    m("View", "Graphics", msg!("Remove Hidden Lines"), Icon::Visibility),
    m("View", "Graphics", msg!("Cut Profile"), Icon::EditProfile),
    m("View", "Presentation", msg!("Render"), Icon::Camera),
    m("View", "Presentation", msg!("Cloud Rendering"), Icon::Camera),
    m("View", "Create", msg!("Plan Views"), Icon::Plan),
    m("View", "Create", msg!("Drafting View"), Icon::DetailView),
    m("View", "Sheet Composition", msg!("Revisions"), Icon::RevisionCloud),
    m("View", "Sheet Composition", msg!("Guide Grid"), Icon::Grid),
    m("View", "Sheet Composition", msg!("Matchline"), Icon::Split),
    m("View", "Sheet Composition", msg!("View Reference"), Icon::Link),
    m("View", "Sheet Composition", msg!("Viewports"), Icon::PlaceView),
    m("View", "Windows", msg!("Switch Windows"), Icon::Tile),
    // Manage
    m("Manage", "Settings", msg!("Parameters Service"), Icon::Parameters),
    m("Manage", "Settings", msg!("Global Parameters"), Icon::Parameters),
    m("Manage", "Settings", msg!("Transfer Project Standards"), Icon::Copy),
    m("Manage", "Settings", msg!("Structural Settings"), Icon::Settings),
    m("Manage", "Settings", msg!("Panel Schedule Templates"), Icon::Schedule),
    m("Manage", "Project Location", msg!("Publish Coordinates"), Icon::Coordinates),
    m("Manage", "Project Location", msg!("Relocate Project"), Icon::Move),
    m("Manage", "Project Location", msg!("Rotate True North"), Icon::Rotate),
    m("Manage", "Design Options", msg!("Add to Set"), Icon::AddToGroup),
    m("Manage", "Design Options", msg!("Pick to Edit"), Icon::Edit),
    m("Manage", "Generative Design", msg!("Create Study"), Icon::Options),
    m("Manage", "Generative Design", msg!("Explore Outcomes"), Icon::Search),
    m("Manage", "Manage Project", msg!("Decal Types"), Icon::Image),
    m("Manage", "Manage Project", msg!("Starting View"), Icon::Home),
    m("Manage", "Selection", msg!("Save Selection"), Icon::Save),
    m("Manage", "Selection", msg!("Load Selection"), Icon::Open),
    m("Manage", "Selection", msg!("Edit Selection"), Icon::Edit),
    m("Manage", "Inquiry", msg!("Warnings"), Icon::Check),
    m("Manage", "Visual Programming", msg!("Visual Programming"), Icon::Code),
    m("Manage", "Visual Programming", msg!("Script Player"), Icon::Player),
    // Add-Ins
    m("Add-Ins", "Transmit", msg!("Transmit Model"), Icon::Save),
    // Modify
    m("Modify", "Geometry", msg!("Cope"), Icon::Trim),
    m("Modify", "Geometry", msg!("Cut Geometry"), Icon::Cut),
    m("Modify", "Geometry", msg!("Join Geometry"), Icon::Attach),
    m("Modify", "Geometry", msg!("Wall Joins"), Icon::Wall),
    m("Modify", "Geometry", msg!("Beam/Column Joins"), Icon::Beam),
    m("Modify", "Geometry", msg!("Split Face"), Icon::Split),
    m("Modify", "Controls", msg!("Activate Controls"), Icon::Modify),
    s("Modify", "Modify", msg!("Array"), Icon::Copy),
    s("Modify", "Modify", msg!("Split with Gap"), Icon::Split),
    s("Modify", "Modify", msg!("Align/Distribute"), Icon::Align),
    m("Modify", "Measure", msg!("Measure Along an Element"), Icon::Measure),
    m("Modify", "Create", msg!("Create Assembly"), Icon::CreateGroup),
    m("Modify", "Create", msg!("Create Parts"), Icon::Split),
];

/// The missing tools of `tab`'s panel `panel`, in order.
pub(crate) fn of(tab: &str, panel: &str) -> impl Iterator<Item = &'static Missing> {
    let (tab, panel) = (tab.to_string(), panel.to_string());
    MISSING.iter().filter(move |m| m.tab == tab && m.panel == panel)
}

/// A missing tool's greyed button, big; its tooltip says it is not available yet. A narrow window hands it over first.
pub(crate) fn button(ui: &mut Ui, m: &Missing) {
    ribbon::spare_next();
    let r = ui.add_enabled_ui(false, |ui| crate::big_button(ui, m.icon, m.label, false, NOT_YET)).inner;
    r.on_disabled_hover_text(format!("{}: {}", t(m.label), t(NOT_YET)));
}

/// A missing tool's greyed button, stacked three high with its name beside its icon, for a panel of small buttons.
pub(crate) fn stacked_button(ui: &mut Ui, m: &Missing) {
    ribbon::spare_next();
    let r = ui.add_enabled_ui(false, |ui| crate::stacked_button(ui, m.icon, m.label, false, NOT_YET)).inner;
    r.on_disabled_hover_text(format!("{}: {}", t(m.label), t(NOT_YET)));
}

/// The missing tools of `tab`'s panel `panel`, drawn inside it after the tools it has: the big ones, then the small ones
/// stacked three high.
pub(crate) fn tools(ui: &mut Ui, tab: &str, panel: &str) {
    for m in of(tab, panel).filter(|m| !m.small) {
        button(ui, m);
    }
    let small: Vec<&Missing> = of(tab, panel).filter(|m| m.small).collect();
    for column in small.chunks(3) {
        crate::stacked(ui, |ui| {
            for m in column {
                stacked_button(ui, m);
            }
        });
    }
}

/// A panel with no tool BIMCraft has yet: the missing tools [`crate::ribbon::panel`] draws in it alone.
pub(crate) fn panel(ui: &mut Ui, title: &'static str) {
    crate::panel(ui, title, |_| {});
}
