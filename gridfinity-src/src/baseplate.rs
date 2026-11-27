//! The baseplate.
//!
//! A replay of `reference/baseplate-3x2.sc`, and much shorter than the bin
//! because measurement had already settled every number (`spec/DIMENSIONS.md`
//! §7.1): a slab at `42n` exactly, one pocket cut as three tapered rounded
//! rectangles — the foot profile inverted — then patterned.
//!
//! The pocket opens to the **full 42**, so the ridges between cells come to a
//! knife edge. That is what a real plate does, and unlike the bin's lip it
//! needs no flat to keep the kernel happy.

use crate::emit::{p, Body, Design, Op, Param, Runner, Taper, MM, UNITLESS};
use crate::params::Baseplate;
use crate::spec;
use crate::BuildError;

fn n(v: f64) -> String {
    format!("{v}")
}

fn parameters(b: &Baseplate) -> Vec<Param> {
    vec![
        p("pitch", n(spec::PITCH), MM, "Gridfinity grid pitch. Spec."),
        p("grid_x", b.grid_x.to_string(), UNITLESS,
          "Cells along X. Drives the pocket pattern count directly."),
        p("grid_y", b.grid_y.to_string(), UNITLESS, "Cells along Y."),
        p("plate_c1", n(spec::PLATE_C1), MM, "Pocket bottom chamfer, 45 deg. Measured."),
        p("plate_wall", n(spec::PLATE_WALL), MM, "Pocket vertical section. Measured."),
        p("plate_c2", n(spec::PLATE_C2), MM,
          "Pocket top chamfer, 45 deg. Measured: ONE chamfer, not 1.75 plus a vertical ledge."),
        p("plate_h", "plate_c1 + plate_wall + plate_c2", MM,
          "DERIVED 4.65, and a real plate measures the same. Do not edit."),
        p("plate_r", n(spec::PLATE_R), MM,
          "Outer corner radius, and the pocket's radius at the top. The same number because the ridges between cells are knife edges, so the plate's outer corner IS a pocket corner."),
        p("plate_i_mid", "plate_c2", MM,
          "DERIVED. Pocket inset at the vertical section: the pocket opens to the full 42 at the top, so the top chamfer is the whole inset. Do not edit."),
        p("plate_i_bot", "plate_c2 + plate_c1", MM,
          "DERIVED. Pocket inset at the very bottom. Do not edit."),
        p("plate_r_mid", "plate_r - plate_i_mid", MM,
          "DERIVED. The radius follows the chamfer rather than being its own number. Do not edit."),
        p("plate_r_bot", "plate_r - plate_i_bot", MM, "DERIVED. Do not edit."),
        p("plate_x", "grid_x*pitch", MM,
          "DERIVED. Baseplates are 42n EXACTLY, with no clearance: a 2x2 measured 84.000. Do not edit."),
        p("plate_y", "grid_y*pitch", MM, "DERIVED. Do not edit."),
    ]
}

pub fn build<R: Runner>(runner: &mut R, b: &Baseplate) -> Result<(u32, usize), BuildError> {
    let mut d = Design::new(runner);
    let existing = d.existing_parameters()?;
    crate::refuse_if_occupied(&existing)?;
    d.params(&parameters(b))?;

    d.rrect(
        "Plate outline",
        "0*pitch",
        ("0*pitch", "0*pitch"),
        ("plate_x", "plate_y"),
        "plate_r",
    )?;
    d.extrude(
        "Plate",
        "Plate outline",
        "plate_h",
        Taper::None,
        Op::New,
        Body::New("Baseplate"),
    )?;

    // One pocket: the bin's foot profile, inverted and cut away.
    for (sketch, feature, plane, inset, radius, dist, taper) in [
        (
            "Pocket bottom",
            "Pocket chamfer cut",
            "0*pitch",
            "plate_i_bot",
            "plate_r_bot",
            "plate_c1",
            Taper::Out,
        ),
        (
            "Pocket middle",
            "Pocket wall cut",
            "plate_c1",
            "plate_i_mid",
            "plate_r_mid",
            "plate_wall",
            Taper::None,
        ),
        (
            "Pocket flare base",
            "Pocket flare cut",
            "plate_c1 + plate_wall",
            "plate_i_mid",
            "plate_r_mid",
            "plate_c2",
            Taper::Out,
        ),
    ] {
        let far = format!("pitch - {inset}");
        d.rrect(sketch, plane, (inset, inset), (&far, &far), radius)?;
        d.extrude(
            feature,
            sketch,
            dist,
            taper,
            Op::Cut,
            Body::Into("Baseplate"),
        )?;
    }

    d.grid(
        "Pocket grid",
        &["Pocket chamfer cut", "Pocket wall cut", "Pocket flare cut"],
        "grid_x",
        "pitch",
        "grid_y",
        "pitch",
    )?;

    d.view_fit()?;
    Ok((b.grid_x * b.grid_y, d.calls()))
}
