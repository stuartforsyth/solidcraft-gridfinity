//! The shelf.
//!
//! A Gridfinity deck that hangs on a wall: a baseplate turned into furniture.
//! Three pieces, and the one that carries the bins is not new at all:
//!
//! - the **deck** is the baseplate (`spec/DIMENSIONS.md` §5) — the same slab at
//!   `42n` with the same pocket cut into it, so a bin drops into a shelf
//!   exactly as it drops into a plate;
//! - the **back plate** is a plain slab standing behind it, thick enough to
//!   carry a clip seat when the mount phase adds one (`spec/MOUNTS.md`);
//! - the **brace** is a row of 45° ribs under the deck, suppressible as a unit
//!   like the lid's socket, because a shelf only needs them once it is deep.
//!
//! **No mount.** The shelf presents a back plate and nothing else: the Skådis
//! T-clip is a separately printed part by its author's design, and *where* its
//! seats go is set by the board's hole pitch, which nobody here has measured.
//! `back` therefore defaults to the measured 5.400 seat depth, so the plate a
//! shelf is printed with today can still take a seat later.
//!
//! The build order is the baseplate's, with two joins added after it: the deck
//! and its pockets first, then the plate, then the ribs. The pocket opens to
//! the full 42, so the deck's **rear edge is a knife edge**, and it stands
//! exactly where the back plate's front face is. Cutting the pockets while the
//! deck is still a free slab keeps the whole pocket sequence the one
//! `baseplate.rs` has already proven, and the plate then arrives as a union on
//! that edge.
//!
//! **The reverse order was expected to fail and does not.** Plating first and
//! cutting the pockets up against it was built and tested on 2026-11-30: 29/29
//! cases, same volumes, same single closed body. So the tangency is harmless
//! either way, and `FINDINGS.md` §3a is narrower than it looks — it is about
//! *sealed voids*, not about touching a face. This order is kept because it is
//! the proven sequence, not because the other one breaks.
//!
//! Its parameters are named without a `shelf_` stem, because the scope supplies
//! one: `back` becomes `shelf_back`, not `shelf_shelf_back`.

use serde_json::json;

use crate::emit::{p, switched_by, Body, Design, Op, Param, Runner, Taper, MM, UNITLESS};
use crate::params::Shelf;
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
        "Gridfinity grid pitch. Spec, agreed by every source. Shared by every Gridfinity object in this design, so a bin and the shelf it sits on cannot disagree about the grid.",
    )]
}

