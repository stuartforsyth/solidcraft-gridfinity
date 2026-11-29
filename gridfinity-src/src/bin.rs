//! The bin.
//!
//! A replay of the command sequence proved by hand in Phase 0 and kept as
//! `reference/bin-2x1x3.sc`. The order is not arbitrary:
//!
//! * the **body prism comes before the feet**, because patterning feet onto
//!   nothing leaves every copy a loose body;
//! * holes are **extrude-cuts over a patterned sketch**, never `solid.hole`,
//!   which does not follow a parametric sketch;
//! * nothing is a fillet, so there are **no edge or face picks anywhere** —
//!   every radius is a rounded-rectangle corner, and a 45 degree taper grows it
//!   by exactly the right amount on its own.
//!
//! Every expression is a template: `{name}` is this object's parameter, filled
//! in by its `Scope`, so a second bin in the same design reads `bin2_*`
//! throughout and collides with nothing. Every sketch coordinate carries `{x0}`
//! or `{y0}`, which is what keeps objects out of each other's way.

use serde_json::json;

use crate::emit::{p, switched_by, Body, Design, Dir, Op, Param, Runner, Taper, MM, UNITLESS};
use crate::params::Bin;
use crate::scope::{self, Existing, Kind, Plan};
use crate::spec;
use crate::BuildError;

fn n(v: f64) -> String {
    // Short, exact decimals: these land in the parameters table where a user
    // reads them.
    format!("{v}")
}

/// The constants every Gridfinity object in the design shares. Added only when
/// the design does not already have them, so a bin made beside an existing
/// baseplate inherits the same grid rather than arguing with it.
fn shared() -> Vec<Param> {
    vec![
        p("pitch", n(spec::PITCH), MM,
          "Gridfinity grid pitch. Spec, agreed by every source. Shared by every Gridfinity object in this design, so a bin and its baseplate cannot disagree about the grid."),
        p("unit_h", n(spec::UNIT_H), MM,
          "One height unit. Spec. Shared by every Gridfinity object in this design."),
    ]
}

