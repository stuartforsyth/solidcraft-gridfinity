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

use crate::emit::{p, Body, Design, Dir, Op, Param, Runner, Taper, MM, UNITLESS};
use crate::params::Bin;
use crate::spec;

fn n(v: f64) -> String {
    // Short, exact decimals: these land in the parameters table where a user
    // reads them.
    let s = format!("{v}");
    s
}

/// Every parameter, in dependency order. This *is* the product: the dialog
/// seeds these, and the parameters table is where the model gets edited.
fn parameters(b: &Bin) -> Vec<Param> {
    vec![
        p("pitch", n(spec::PITCH), MM, "Gridfinity grid pitch. Spec, agreed by every source."),
        p("clearance", n(spec::CLEARANCE), MM,
          "Total gap between a bin and its grid cell, taken off ONCE per bin, not per cell. A fit allowance, not spec: the written sources give 0.5, a real generator uses 0.62."),
        p("unit_h", n(spec::UNIT_H), MM, "One height unit. Spec."),
        p("grid_x", b.grid_x.to_string(), UNITLESS,
          "Cells along X. Drives the foot and hole pattern counts directly."),
        p("grid_y", b.grid_y.to_string(), UNITLESS, "Cells along Y."),
        p("grid_z", b.grid_z.to_string(), UNITLESS,
          "Height units of 7 mm. The total height is grid_z*unit_h + base_offset; the stacking lip does not add to it."),
        p("corner_r", n(spec::CORNER_R), MM, "Outer corner radius at the top of the foot. Spec."),
        p("foot_c1", n(spec::FOOT_C1), MM, "Foot bottom chamfer, 45 deg. Spec."),
        p("foot_wall", n(spec::FOOT_WALL), MM, "Foot straight section. Spec."),
        p("foot_c2", n(spec::FOOT_C2), MM, "Foot top flare, 45 deg. Spec."),
        p("foot_h", "foot_c1 + foot_wall + foot_c2", MM, "DERIVED 4.75. Do not edit."),
        p("stack_gap", n(spec::STACK_GAP), MM,
          "How far the foot stands proud of a baseplate pocket: foot 4.75 against pocket 4.65."),
        p("base_offset", "foot_h + stack_gap", MM,
          "DERIVED 4.85. The constant in the measured total height, 7n + 4.85. Do not edit."),
        p("cell", "pitch - clearance", MM, "DERIVED. One cell's outer square. Do not edit."),
        p("foot_mid", "cell - 2*foot_c2", MM, "DERIVED. Square at the top of the bottom chamfer. Do not edit."),
        p("foot_bot", "foot_mid - 2*foot_c1", MM, "DERIVED. Square at the very bottom. Do not edit."),
        p("r_mid", "corner_r - foot_c2", MM,
          "DERIVED. The radius follows the chamfer; it is not an independent number. Do not edit."),
        p("r_bot", "r_mid - foot_c1", MM, "DERIVED. Do not edit."),
        p("body_x", "grid_x*pitch - clearance", MM, "DERIVED. Do not edit."),
        p("body_y", "grid_y*pitch - clearance", MM, "DERIVED. Do not edit."),
        p("body_h", "grid_z*unit_h + base_offset", MM,
          "DERIVED. Total external height, and the top of the walls. A bin built to grid_z*unit_h alone would be 4.85 mm short and would not stack. Do not edit."),
        p("wall", n(b.wall), MM, "Outer wall thickness."),
        p("div_t", n(spec::default::DIVIDER), MM, "Divider thickness."),
        p("floor_h", "unit_h", MM, "Inside floor height: one height unit above the bottom."),
        p("inside_r", n(spec::default::INSIDE_R), MM,
          "Compartment corner radius. Comes free from the rounded rectangle, so there is no fillet feature and no edge pick."),
        p("div_x", b.div_x.to_string(), UNITLESS, "Compartments along X."),
        p("div_y", b.div_y.to_string(), UNITLESS, "Compartments along Y."),
        p("inner_x", "body_x - 2*wall", MM, "DERIVED. Do not edit."),
        p("inner_y", "body_y - 2*wall", MM, "DERIVED. Do not edit."),
        p("comp_w", "(inner_x - (div_x - 1)*div_t)/div_x", MM,
          "DERIVED. One compartment along X. Do not edit."),
        p("comp_d", "(inner_y - (div_y - 1)*div_t)/div_y", MM,
          "DERIVED. One compartment along Y. Do not edit."),
        p("comp_px", "(inner_x + div_t)/div_x", MM, "DERIVED. Compartment pitch along X. Do not edit."),
        p("comp_py", "(inner_y + div_t)/div_y", MM, "DERIVED. Compartment pitch along Y. Do not edit."),
        p("base_holes", b.base_holes.to_string(), UNITLESS,
          "0 none, 1 magnet, 2 magnet and screw. Switches the hole cuts through configuration rules."),
        p("mag_d", n(b.magnet_d), MM,
          "Magnet POCKET diameter. A press fit, so it depends on your printer and filament: sources give 6.2 and 6.5 for a 6 mm magnet."),
        p("mag_depth", n(b.magnet_depth), MM, "Magnet pocket depth."),
        p("mag_offset", "pitch/2 - 8", MM,
          "DERIVED 13. Magnet centre from the cell centre, in X and Y. Do not edit."),
        p("screw_d", n(spec::default::SCREW_D), MM, "M3 screw hole."),
        p("screw_depth", n(spec::default::SCREW_DEPTH), MM,
          "Screw hole depth, measured from the bottom face."),
    ]
}