fn parameters(s: &Shelf, at: &Plan) -> Vec<Param> {
    vec![
        p("grid_x", s.grid_x.to_string(), UNITLESS,
          "Cells along X. Drives the pocket pattern count, and the rib count with it.").fav(),
        p("grid_y", s.grid_y.to_string(), UNITLESS, "Cells along Y: how deep the deck reaches out from the wall.").fav(),
        p("x0", n(at.x0), MM,
          "Where this shelf sits along X. Each Gridfinity object is made by its own action and they would otherwise all start at the origin, so a new one is placed clear of what is already here. Move it by editing this.").fav(),
        p("y0", n(at.y0), MM, "Where this shelf sits along Y. The back plate's rear face, which is the face that goes against the wall.").fav(),
        p("back", n(s.back), MM,
          "Back plate thickness. MEASURED, indirectly: a Skadis T-clip seat is 5.400 deep (spec/MOUNTS.md), so a plate this thick can still take a seat when the mount phase adds one. Nothing in this object needs it, so thin it freely if you are not hanging the shelf on a pegboard.").fav(),
        p("back_below", n(s.back_below), MM,
          "How far the back plate reaches BELOW the deck's underside. This is what the brace ribs land on; with the brace off it can go to 0.").fav(),
        p("back_above", n(s.back_above), MM,
          "How far the back plate reaches ABOVE the deck. A choice, not spec: a clip seat is 20 square at 45 degrees, so 28.3 across its diagonal, and a plate this tall holds one clear of the deck.").fav(),
        p("deck_c1", n(spec::PLATE_C1), MM, "Deck pocket bottom chamfer, 45 deg. The baseplate's. Measured."),
        p("deck_wall", n(spec::PLATE_WALL), MM, "Deck pocket vertical section. The baseplate's."),
        p("deck_c2", n(spec::PLATE_C2), MM,
          "Deck pocket top chamfer, 45 deg. The baseplate's: ONE chamfer, not 1.75 plus a vertical ledge."),
        p("deck_h", "{deck_c1} + {deck_wall} + {deck_c2}", MM,
          "DERIVED 4.65, the baseplate's own thickness. The deck IS a baseplate, so a bin seats on a shelf exactly as it seats on a plate. Do not edit."),
        p("deck_r", n(spec::PLATE_R), MM,
          "Deck corner radius, and the pocket's radius at the top. The baseplate's 4.0, not the bin's 3.75."),
        p("i_mid", "{deck_c2}", MM,
          "DERIVED. Pocket inset at the vertical section: the pocket opens to the full 42 at the top, so the top chamfer is the whole inset. Do not edit."),
        p("i_bot", "{deck_c2} + {deck_c1}", MM, "DERIVED. Pocket inset at the very bottom. Do not edit."),
        p("r_mid", "{deck_r} - {i_mid}", MM,
          "DERIVED. The radius follows the chamfer rather than being its own number. Do not edit."),
        p("r_bot", "{deck_r} - {i_bot}", MM, "DERIVED. Do not edit."),
        p("deck_z", "{back_below}", MM,
          "DERIVED. Where the deck's underside sits up the back plate. Do not edit — move the deck with back_below."),
        p("deck_y", "{grid_y}*{pitch}", MM,
          "DERIVED. How deep the deck is, 42n exactly, with no clearance: the clearance lives in the bin. Do not edit."),
        p("back_h", "{back_below} + {deck_h} + {back_above}", MM,
          "DERIVED. The back plate's height, and the shelf's. Do not edit."),
        p("span_x", "{grid_x}*{pitch}", MM,
          "DERIVED. The footprint along X. The deck and the back plate are both exactly this wide. Placing the next object reads this. Do not edit."),
        p("span_y", "{back} + {deck_y}", MM,
          "DERIVED. The footprint along Y: the plate's thickness plus the deck's depth. Do not edit."),
        p("gusset", u32::from(s.gusset).to_string(), UNITLESS,
          "0 off, 1 on. A row of 45 degree ribs under the deck, switched through configuration rules. A shelf is a cantilever: the deeper it is, the more the deck wants to droop, and past about three cells the honest answer is a brace rather than a thicker plate.").fav(),
        p("gusset_leg", n(s.gusset_leg), MM,
          "How far each rib reaches, out along the deck and down the plate. The two are equal because the rib is a 45 degree triangle, which is what lets it print without support in the shelf's own orientation.").fav(),
        p("gusset_t", n(s.gusset_t), MM, "How thick each rib is."),
        p("gusset_n", "{grid_x} + 1", UNITLESS,
          "DERIVED. One rib per cell boundary, counting both ends: a wider deck gets more ribs rather than longer spans. Do not edit."),
        p("gusset_px", "({span_x} - {gusset_t})/{grid_x}", MM,
          "DERIVED. Rib pitch, set so the first rib is flush with one end of the deck and the last with the other. Do not edit."),
    ]
}