/// Every parameter, in dependency order. This *is* the product: the dialog
/// seeds these, and the parameters table is where the model gets edited.
fn parameters(b: &Bin, at: &Plan) -> Vec<Param> {
    vec![
        p("grid_x", b.grid_x.to_string(), UNITLESS,
          "Cells along X. Drives the foot and hole pattern counts directly.").fav(),
        p("grid_y", b.grid_y.to_string(), UNITLESS, "Cells along Y.").fav(),
        p("grid_z", b.grid_z.to_string(), UNITLESS,
          "Height units of 7 mm. The total height is grid_z*unit_h + base_offset; the stacking lip does not add to it.").fav(),
        p("x0", n(at.x0), MM,
          "Where this bin sits along X. Each Gridfinity object is made by its own action and they would otherwise all start at the origin, so a new one is placed clear of what is already here. Move it by editing this.").fav(),
        p("y0", n(at.y0), MM, "Where this bin sits along Y.").fav(),
        p("clearance", n(spec::CLEARANCE), MM,
          "Total gap between a bin and its grid cell, taken off ONCE per bin, not per cell. A fit allowance, not spec: the written sources give 0.5, a real generator uses 0.62."),
        p("corner_r", n(spec::CORNER_R), MM,
          "Outer corner radius at the top of the foot. Spec. NOT the baseplate's 4.0 — they are different numbers, measured."),
        p("foot_c1", n(spec::FOOT_C1), MM, "Foot bottom chamfer, 45 deg. Spec."),
        p("foot_wall", n(spec::FOOT_WALL), MM, "Foot straight section. Spec."),
        p("foot_c2", n(spec::FOOT_C2), MM, "Foot top flare, 45 deg. Spec."),
        p("foot_h", "{foot_c1} + {foot_wall} + {foot_c2}", MM, "DERIVED 4.75. Do not edit."),
        p("stack_gap", n(spec::STACK_GAP), MM,
          "How far the foot stands proud of a baseplate pocket: foot 4.75 against pocket 4.65."),
        p("base_offset", "{foot_h} + {stack_gap}", MM,
          "DERIVED 4.85. The constant in the measured total height, 7n + 4.85. Do not edit."),
        p("cell", "{pitch} - {clearance}", MM, "DERIVED. One cell's outer square. Do not edit."),
        p("foot_mid", "{cell} - 2*{foot_c2}", MM, "DERIVED. Square at the top of the bottom chamfer. Do not edit."),
        p("foot_bot", "{foot_mid} - 2*{foot_c1}", MM, "DERIVED. Square at the very bottom. Do not edit."),
        p("r_mid", "{corner_r} - {foot_c2}", MM,
          "DERIVED. The radius follows the chamfer; it is not an independent number. Do not edit."),
        p("r_bot", "{r_mid} - {foot_c1}", MM, "DERIVED. Do not edit."),
        p("span_x", "{grid_x}*{pitch} - {clearance}", MM,
          "DERIVED. The footprint along X. Placing the next object reads this. Do not edit."),
        p("span_y", "{grid_y}*{pitch} - {clearance}", MM, "DERIVED. The footprint along Y. Do not edit."),
        p("body_h", "{grid_z}*{unit_h} + {base_offset}", MM,
          "DERIVED. Total external height, and the top of the walls. A bin built to grid_z*unit_h alone would be 4.85 mm short and would not stack. Do not edit."),
        p("wall", n(b.wall), MM, "Outer wall thickness.").fav(),
        p("div_t", n(spec::default::DIVIDER), MM, "Divider thickness."),
        p("floor_h", "{unit_h}", MM, "Inside floor height: one height unit above the bottom."),
        p("inside_r", n(spec::default::INSIDE_R), MM,
          "Compartment corner radius. Comes free from the rounded rectangle, so there is no fillet feature and no edge pick."),
        p("div_x", b.div_x.to_string(), UNITLESS, "Compartments along X.").fav(),
        p("div_y", b.div_y.to_string(), UNITLESS, "Compartments along Y.").fav(),
        p("inner_x", "{span_x} - 2*{wall}", MM, "DERIVED. Do not edit."),
        p("inner_y", "{span_y} - 2*{wall}", MM, "DERIVED. Do not edit."),
        p("comp_w", "({inner_x} - ({div_x} - 1)*{div_t})/{div_x}", MM,
          "DERIVED. One compartment along X. Do not edit."),
        p("comp_d", "({inner_y} - ({div_y} - 1)*{div_t})/{div_y}", MM,
          "DERIVED. One compartment along Y. Do not edit."),
        p("comp_px", "({inner_x} + {div_t})/{div_x}", MM, "DERIVED. Compartment pitch along X. Do not edit."),
        p("comp_py", "({inner_y} + {div_t})/{div_y}", MM, "DERIVED. Compartment pitch along Y. Do not edit."),
        p("base_holes", b.base_holes.to_string(), UNITLESS,
          "0 none, 1 magnet, 2 magnet and screw. Switches the hole cuts through configuration rules.").fav(),
        p("mag_d", n(b.magnet_d), MM,
          "Magnet POCKET diameter. A press fit, so it depends on your printer and filament: sources give 6.2 and 6.5 for a 6 mm magnet."),
        p("mag_depth", n(b.magnet_depth), MM, "Magnet pocket depth."),
        p("mag_offset", "{pitch}/2 - 8", MM,
          "DERIVED 13. Magnet centre from the cell centre, in X and Y. Do not edit."),
        p("screw_d", n(spec::default::SCREW_D), MM, "M3 screw hole."),
        p("screw_depth", n(spec::default::SCREW_DEPTH), MM,
          "Screw hole depth, measured from the bottom face."),
        p("slit", n(spec::default::SLIT), MM,
          "Sequential-bridging layer height: two layers this thick let the screw hole print over the magnet pocket without support. One layer of your slicer's height is the usual value."),
        p("slit_gap", n(spec::default::SLIT_GAP), MM,
          "How much wider the slit is than the screw hole, in total. MEASURED from SolidCraft's own bridge construction, not from any written source: 0.01 mm each side. DIMENSIONS.md 4a."),
        p("slit_w", "{screw_d} + {slit_gap}", MM,
          "DERIVED. The slot's width and the square's side. Do not edit."),
        p("slit_xe", "sqrt({mag_d}*{mag_d} - {slit_w}*{slit_w})/2", MM,
          "DERIVED. Where the slot's straight sides meet the pocket wall, so its ends follow that wall rather than cutting straight across. Do not edit."),

        // The stacking lip. Its socket IS the foot profile, because the socket
        // is what the next bin's foot drops into, so almost nothing here is a
        // number of its own.
        p("stacking_lip", b.stacking_lip.to_string(), UNITLESS,
          "0 none, 1 the stacking profile. Switches the lip features through configuration rules.").fav(),
        p("lip_c1", "{foot_c1}", MM,
          "DERIVED from the foot: the lip's socket is the foot profile, because that is what the next bin's foot drops into. Do not edit."),
        p("lip_wall", "{foot_wall}", MM, "DERIVED from the foot. Do not edit."),
        p("lip_c2", "{foot_c2}", MM, "DERIVED from the foot. Do not edit."),
        p("lip_land", n(spec::LIP_LAND), MM,
          "Flat left at the tip instead of a knife edge. A real bin rounds it by 0.1; a flat prints the same and avoids a degenerate top face."),
        p("lip_vert", n(spec::LIP_VERT), MM,
          "The lip's vertical section below the socket. Measured; equal to the wall here, but not assumed to be tied to it."),
        p("lip_inset", "{lip_c1} + {lip_c2}", MM,
          "DERIVED. How far the lip reaches in at its deepest. Do not edit."),
        p("lip_taper", "{lip_inset} - {wall}", MM,
          "DERIVED. The 45 deg transition from the wall out to the lip's deepest inset, which is what makes the overhang printable. Do not edit."),
        p("lip_top", "{lip_c2} - {lip_land}", MM, "DERIVED. The top chamfer, cut short by the land. Do not edit."),
        p("lip_region", "{lip_top} + {lip_wall} + {lip_c1} + {lip_vert} + {lip_taper}", MM,
          "DERIVED. How far the lip reaches down the wall. Do not edit."),
        p("lip_z0", "{body_h} - {lip_region}", MM, "DERIVED. Where the lip leaves the plain wall. Do not edit."),
        p("lip_z1", "{lip_z0} + {lip_taper}", MM, "DERIVED. Do not edit."),
        p("lip_z2", "{lip_z1} + {lip_vert}", MM, "DERIVED. Bottom of the foot socket. Do not edit."),
        p("lip_z3", "{lip_z2} + {lip_c1}", MM, "DERIVED. Do not edit."),
        p("lip_z4", "{lip_z3} + {lip_wall}", MM, "DERIVED. Do not edit."),

        p("thin_inset", n(spec::THIN_INSET), MM,
          "How far the THIN lip reaches in at its deepest. Measured. A different shape from the default lip, not a trimmed one — and the one the written sources actually describe."),
        p("thin_wall", n(spec::THIN_WALL), MM,
          "The thin lip's vertical section. Measured; the same 1.8 as the default lip's, but measured separately rather than assumed to be the same number."),
        p("thin_taper", "{thin_inset} - {wall}", MM,
          "DERIVED 0.75. The thin lip's 45 deg chamfer off the wall, which is also its whole approach — there is no vertical below its socket. Measured as 0.750, which confirms the derivation. Do not edit."),
        p("thin_top", "{thin_inset} - {lip_land}", MM,
          "DERIVED 1.85. The flare, cut short by the land. At 45 deg its full height is the inset itself, measured as 1.950. Do not edit."),
        p("thin_region", "{thin_taper} + {thin_wall} + {thin_top}", MM,
          "DERIVED 4.4. How far the thin lip reaches down the wall, against the default's 7.6. Do not edit."),
        p("thin_z0", "{body_h} - {thin_region}", MM,
          "DERIVED. Where the thin lip leaves the plain wall. Higher than lip_z0, because the thin lip is shorter. Do not edit."),
        p("thin_z1", "{thin_z0} + {thin_taper}", MM, "DERIVED. Bottom of the thin socket. Do not edit."),
        p("thin_z2", "{thin_z1} + {thin_wall}", MM, "DERIVED. Do not edit."),

        p("stack_room", n(spec::STACK_ROOM), MM,
          "How far the scoop and the label shelf stop under the lip, clear of the feet of a bin stacked on top."),
        p("inner_top", "{lip_z0} - {stack_room}", MM,
          "DERIVED. The highest anything inside the bin may reach. Applies whether or not the lip is on, because nothing may depend on a toggle, which also keeps a lipped and a lipless bin interchangeable. Do not edit."),

        p("scoop", u32::from(b.scoop).to_string(), UNITLESS,
          "0 off, 1 on. Switches the scoop through configuration rules.").fav(),
        p("scoop_r", n(spec::default::SCOOP_R), MM, "Scoop radius."),
        p("scoop_eff", "min({scoop_r}, {inner_top} - {floor_h})", MM,
          "DERIVED and CLAMPED: a 21 mm scoop cannot fit a shorter interior, so a short bin gets the biggest that does. Do not edit."),
        p("label_shelf", u32::from(b.label_shelf).to_string(), UNITLESS,
          "0 off, 1 on. Switches the label shelf through configuration rules.").fav(),
        p("shelf_w", n(spec::default::SHELF_W), MM, "Label shelf width into the compartment."),
        p("shelf_t", n(spec::default::SHELF_T), MM, "Label shelf vertical thickness."),
        p("shelf_back", "{wall} + {comp_d}", MM,
          "DERIVED. The compartment's back wall, where the shelf hangs. Do not edit."),
        p("shelf_eff", "min({shelf_w}, {inner_top} - {shelf_t} - {floor_h})", MM,
          "DERIVED and CLAMPED: the 45 deg underside drops by the shelf's own width, so on a short bin it would run below the floor. Do not edit."),
    ]
}

