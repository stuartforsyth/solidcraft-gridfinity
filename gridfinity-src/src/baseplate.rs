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
//!
//! Its parameters are named without a `plate_` stem here, because the scope
//! supplies one: `c1` becomes `plate_c1`, not `plate_plate_c1`.

use crate::emit::{p, Body, Design, Op, Param, Runner, Taper, MM, UNITLESS};
use crate::params::Baseplate;
use crate::scope::{self, Existing, Kind, Plan};
use crate::spec;
use crate::BuildError;

fn n(v: f64) -> String {
    format!("{v}")
}

/// The constants every Gridfinity object in the design shares. Added only when
/// the design does not already have them.
fn shared() -> Vec<Param> {
    vec![p(
        "pitch",
        n(spec::PITCH),
        MM,
        "Gridfinity grid pitch. Spec, agreed by every source. Shared by every Gridfinity object in this design, so a bin and its baseplate cannot disagree about the grid.",
    )]
}

fn parameters(b: &Baseplate, at: &Plan) -> Vec<Param> {
    vec![
        p("grid_x", b.grid_x.to_string(), UNITLESS,
          "Cells along X. Drives the pocket pattern count directly.").fav(),
        p("grid_y", b.grid_y.to_string(), UNITLESS, "Cells along Y.").fav(),
        p("x0", n(at.x0), MM,
          "Where this baseplate sits along X. Each Gridfinity object is made by its own action and they would otherwise all start at the origin, so a new one is placed clear of what is already here. Move it by editing this.").fav(),
        p("y0", n(at.y0), MM, "Where this baseplate sits along Y.").fav(),
        p("c1", n(spec::PLATE_C1), MM, "Pocket bottom chamfer, 45 deg. Measured."),
        p("wall", n(spec::PLATE_WALL), MM, "Pocket vertical section. Measured."),
        p("c2", n(spec::PLATE_C2), MM,
          "Pocket top chamfer, 45 deg. Measured: ONE chamfer, not 1.75 plus a vertical ledge."),
        p("h", "{c1} + {wall} + {c2}", MM,
          "DERIVED 4.65, and a real plate measures the same. Do not edit."),
        p("r", n(spec::PLATE_R), MM,
          "Outer corner radius, and the pocket's radius at the top. The same number because the ridges between cells are knife edges, so the plate's outer corner IS a pocket corner."),
        p("i_mid", "{c2}", MM,
          "DERIVED. Pocket inset at the vertical section: the pocket opens to the full 42 at the top, so the top chamfer is the whole inset. Do not edit."),
        p("i_bot", "{c2} + {c1}", MM,
          "DERIVED. Pocket inset at the very bottom. Do not edit."),
        p("r_mid", "{r} - {i_mid}", MM,
          "DERIVED. The radius follows the chamfer rather than being its own number. Do not edit."),
        p("r_bot", "{r} - {i_bot}", MM, "DERIVED. Do not edit."),
        p("span_x", "{grid_x}*{pitch}", MM,
          "DERIVED. The footprint along X. Baseplates are 42n EXACTLY, with no clearance: a 2x2 measured 84.000. Placing the next object reads this. Do not edit."),
        p("span_y", "{grid_y}*{pitch}", MM, "DERIVED. The footprint along Y. Do not edit."),
    ]
}

pub fn build<R: Runner>(runner: &mut R, b: &Baseplate) -> Result<(u32, usize), BuildError> {
    let mut d = Design::new(runner);
    let existing: Vec<Existing> = d.existing_parameters()?;
    let at = scope::plan(&existing, Kind::Baseplate);
    d.enter(at.scope.clone());

    d.stage(0.0, "working out the dimensions")?;
    d.shared_params(&existing, &shared())?;
    d.params(&parameters(b, &at))?;

    d.stage(0.05, "the plate")?;
    d.rrect(
        "Plate outline",
        "0*{pitch}",
        ("{x0}", "{y0}"),
        ("{x0} + {span_x}", "{y0} + {span_y}"),
        "{r}",
    )?;
    d.extrude(
        "Plate",
        "Plate outline",
        "{h}",
        Taper::None,
        Op::New,
        Body::New,
    )?;

    d.stage(0.25, "the pocket profile")?;

    // One pocket: the bin's foot profile, inverted and cut away.
    for (sketch, feature, plane, inset, radius, dist, taper) in [
        (
            "Pocket bottom",
            "Pocket chamfer cut",
            "0*{pitch}",
            "{i_bot}",
            "{r_bot}",
            "{c1}",
            Taper::Out,
        ),
        (
            "Pocket middle",
            "Pocket wall cut",
            "{c1}",
            "{i_mid}",
            "{r_mid}",
            "{wall}",
            Taper::None,
        ),
        (
            "Pocket flare base",
            "Pocket flare cut",
            "{c1} + {wall}",
            "{i_mid}",
            "{r_mid}",
            "{c2}",
            Taper::Out,
        ),
    ] {
        let lo = (format!("{{x0}} + {inset}"), format!("{{y0}} + {inset}"));
        let hi = (
            format!("{{x0}} + {{pitch}} - {inset}"),
            format!("{{y0}} + {{pitch}} - {inset}"),
        );
        d.rrect(sketch, plane, (&lo.0, &lo.1), (&hi.0, &hi.1), radius)?;
        d.extrude(feature, sketch, dist, taper, Op::Cut, Body::Own)?;
    }

    d.stage(0.45, "stamping the pockets across the grid")?;
    d.grid(
        "Pocket grid",
        &["Pocket chamfer cut", "Pocket wall cut", "Pocket flare cut"],
        "{grid_x}",
        "{pitch}",
        "{grid_y}",
        "{pitch}",
    )?;

    d.stage(1.0, "done")?;
    d.view_fit()?;
    Ok((b.grid_x * b.grid_y, d.calls()))
}