pub fn build<R: Runner>(runner: &mut R, s: &Shelf) -> Result<(u32, usize), BuildError> {
    let mut d = Design::new(runner);
    let existing: Vec<Existing> = d.existing_parameters()?;
    let at = scope::plan(&existing, Kind::Shelf);
    d.enter(at.scope.clone());

    d.stage(0.0, "working out the dimensions")?;
    d.shared_params(&existing, &shared())?;
    d.params(&parameters(s, &at))?;

    d.stage(0.1, "the deck")?;

    // The deck starts the body, and it is a baseplate: the same slab, at the
    // same 42n, with the same pocket. It sits one `back` out from the origin so
    // the back plate has the space behind it.
    d.rrect(
        "Deck outline",
        "{deck_z}",
        ("{x0}", "{y0} + {back}"),
        ("{x0} + {span_x}", "{y0} + {back} + {deck_y}"),
        "{deck_r}",
    )?;
    d.extrude(
        "Deck",
        "Deck outline",
        "{deck_h}",
        Taper::None,
        Op::New,
        Body::New,
    )?;

    d.stage(0.3, "the pocket profile")?;

    // One pocket: the bin's foot profile, inverted and cut away. Bottom-up, as
    // `baseplate.rs` cuts it — the first cut opens onto the deck's underside,
    // so no intermediate state holds a sealed void.
    for (sketch, feature, plane, inset, radius, dist, taper) in [
        (
            "Pocket bottom",
            "Pocket chamfer cut",
            "{deck_z}",
            "{i_bot}",
            "{r_bot}",
            "{deck_c1}",
            Taper::Out,
        ),
        (
            "Pocket middle",
            "Pocket wall cut",
            "{deck_z} + {deck_c1}",
            "{i_mid}",
            "{r_mid}",
            "{deck_wall}",
            Taper::None,
        ),
        (
            "Pocket flare base",
            "Pocket flare cut",
            "{deck_z} + {deck_c1} + {deck_wall}",
            "{i_mid}",
            "{r_mid}",
            "{deck_c2}",
            Taper::Out,
        ),
    ] {
        let lo = (
            format!("{{x0}} + {inset}"),
            format!("{{y0}} + {{back}} + {inset}"),
        );
        let hi = (
            format!("{{x0}} + {{pitch}} - {inset}"),
            format!("{{y0}} + {{back}} + {{pitch}} - {inset}"),
        );
        d.rrect(sketch, plane, (&lo.0, &lo.1), (&hi.0, &hi.1), radius)?;
        d.extrude(feature, sketch, dist, taper, Op::Cut, Body::Own)?;
    }

    d.stage(0.5, "stamping the pockets across the grid")?;
    d.grid(
        "Pocket grid",
        &["Pocket chamfer cut", "Pocket wall cut", "Pocket flare cut"],
        "{grid_x}",
        "{pitch}",
        "{grid_y}",
        "{pitch}",
    )?;

    d.stage(0.75, "the back plate")?;

    // A plain rectangle, not a rounded one: the radius would round the plate's
    // VERTICAL corners, and the plate is thinner than the deck's 4 mm radius.
    //
    // It is joined after the pockets, which is the one ordering decision in
    // this file. The pocket reaches the full 42, so the deck's rear edge comes
    // to a knife edge exactly on the plane this plate's front face stands on.
    // Cutting first keeps the pocket sequence the one `baseplate.rs` proved
    // and leaves that tangency to a union.
    //
    // The other order was tried, on the expectation that it would fail: it
    // does not. Plating first and cutting the pockets against the plate builds
    // the same body, 29/29 cases. Keep this order for the proven sequence, not
    // because the other one breaks.
    d.sketch_xy("Back plate outline", "0*{pitch}")?;
    d.line(
        json!([
            ["{x0}", "{y0}"],
            ["{x0} + {span_x}", "{y0}"],
            ["{x0} + {span_x}", "{y0} + {back}"],
            ["{x0}", "{y0} + {back}"]
        ]),
        true,
        None,
    )?;
    d.finish_sketch()?;
    d.extrude(
        "Back plate",
        "Back plate outline",
        "{back_h}",
        Taper::None,
        Op::Join,
        Body::Own,
    )?;

    d.stage(0.9, "the brace")?;

    // One rib, patterned along the deck. A YZ profile, so its sketch x is world
    // Y and the sketch's own offset is a world X: the right angle sits in the
    // corner between the plate's front face and the deck's underside, and the
    // hypotenuse closes it at 45 degrees.
    //
    // Built whether or not it is wanted, because a configuration rule cannot
    // drive a feature that was never created — leaving it out would make
    // `gusset` silently do nothing. Two features, no booleans against a
    // complicated body, so it is cheap enough to build and switch off.
    d.sketch_yz("Gusset profile", "{x0}")?;
    d.line(
        json!([
            ["{y0} + {back}", "{deck_z}"],
            ["{y0} + {back} + {gusset_leg}", "{deck_z}"],
            ["{y0} + {back}", "{deck_z} - {gusset_leg}"]
        ]),
        true,
        None,
    )?;
    d.finish_sketch()?;
    let rib = d.extrude(
        "Gusset",
        "Gusset profile",
        "{gusset_t}",
        Taper::None,
        Op::Join,
        Body::Own,
    )?;
    let rib_grid = d.grid(
        "Gusset grid",
        &["Gusset"],
        "{gusset_n}",
        "{gusset_px}",
        "1",
        "{pitch}",
    )?;

    d.stage(0.95, "switching the brace to what was asked for")?;
    // A row has to exist before any rule is accepted, and the row is the
    // design's rather than this object's — asserting a name the table already
    // has just updates it, so a second object is harmless.
    d.config_row("As generated")?;
    // Two rule pairs, not one: suppressing the rib alone would leave the
    // pattern with nothing to copy. And a PAIR each, because
    // `drive_suppression` applies while its condition holds and is not
    // reverted when it stops.
    d.toggles(&switched_by(
        "gusset",
        "eq",
        "ne",
        "0",
        &[
            ("gusset", rib, "Gusset"),
            ("gussetgrid", rib_grid, "Gusset grid"),
        ],
    ))?;
    if !s.gusset {
        d.suppress_now(&["Gusset", "Gusset grid"])?;
    }

    d.stage(1.0, "done")?;
    d.view_fit()?;
    Ok((s.grid_x * s.grid_y, d.calls()))
}