/// Builds the bin and returns what it made, for the entry's reply.
pub fn build<R: Runner>(runner: &mut R, b: &Bin) -> Result<(u32, usize), BuildError> {
    let mut d = Design::new(runner);
    let existing: Vec<Existing> = d.existing_parameters()?;
    let at = scope::plan(&existing, Kind::Bin);
    d.enter(at.scope.clone());

    d.stage(0.0, "working out the dimensions")?;
    d.shared_params(&existing, &shared())?;
    d.params(&parameters(b, &at))?;

    d.stage(0.04, "the body")?;

    // The body prism first: the feet need something to fuse to.
    d.rrect(
        "Body outline",
        "{foot_h}",
        ("{x0}", "{y0}"),
        ("{x0} + {span_x}", "{y0} + {span_y}"),
        "{corner_r}",
    )?;
    d.extrude(
        "Body",
        "Body outline",
        "{body_h} - {foot_h}",
        Taper::None,
        Op::New,
        Body::New,
    )?;

    d.stage(0.08, "the feet")?;

    // One foot: chamfer, wall, flare. Each a 45 degree taper of a rounded
    // rectangle, which grows the corner radius 0.8 -> 1.6 -> 3.75 by itself.
    // The first one warns that it does not touch the body yet; the wall and
    // flare close the gap, and the warning is expected.
    let lo = (
        "{x0} + ({cell} - {foot_bot})/2",
        "{y0} + ({cell} - {foot_bot})/2",
    );
    let hi = (
        "{x0} + ({cell} + {foot_bot})/2",
        "{y0} + ({cell} + {foot_bot})/2",
    );
    d.rrect("Foot bottom", "0*{pitch}", lo, hi, "{r_bot}")?;
    d.extrude(
        "Foot chamfer",
        "Foot bottom",
        "{foot_c1}",
        Taper::Out,
        Op::Join,
        Body::Own,
    )?;
    let mlo = (
        "{x0} + ({cell} - {foot_mid})/2",
        "{y0} + ({cell} - {foot_mid})/2",
    );
    let mhi = (
        "{x0} + ({cell} + {foot_mid})/2",
        "{y0} + ({cell} + {foot_mid})/2",
    );
    d.rrect("Foot middle", "{foot_c1}", mlo, mhi, "{r_mid}")?;
    d.extrude(
        "Foot wall",
        "Foot middle",
        "{foot_wall}",
        Taper::None,
        Op::Join,
        Body::Own,
    )?;
    d.rrect(
        "Foot flare base",
        "{foot_c1} + {foot_wall}",
        mlo,
        mhi,
        "{r_mid}",
    )?;
    d.extrude(
        "Foot flare",
        "Foot flare base",
        "{foot_c2}",
        Taper::Out,
        Op::Join,
        Body::Own,
    )?;
    d.grid(
        "Foot grid",
        &["Foot chamfer", "Foot wall", "Foot flare"],
        "{grid_x}",
        "{pitch}",
        "{grid_y}",
        "{pitch}",
    )?;

    d.stage(0.30, "the compartments")?;

    // The interior. The compartment's rounded corners ARE the inside fillet.
    d.rrect(
        "Compartment",
        "{body_h}",
        ("{x0} + {wall}", "{y0} + {wall}"),
        ("{x0} + {wall} + {comp_w}", "{y0} + {wall} + {comp_d}"),
        "{inside_r}",
    )?;
    d.extrude_dir(
        "Compartment cut",
        "Compartment",
        "{body_h} - {floor_h}",
        Dir::Down,
        Taper::None,
        Op::Cut,
        Body::Own,
    )?;
    d.grid(
        "Compartment grid",
        &["Compartment cut"],
        "{div_x}",
        "{comp_px}",
        "{div_y}",
        "{comp_py}",
    )?;

    d.stage(0.48, "magnet and screw holes")?;

    // Base holes, as extrude-cuts over patterned sketches.
    let centres = |off: &str| -> Vec<(String, String)> {
        let lo_x = format!("{{x0}} + {{cell}}/2 - {off}");
        let hi_x = format!("{{x0}} + {{cell}}/2 + {off}");
        let lo_y = format!("{{y0}} + {{cell}}/2 - {off}");
        let hi_y = format!("{{y0}} + {{cell}}/2 + {off}");
        vec![
            (lo_x.clone(), lo_y.clone()),
            (hi_x.clone(), lo_y.clone()),
            (lo_x, hi_y.clone()),
            (hi_x, hi_y),
        ]
    };
    d.circle_grid(
        "Magnet pockets",
        "0*{pitch}",
        &centres("{mag_offset}"),
        "{mag_d}",
        "{grid_x}",
        "{pitch}",
        "{grid_y}",
        "{pitch}",
    )?;
    let magnet = d.extrude(
        "Magnet pocket cut",
        "Magnet pockets",
        "{mag_depth}",
        Taper::None,
        Op::Cut,
        Body::Own,
    )?;
    d.circle_grid(
        "Screw holes",
        "0*{pitch}",
        &centres("{mag_offset}"),
        "{screw_d}",
        "{grid_x}",
        "{pitch}",
        "{grid_y}",
        "{pitch}",
    )?;
    let screw = d.extrude(
        "Screw hole cut",
        "Screw holes",
        "{screw_depth}",
        Taper::None,
        Op::Cut,
        Body::Own,
    )?;

    d.stage(0.56, "the printable slit")?;

    // The printable slit: two bridging layers between the magnet pocket's floor
    // and the screw hole, so the step from pocket to hole prints without
    // support. The slot first, then a square, which is Gridfinity's sequential
    // bridging — and the shape SolidCraft's own `solid.hole` `bridge` builds,
    // measured rather than guessed (DIMENSIONS.md 4a).
    //
    // Both are extrude-cuts over a patterned sketch, like the holes: a
    // `solid.hole` would not follow the pattern.
    let slit_centres = centres("{mag_offset}");

    // The slot: two straight sides a slit-width apart, closed at each end by an
    // arc of the pocket wall.
    d.sketch_xy("Slit slots", "{mag_depth}")?;
    let mut slot_ids: Vec<String> = Vec::new();
    for (i, (cx, cy)) in slit_centres.iter().enumerate() {
        let (lo_y, hi_y) = (
            format!("({cy}) - {{slit_w}}/2"),
            format!("({cy}) + {{slit_w}}/2"),
        );
        let (lo_x, hi_x) = (
            format!("({cx}) - {{slit_xe}}"),
            format!("({cx}) + {{slit_xe}}"),
        );
        // Counter-clockwise: the near side, the far arc, the far side, the near
        // arc. `sketch.arc.center_point` goes counter-clockwise from start.
        let (bottom, top) = (format!("l{}", 2 * i + 1), format!("l{}", 2 * i + 2));
        d.line(
            json!([[&lo_x, &lo_y], [&hi_x, &lo_y]]),
            false,
            Some(json!([&bottom])),
        )?;
        d.arc(
            json!([cx, cy]),
            json!([&hi_x, &lo_y]),
            json!([&hi_x, &hi_y]),
        )?;
        d.line(
            json!([[&hi_x, &hi_y], [&lo_x, &hi_y]]),
            false,
            Some(json!([&top])),
        )?;
        d.arc(
            json!([cx, cy]),
            json!([&lo_x, &hi_y]),
            json!([&lo_x, &lo_y]),
        )?;
        slot_ids.extend([
            bottom,
            top,
            format!("a{}", 2 * i + 1),
            format!("a{}", 2 * i + 2),
        ]);
    }
    d.sketch_grid(&slot_ids, "{grid_x}", "{pitch}", "{grid_y}", "{pitch}")?;
    d.finish_sketch()?;
    let slit_slot = d.extrude(
        "Slit slot cut",
        "Slit slots",
        "{slit}",
        Taper::None,
        Op::Cut,
        Body::Own,
    )?;

    // The square above it, which bridges across the slot.
    d.sketch_xy("Slit squares", "{mag_depth} + {slit}")?;
    let mut square_ids: Vec<String> = Vec::new();
    for (i, (cx, cy)) in slit_centres.iter().enumerate() {
        let lo_x = format!("({cx}) - {{slit_w}}/2");
        let hi_x = format!("({cx}) + {{slit_w}}/2");
        let lo_y = format!("({cy}) - {{slit_w}}/2");
        let hi_y = format!("({cy}) + {{slit_w}}/2");
        let ids: Vec<String> = (1..=4).map(|k| format!("l{}", 4 * i + k)).collect();
        d.line(
            json!([
                [&lo_x, &lo_y],
                [&hi_x, &lo_y],
                [&hi_x, &hi_y],
                [&lo_x, &hi_y]
            ]),
            true,
            Some(json!(ids)),
        )?;
        square_ids.extend(ids);
    }
    d.sketch_grid(&square_ids, "{grid_x}", "{pitch}", "{grid_y}", "{pitch}")?;
    d.finish_sketch()?;
    let slit_square = d.extrude(
        "Slit square cut",
        "Slit squares",
        "{slit}",
        Taper::None,
        Op::Cut,
        Body::Own,
    )?;

    // Switch the slit off *now* rather than with everything else at the end.
    // The features have to exist either way -- a rule cannot drive a feature
    // that was never created, and leaving it out would make `base_holes` 3
    // silently do nothing later. But every feature after this one takes a
    // boolean against the body, and against a body carrying four slit voids
    // per cell those booleans cost real time: on a 6x6x6 bin, suppressing here
    // rather than at the end is worth about a third of the whole build.
    if b.base_holes < 3 {
        d.suppress_now(&["Slit slot cut", "Slit square cut"])?;
    }

    d.stage(0.66, "the scoop")?;

    // The scoop: a 45-degree-tangent arc filling the floor/front-wall corner,
    // swept across the compartment. A YZ profile, so its sketch x is world Y
    // and the sketch's own offset is a world X.
    d.sketch_yz("Scoop profile", "{x0} + {wall}")?;
    d.line(
        json!([
            ["{y0} + {wall}", "{floor_h}"],
            ["{y0} + {wall}", "{floor_h} + {scoop_eff}"]
        ]),
        false,
        Some(json!(["l1"])),
    )?;
    d.arc(
        json!(["{y0} + {wall} + {scoop_eff}", "{floor_h} + {scoop_eff}"]),
        json!("l1.end"),
        json!(["{y0} + {wall} + {scoop_eff}", "{floor_h}"]),
    )?;
    d.line(json!(["a1.end", "l1.start"]), false, None)?;
    d.finish_sketch()?;
    let scoop = d.extrude(
        "Scoop",
        "Scoop profile",
        "{comp_w}",
        Taper::None,
        Op::Join,
        Body::Own,
    )?;
    let scoop_grid = d.grid(
        "Scoop grid",
        &["Scoop"],
        "{div_x}",
        "{comp_px}",
        "{div_y}",
        "{comp_py}",
    )?;

    d.stage(0.74, "the label shelf")?;

    // The label shelf: hung off the back wall with a 45 degree underside, which
    // is what lets it print without support.
    d.sketch_yz("Label shelf profile", "{x0} + {wall}")?;
    d.line(
        json!([
            ["{y0} + {shelf_back}", "{inner_top}"],
            ["{y0} + {shelf_back} - {shelf_eff}", "{inner_top}"],
            [
                "{y0} + {shelf_back} - {shelf_eff}",
                "{inner_top} - {shelf_t}"
            ],
            [
                "{y0} + {shelf_back}",
                "{inner_top} - {shelf_t} - {shelf_eff}"
            ]
        ]),
        true,
        None,
    )?;
    d.finish_sketch()?;
    let shelf = d.extrude(
        "Label shelf",
        "Label shelf profile",
        "{comp_w}",
        Taper::None,
        Op::Join,
        Body::Own,
    )?;
    let shelf_grid = d.grid(
        "Label shelf grid",
        &["Label shelf"],
        "{div_x}",
        "{comp_px}",
        "{div_y}",
        "{comp_py}",
    )?;

    d.stage(0.82, "the stacking lip")?;

    // The stacking lip: a slab refilling the top of the interior, with the
    // socket cut back out of it. A join rather than a cut, because a
    // `drive_parameter` rule does not fire on a parameter change, so no other
    // feature's dimensions may depend on the lip being there.
    d.rrect(
        "Lip slab outline",
        "{lip_z0}",
        ("{x0}", "{y0}"),
        ("{x0} + {span_x}", "{y0} + {span_y}"),
        "{corner_r}",
    )?;
    let lip_slab = d.extrude(
        "Lip slab",
        "Lip slab outline",
        "{lip_region}",
        Taper::None,
        Op::Join,
        Body::Own,
    )?;
    let mut lip_cuts: Vec<(&str, u64)> = Vec::new();
    for (sketch, feature, plane, i, dist, taper) in [
        (
            "Lip top chamfer",
            "Lip top chamfer cut",
            "{lip_z4}",
            "{lip_c2}",
            "{lip_top}",
            Taper::Out,
        ),
        (
            "Lip socket wall",
            "Lip socket wall cut",
            "{lip_z3}",
            "{lip_c2}",
            "{lip_wall}",
            Taper::None,
        ),
        (
            "Lip socket chamfer",
            "Lip socket chamfer cut",
            "{lip_z2}",
            "{lip_inset}",
            "{lip_c1}",
            Taper::Out,
        ),
        (
            "Lip under vertical",
            "Lip under vertical cut",
            "{lip_z1}",
            "{lip_inset}",
            "{lip_vert}",
            Taper::None,
        ),
        (
            "Lip transition",
            "Lip transition cut",
            "{lip_z0}",
            "{wall}",
            "{lip_taper}",
            Taper::In,
        ),
    ] {
        let p0 = (format!("{{x0}} + {i}"), format!("{{y0}} + {i}"));
        let p1 = (
            format!("{{x0}} + {{span_x}} - {i}"),
            format!("{{y0}} + {{span_y}} - {i}"),
        );
        let r = format!("{{corner_r}} - {i}");
        d.rrect(sketch, plane, (&p0.0, &p0.1), (&p1.0, &p1.1), &r)?;
        let id = d.extrude(feature, sketch, dist, taper, Op::Cut, Body::Own)?;
        lip_cuts.push((feature, id));
    }

    d.stage(0.90, "the thin lip")?;

    // The thin lip: the other style, and a different shape rather than a
    // trimmed one (DIMENSIONS.md 7.2). It gets its **own** slab rather than
    // sharing the default's: the slab's offset and height are dimensions, and
    // the two styles leave the wall at different heights, so one slab would
    // have to change size with the style — which `drive_parameter` cannot do.
    // Two slabs, each suppressed opposite the other, costs one join feature
    // and keeps every dimension a constant.
    d.rrect(
        "Thin lip slab outline",
        "{thin_z0}",
        ("{x0}", "{y0}"),
        ("{x0} + {span_x}", "{y0} + {span_y}"),
        "{corner_r}",
    )?;
    let thin_slab = d.extrude(
        "Thin lip slab",
        "Thin lip slab outline",
        "{thin_region}",
        Taper::None,
        Op::Join,
        Body::Own,
    )?;
    let mut thin_cuts: Vec<(&str, u64)> = Vec::new();
    for (sketch, feature, plane, i, dist, taper) in [
        // The chamfer off the wall, which is also the whole approach.
        (
            "Thin lip transition",
            "Thin lip transition cut",
            "{thin_z0}",
            "{wall}",
            "{thin_taper}",
            Taper::In,
        ),
        (
            "Thin lip socket wall",
            "Thin lip socket wall cut",
            "{thin_z1}",
            "{thin_inset}",
            "{thin_wall}",
            Taper::None,
        ),
        (
            "Thin lip top chamfer",
            "Thin lip top chamfer cut",
            "{thin_z2}",
            "{thin_inset}",
            "{thin_top}",
            Taper::Out,
        ),
    ] {
        let p0 = (format!("{{x0}} + {i}"), format!("{{y0}} + {i}"));
        let p1 = (
            format!("{{x0}} + {{span_x}} - {i}"),
            format!("{{y0}} + {{span_y}} - {i}"),
        );
        let r = format!("{{corner_r}} - {i}");
        d.rrect(sketch, plane, (&p0.0, &p0.1), (&p1.0, &p1.1), &r)?;
        let id = d.extrude(feature, sketch, dist, taper, Op::Cut, Body::Own)?;
        thin_cuts.push((feature, id));
    }

    // Toggles. A row has to exist before any rule will be accepted. The row is
    // the design's rather than this object's, and asserting a name the table
    // already has just updates it, so a second object is harmless here.
    d.config_row("As generated")?;
    let mut toggles = switched_by(
        "base_holes",
        "eq",
        "ne",
        "0",
        &[("magnet", magnet, "Magnet pocket cut")],
    );
    toggles.extend(switched_by(
        "base_holes",
        "lt",
        "ge",
        "2",
        &[("screw", screw, "Screw hole cut")],
    ));
    toggles.extend(switched_by(
        "base_holes",
        "lt",
        "ge",
        "3",
        &[
            ("slitslot", slit_slot, "Slit slot cut"),
            ("slitsquare", slit_square, "Slit square cut"),
        ],
    ));
    toggles.extend(switched_by(
        "scoop",
        "eq",
        "ne",
        "0",
        &[
            ("scoop", scoop, "Scoop"),
            ("scoopgrid", scoop_grid, "Scoop grid"),
        ],
    ));
    toggles.extend(switched_by(
        "label_shelf",
        "eq",
        "ne",
        "0",
        &[
            ("shelf", shelf, "Label shelf"),
            ("shelfgrid", shelf_grid, "Label shelf grid"),
        ],
    ));
    let mut lip_ids: Vec<(&str, u64, &str)> = vec![("lipslab", lip_slab, "Lip slab")];
    for (i, (name, feature)) in lip_cuts.iter().enumerate() {
        lip_ids.push((["lipa", "lipb", "lipc", "lipd", "lipe"][i], *feature, name));
    }
    // `ne`/`eq` against **1**, not `eq`/`ne` against 0: with the thin style now
    // a value, "not 0" would leave the default lip switched on alongside it.
    toggles.extend(switched_by("stacking_lip", "ne", "eq", "1", &lip_ids));
    let mut thin_ids: Vec<(&str, u64, &str)> = vec![("thinslab", thin_slab, "Thin lip slab")];
    for (i, (name, feature)) in thin_cuts.iter().enumerate() {
        thin_ids.push((["thina", "thinb", "thinc"][i], *feature, name));
    }
    toggles.extend(switched_by("stacking_lip", "ne", "eq", "2", &thin_ids));
    d.toggles(&toggles)?;

    // The rules govern later edits; they do not reach back and apply
    // themselves, so the starting state is ours to set.
    let mut off: Vec<&str> = Vec::new();
    if b.base_holes < 1 {
        off.push("Magnet pocket cut");
    }
    if b.base_holes < 2 {
        off.push("Screw hole cut");
    }
    // The slit is already suppressed above, as soon as it was built.
    if !b.scoop {
        off.extend(["Scoop", "Scoop grid"]);
    }
    if !b.label_shelf {
        off.extend(["Label shelf", "Label shelf grid"]);
    }
    if b.stacking_lip != 1 {
        off.push("Lip slab");
        off.extend(lip_cuts.iter().map(|(name, _)| *name));
    }
    if b.stacking_lip != 2 {
        off.push("Thin lip slab");
        off.extend(thin_cuts.iter().map(|(name, _)| *name));
    }
    d.suppress_now(&off)?;

    d.stage(1.0, "done")?;
    d.view_fit()?;
    Ok((b.grid_x * b.grid_y, d.calls()))
}
