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

use crate::emit::{p, switched_by, Body, Design, Op, Param, Runner, Taper, DEG, MM, UNITLESS};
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
        // The clip's reach and the brace's are declared HERE, ahead of
        // `back_below` and out of the mount group below, because a parameter's
        // expression may only name ones already added and `back_below`,
        // `deck_set` and `span_y` are all expressions over these. Tested the
        // hard way: "unknown parameter `shelf_mount_proud`" from the host.
        p("mount_clip_fwd", n(spec::mount::CLIP_FWD), MM,
          "How far the clip reaches forward of its locking face, the face that bears on the back of the board. MEASURED: the clip spans Y -8.9 to +10.15 and its head's front face is at -4."),
        p("mount_board_t", n(spec::mount::BOARD_T), MM,
          "The pegboard's thickness. MEASURED at 5.0 on a Skadis, 2026-12-01. The plate's rear face lies on the board's FRONT face, so a thicker board swallows more of the clip and needs less of a deck ledge. Boards vary: measure yours if a seated clip does not sit where this predicts, and every shelf in the design follows.").fav(),
        p("mount_gap", n(spec::mount::GAP), MM,
          "Clearance left between a seated clip and the nearest bin. A CHOICE, not spec. A bin is 41.5 in a 42 cell, so 0.25 of it is already given by the bin's own inset; the rest is for a clip that has not pulled fully home.").fav(),
        p("mount_proud", "{mount_clip_fwd} - {mount_board_t} - {back}", MM,
          "DERIVED 3.75 on a 5.4 plate and a 5 mm board: how far a seated clip stands out of the plate's front face. This is what the deck's ledge is for. Do not edit — change mount_board_t or back."),
        p("deck_set", "max(0, {mount_proud} + {mount_gap})", MM,
          "DERIVED. The flat ledge between the back plate and the first cell. A seated clip stands proud of the plate and a bin pushed to the back would foul it — FOUND BY PRINTING ONE, 2026-12-01. The deck slab still starts at the plate's front face, so the join is unchanged; this much of it simply has no pocket in it. Applied whether or not the mount is on, because a dimension here cannot follow a toggle: set it to 0 by hand if the shelf is not going on a pegboard.").fav(),
        p("gusset_reach", "{deck_set} + ({grid_y} - 0.5)*{pitch}", MM,
          "DERIVED. Where the brace wants to reach: THE MIDDLE OF THE LAST ROW. A rib stopping short of the last row leaves the part of the deck that bends most unheld; one running the full depth props the far edge, where there is least load. 25.25 one row deep, 151.25 four rows deep. Do not edit — it follows grid_y."),
        p("gusset", u32::from(s.gusset).to_string(), UNITLESS,
          "0 off, 1 on. A row of 45 degree ribs under the deck, switched through configuration rules. A shelf is a cantilever: the deeper it is, the more the deck wants to droop, and past about three cells the honest answer is a brace rather than a thicker plate.").fav(),
        // A braced shelf's plate reaches down at least as far as its brace
        // reaches out, because a 45 degree rib cannot do otherwise. Only for an
        // AUTO brace: an explicit reach is taken at its word, and one too long
        // for the plate is refused rather than silently growing it.
        p("back_below",
          if s.gusset_leg == 0.0 {
              // `{gusset}` is 0 or 1, so this is plain arithmetic over it and
              // NOT a dimension driven by a toggle: it recomputes on
              // `parameters.change` the way no `config.rule` would, so ticking
              // the brace on afterwards grows the plate to carry it.
              format!("max({}, {{gusset}}*{{gusset_reach}})", n(s.back_below))
          } else {
              n(s.back_below)
          },
          MM,
          "How far the back plate reaches BELOW the deck's underside. This is what the brace ribs land on; with the brace off it can go to 0. A braced shelf with an automatic rib raises it to meet the rib, because a 45 degree rib cannot reach further out than the plate reaches down.").fav(),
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
          "DERIVED. How deep the deck's CELLS are, 42n exactly, with no clearance: the clearance lives in the bin. Do not edit."),
        p("back_h", "{back_below} + {deck_h} + {back_above}", MM,
          "DERIVED. The back plate's height, and the shelf's. Do not edit."),
        p("span_x", "{grid_x}*{pitch}", MM,
          "DERIVED. The footprint along X. The deck and the back plate are both exactly this wide. Placing the next object reads this. Do not edit."),
        p("span_y", "{back} + {deck_set} + {deck_y}", MM,
          "DERIVED. The footprint along Y: the plate, the clip ledge and the deck's cells, which sit behind one another rather than overlapping. Do not edit."),
        p("gusset_leg",
          if s.gusset_leg == 0.0 {
              "min({back_below}, {gusset_reach})".to_string()
          } else {
              n(s.gusset_leg)
          },
          MM,
          "How far each rib reaches, out along the deck and down the plate. The two are equal because the rib is a 45 degree triangle, which is what lets it print without support in the shelf's own orientation. Left at 0 in the dialog it reaches the MIDDLE OF THE LAST ROW and follows grid_y, clamped to the plate so it always has something to land on.").fav(),
        p("gusset_t", n(s.gusset_t), MM, "How thick each rib is."),
        p("gusset_n", "{grid_x} + 1", UNITLESS,
          "DERIVED. One rib per cell boundary, counting both ends: a wider deck gets more ribs rather than longer spans. Do not edit."),
        p("gusset_px", "({span_x} - {gusset_t})/{grid_x}", MM,
          "DERIVED. Rib pitch, set so the first rib is flush with one end of the deck and the last with the other. Do not edit."),

        // The Skadis T-clip mount. Two cuts and eleven numbers, every one of
        // them measured off the reference in reference/t-clip/ except the
        // board's own hole pitch and thickness, which are Stuart's figures.
        // spec/MOUNTS.md. Four more — the clip's reach, the board's thickness,
        // the bin gap and the resulting overhang — sit up with the deck,
        // because the deck's ledge is an expression over them.
        p("mount", u32::from(s.mount).to_string(), UNITLESS,
          "0 off, 1 on. Seats for Skadis T-clips in the back plate, switched through configuration rules. The clip itself is a separately printed part by its author's design; the shelf only presents the seat it twists into.").fav(),
        p("mount_hole", n(spec::mount::HOLE), MM,
          "The pegboard's hole pitch. STATED, not measured here: every seat spacing is a whole multiple of it, because two clips that are not a whole number of holes apart cannot both reach one. Measure your board and correct this first if the shelf will not hang.").fav(),
        p("mount_head", n(spec::mount::HEAD), MM,
          "The clip head's length. MEASURED. The seat's circle is the one this sweeps as the clip twists, so it is this times root 2."),
        p("mount_d", "sqrt(2)*{mount_head}", MM,
          "DERIVED 28.284, and measured at 28.284 on both the clip and the seat. The seat's full footprint. Do not edit."),
        p("mount_slot_w", n(spec::mount::SLOT_W), MM,
          "The slot the clip's foot passes through. MEASURED 5.2 against a foot of 4.8: 0.4 of clearance."),
        p("mount_slot_l", n(spec::mount::SLOT_L), MM,
          "The slot's length. MEASURED 15.2 against a foot of 14.8."),
        p("mount_slot_r", "{mount_slot_w}/2", MM,
          "DERIVED. The slot's ends are semicircles, which is what keeps the whole slot inside the recess. Do not edit."),
        p("mount_ledge", n(spec::mount::LEDGE), MM,
          "Plate left behind the recess, measured from the wall face. This is what the clip clamps against, so it stays put when the plate is thickened and the recess deepens instead. MEASURED."),
        p("mount_recess", "{back} - {mount_ledge}", MM,
          "DERIVED 3.0 on the measured 5.4 plate. How deep the recess cuts in from the outer face. Do not edit."),
        p("mount_r_in", n(spec::mount::R_IN), MM,
          "The recess's radius where it meets the ledge. MEASURED."),
        p("mount_r_out", n(spec::mount::R_OUT), MM,
          "The recess's radius at the plate's face, MEASURED on the 5.4 plate the reference used. Only the ANGLE between the two radii is carried to a plate of another thickness, which is why this is an input and not what the cut reads."),
        p("mount_back_ref", n(spec::mount::BACK_REF), MM,
          "The plate thickness the two recess radii were measured on. Do not edit: it is the context of a measurement, not a choice."),
        p("mount_cone", "atan(({mount_r_out} - {mount_r_in})/({mount_back_ref} - {mount_ledge}))", DEG,
          "DERIVED 48.99 deg. The recess is a cone because the clip's foot twists inside it, and this is the clearance that lets it. The one angle in this project that is not 45."),
        p("mount_z", "{back_below} + {deck_h} + {back_above}/2", MM,
          "DERIVED. The seats' height: centred in the plate above the deck, which is where the reference puts them. Do not edit — move them with back_above."),
        p("mount_steps", "floor(({span_x} - {mount_d})/{mount_hole})", UNITLESS,
          "DERIVED. How many whole hole pitches fit between the outermost seats. Do not edit."),
        p("mount_n", "min(2, {mount_steps} + 1)", UNITLESS,
          "DERIVED. One seat near each end, which is as many as a shelf needs and as few as will hold it; a shelf too narrow for two gets one. Edit it if you want more, and keep mount_px a multiple of mount_hole when you do."),
        p("mount_px", "max({mount_steps}*{mount_hole}, {mount_hole})", MM,
          "DERIVED. Seat spacing: the largest whole multiple of the hole pitch that fits. Do not edit without keeping it a multiple of mount_hole."),
        p("mount_x0", "{x0} + ({span_x} - ({mount_n} - 1)*{mount_px})/2", MM,
          "DERIVED. The first seat's centre, so the pair sits centred on the plate. Do not edit."),
        p("over", "1", MM,
          "How far a cut runs past the face it is meant to break through. Not a dimension: a cut whose end face is exactly coplanar with the body's own reads as sealed and SMLib refuses the boolean outright. It removes nothing extra, because past the face there is no material."),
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
        ("{x0} + {span_x}", "{y0} + {back} + {deck_set} + {deck_y}"),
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
            format!("{{y0}} + {{back}} + {{deck_set}} + {inset}"),
        );
        let hi = (
            format!("{{x0}} + {{pitch}} - {inset}"),
            format!("{{y0}} + {{back}} + {{deck_set}} + {{pitch}} - {inset}"),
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

    d.stage(0.93, "the clip seats")?;

    // The Skadis mount, and the only thing in this project that cuts sideways:
    // an XZ sketch, whose x is world X and whose y is world MINUS Z, with its
    // normal along +Y. So a cut sketched at the wall face runs out through the
    // plate, and `0*{pitch} - {mount_z}` is a height above the floor.
    //
    // Two cuts, each one sketch patterned along X, so the seat count never
    // adds features. Both are built whether or not the mount is wanted: a
    // configuration rule cannot drive a feature that was never created.
    //
    // The recess first, the slot second. Each opens into something already
    // open — the recess onto the plate's outer face, the slot into the recess
    // at one end and out of the wall face at the other.
    d.sketch_xz("Clip recess", "{y0} + {mount_ledge}")?;
    d.circle(("{mount_x0}", "0*{pitch} - {mount_z}"), "2*{mount_r_in}")?;
    d.sketch_grid(
        &["c1".to_owned()],
        "{mount_n}",
        "{mount_px}",
        "1",
        "{mount_hole}",
    )?;
    d.finish_sketch()?;
    // Tapered out at the cone's own angle rather than 45: the clip's foot
    // twists in here, and the angle is whatever the two measured radii say.
    // The cut runs `over` past the plate's face, which removes nothing extra
    // — a taper's radius at a given depth does not change when the extrusion
    // is made longer.
    let recess = d.extrude(
        "Clip recess cut",
        "Clip recess",
        "{mount_recess} + {over}",
        Taper::OutBy("{mount_cone}"),
        Op::Cut,
        Body::Own,
    )?;

    // The slot: a stadium, two lines closed by two semicircular ends. Those
    // ends are not decoration — they are what keeps every point of the slot
    // inside the recess's smallest circle, which is what lets `volume.rs` add
    // the two cuts with no overlap term.
    d.sketch_xz("Clip slot", "{y0} - {over}")?;
    let (lo, hi) = (
        "0*{pitch} - {mount_z} - ({mount_slot_l}/2 - {mount_slot_r})",
        "0*{pitch} - {mount_z} + ({mount_slot_l}/2 - {mount_slot_r})",
    );
    // Counter-clockwise all the way round, which is not decoration:
    // `sketch.arc.center_point` always sweeps CCW from its start, so an arc
    // given in the other order bulges the wrong way and the profile closes
    // into a lens. Measured, by building it: the first attempt cut a 5.2 mm
    // round hole instead of a 15.2 mm slot, and every case was 101.9 mm3 out.
    // The right side, the top cap, the left side, the bottom cap.
    d.line(
        json!([
            ["{mount_x0} + {mount_slot_r}", lo],
            ["{mount_x0} + {mount_slot_r}", hi]
        ]),
        false,
        Some(json!(["l1"])),
    )?;
    d.arc(
        json!(["{mount_x0}", hi]),
        json!("l1.end"),
        json!(["{mount_x0} - {mount_slot_r}", hi]),
    )?;
    d.line(
        json!(["a1.end", ["{mount_x0} - {mount_slot_r}", lo]]),
        false,
        Some(json!(["l2"])),
    )?;
    d.arc(
        json!(["{mount_x0}", lo]),
        json!("l2.end"),
        json!("l1.start"),
    )?;
    d.sketch_grid(
        &[
            "l1".to_owned(),
            "a1".to_owned(),
            "l2".to_owned(),
            "a2".to_owned(),
        ],
        "{mount_n}",
        "{mount_px}",
        "1",
        "{mount_hole}",
    )?;
    d.finish_sketch()?;
    let slot = d.extrude(
        "Clip slot cut",
        "Clip slot",
        "{back} + 2*{over}",
        Taper::None,
        Op::Cut,
        Body::Own,
    )?;

    d.stage(0.96, "switching the options to what was asked for")?;
    // A row has to exist before any rule is accepted, and the row is the
    // design's rather than this object's — asserting a name the table already
    // has just updates it, so a second object is harmless.
    d.config_row("As generated")?;
    // Two rule pairs, not one: suppressing the rib alone would leave the
    // pattern with nothing to copy. And a PAIR each, because
    // `drive_suppression` applies while its condition holds and is not
    // reverted when it stops.
    let mut toggles = switched_by(
        "gusset",
        "eq",
        "ne",
        "0",
        &[
            ("gusset", rib, "Gusset"),
            ("gussetgrid", rib_grid, "Gusset grid"),
        ],
    );
    // The seats need one pair each and no more: their patterns live in the
    // SKETCH rather than in a pattern feature, so there is nothing else to
    // switch off with them.
    toggles.extend(switched_by(
        "mount",
        "eq",
        "ne",
        "0",
        &[
            ("mountrecess", recess, "Clip recess cut"),
            ("mountslot", slot, "Clip slot cut"),
        ],
    ));
    d.toggles(&toggles)?;
    // The rules govern later edits; they do not reach back and apply
    // themselves, so the starting state is ours to set.
    let mut off: Vec<&str> = Vec::new();
    if !s.gusset {
        off.extend(["Gusset", "Gusset grid"]);
    }
    if !s.mount {
        off.extend(["Clip recess cut", "Clip slot cut"]);
    }
    d.suppress_now(&off)?;

    d.stage(1.0, "done")?;
    d.view_fit()?;
    Ok((s.grid_x * s.grid_y, d.calls()))
}