/// Builds the bin and returns what it made, for the entry's reply.
pub fn build<R: Runner>(runner: &mut R, b: &Bin) -> Result<(u32, usize), String> {
    let mut d = Design::new(runner);
    d.params(&parameters(b))?;

    // The body prism first: the feet need something to fuse to.
    d.rrect(
        "Body outline",
        "foot_h",
        ("0*pitch", "0*pitch"),
        ("body_x", "body_y"),
        "corner_r",
    )?;
    d.extrude(
        "Body",
        "Body outline",
        "body_h - foot_h",
        Taper::None,
        Op::New,
        Body::New("Bin"),
    )?;

    // One foot: chamfer, wall, flare. Each a 45 degree taper of a rounded
    // rectangle, which grows the corner radius 0.8 -> 1.6 -> 3.75 by itself.
    // The first one warns that it does not touch the body yet; the wall and
    // flare close the gap, and the warning is expected.
    let lo = ("(cell - foot_bot)/2", "(cell - foot_bot)/2");
    let hi = ("(cell + foot_bot)/2", "(cell + foot_bot)/2");
    d.rrect("Foot bottom", "0*pitch", lo, hi, "r_bot")?;
    d.extrude(
        "Foot chamfer",
        "Foot bottom",
        "foot_c1",
        Taper::Out,
        Op::Join,
        Body::Into("Bin"),
    )?;
    let mlo = ("(cell - foot_mid)/2", "(cell - foot_mid)/2");
    let mhi = ("(cell + foot_mid)/2", "(cell + foot_mid)/2");
    d.rrect("Foot middle", "foot_c1", mlo, mhi, "r_mid")?;
    d.extrude(
        "Foot wall",
        "Foot middle",
        "foot_wall",
        Taper::None,
        Op::Join,
        Body::Into("Bin"),
    )?;
    d.rrect("Foot flare base", "foot_c1 + foot_wall", mlo, mhi, "r_mid")?;
    d.extrude(
        "Foot flare",
        "Foot flare base",
        "foot_c2",
        Taper::Out,
        Op::Join,
        Body::Into("Bin"),
    )?;
    d.grid(
        "Foot grid",
        &["Foot chamfer", "Foot wall", "Foot flare"],
        "grid_x",
        "pitch",
        "grid_y",
        "pitch",
    )?;

    // The interior. The compartment's rounded corners ARE the inside fillet.
    d.rrect(
        "Compartment",
        "body_h",
        ("wall", "wall"),
        ("wall + comp_w", "wall + comp_d"),
        "inside_r",
    )?;
    d.extrude_dir(
        "Compartment cut",
        "Compartment",
        "body_h - floor_h",
        Dir::Down,
        Taper::None,
        Op::Cut,
        Body::Into("Bin"),
    )?;
    d.grid(
        "Compartment grid",
        &["Compartment cut"],
        "div_x",
        "comp_px",
        "div_y",
        "comp_py",
    )?;

    // Base holes, as extrude-cuts over patterned sketches.
    let centres = |off: &str| -> Vec<(String, String)> {
        let lo = format!("cell/2 - {off}");
        let hi = format!("cell/2 + {off}");
        vec![
            (lo.clone(), lo.clone()),
            (hi.clone(), lo.clone()),
            (lo.clone(), hi.clone()),
            (hi.clone(), hi.clone()),
        ]
    };
    d.circle_grid(
        "Magnet pockets",
        "0*pitch",
        &centres("mag_offset"),
        "mag_d",
        "grid_x",
        "pitch",
        "grid_y",
        "pitch",
    )?;
    let magnet = d.extrude(
        "Magnet pocket cut",
        "Magnet pockets",
        "mag_depth",
        Taper::None,
        Op::Cut,
        Body::Into("Bin"),
    )?;
    d.circle_grid(
        "Screw holes",
        "0*pitch",
        &centres("mag_offset"),
        "screw_d",
        "grid_x",
        "pitch",
        "grid_y",
        "pitch",
    )?;
    let screw = d.extrude(
        "Screw hole cut",
        "Screw holes",
        "screw_depth",
        Taper::None,
        Op::Cut,
        Body::Into("Bin"),
    )?;

    // Toggles. A row has to exist before any rule will be accepted.
    d.config_row("As generated")?;
    d.suppress_when(
        "magnet",
        magnet,
        "Magnet pocket cut",
        "base_holes",
        "eq",
        "ne",
        "0",
    )?;
    d.suppress_when(
        "screw",
        screw,
        "Screw hole cut",
        "base_holes",
        "lt",
        "ge",
        "2",
    )?;

    // The rules govern later edits; they do not reach back and apply
    // themselves, so the starting state is ours to set.
    let mut off = Vec::new();
    if b.base_holes < 1 {
        off.push("Magnet pocket cut");
    }
    if b.base_holes < 2 {
        off.push("Screw hole cut");
    }
    d.suppress_now(&off)?;

    d.view_fit()?;
    Ok((b.grid_x * b.grid_y, d.calls()))
}
