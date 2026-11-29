//! The lid.
//!
//! A plate on a perimeter plug, optionally with a socket on top so another bin
//! stacks on the closed one. Shorter than the bin for the same reason the
//! baseplate is: measurement had already settled every number
//! (`spec/DIMENSIONS.md` §8), and **none of them is new**.
//!
//! Both mating faces are profiles this project had measured for other reasons:
//!
//! - the **plug** underneath is the bin's foot (§2) with its flare shortened by
//!   `fit`, so it drops into a bin's stacking lip the way a stacked bin's feet
//!   do;
//! - the **socket** on top is the baseplate's pocket (§5), so a bin seats on a
//!   lid exactly as it seats on a baseplate, including the 0.1 `STACK_GAP` left
//!   under its 4.75 foot.
//!
//! Both run **once round the perimeter**, not once per cell. That is measured
//! rather than assumed: the stacking feature adds 1045.8 mm³ to a 1×1 but only
//! 2236.6 to a 1×2, and nothing patterned per cell scales like that. It also
//! means a lid has no pattern feature at all, so its feature count is the same
//! nine whatever the grid.
//!
//! Only the top is optional, which is why one set of suppressible geometry is
//! enough here when the bin's two lip styles needed two. The meshes say so: a
//! flat lid's twelve distinct Z levels are *exactly* a stackable one's lowest
//! twelve.
//!
//! Its parameters are named without a `lid_` stem, because the scope supplies
//! one: `c1` becomes `lid_c1`, not `lid_lid_c1`.

use crate::emit::{p, switched_by, Body, Design, Op, Param, Runner, Taper, MM, UNITLESS};
use crate::params::Lid;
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
        "Gridfinity grid pitch. Spec, agreed by every source. Shared by every Gridfinity object in this design, so a bin and its lid cannot disagree about the grid.",
    )]
}

fn parameters(l: &Lid, at: &Plan) -> Vec<Param> {
    vec![
        p("grid_x", l.grid_x.to_string(), UNITLESS,
          "Cells along X. The lid is sized to the bin it closes.").fav(),
        p("grid_y", l.grid_y.to_string(), UNITLESS, "Cells along Y.").fav(),
        p("x0", n(at.x0), MM,
          "Where this lid sits along X. Each Gridfinity object is made by its own action and they would otherwise all start at the origin, so a new one is placed clear of what is already here. Move it by editing this.").fav(),
        p("y0", n(at.y0), MM, "Where this lid sits along Y.").fav(),
        p("style", l.style.to_string(), UNITLESS,
          "0 flat, 1 with a stacking socket on top. Switches the socket features through configuration rules. Only the top differs: both styles share the plug and the plate.").fav(),
        p("plate", n(l.plate), MM,
          "The top plate's thickness. A choice, not spec: the reference lid uses 0.8 and this follows the project's own wall default instead.").fav(),
        p("rim", n(l.rim), MM,
          "How much wall is left under the plate. The lid is hollow below it; a solid plug would be about 7,750 mm3 on a 1x1.").fav(),
        p("fit", n(l.fit), MM,
          "How much narrower the plug is than the lip socket it drops into. MEASURED at 0.25 on a reference lid, but a fit allowance is printer- and filament-dependent, so it is a parameter.").fav(),
        p("clearance", n(spec::CLEARANCE), MM,
          "Gap between the lid and its grid cell, applied ONCE per lid and not per cell. Measured: a 1x1 lid is 41.5 across and a 2x1 is 83.5."),
        p("corner_r", n(spec::CORNER_R), MM,
          "Outer corner radius. The BIN's 3.75, not the baseplate's 4.0: a lid is a bin-shaped object."),
        p("c1", n(spec::FOOT_C1), MM, "Plug bottom chamfer, 45 deg. The foot's. Measured."),
        p("foot_wall", n(spec::FOOT_WALL), MM, "Plug vertical section. The foot's. Measured."),
        p("c2", n(spec::FOOT_C2), MM, "The foot's top flare, before the fit allowance comes off it."),
        p("plug_c2", "{c2} - {fit}", MM,
          "DERIVED. The plug's flare: the foot's less the fit. That drops the plug's height and its bottom inset by the same amount and leaves the chamfer and vertical alone, which is exactly what the reference lid measures. Do not edit."),
        p("plug_h", "{c1} + {foot_wall} + {plug_c2}", MM,
          "DERIVED. How far the plug reaches below the plate. 4.5 at the default fit, against the foot's 4.75. Do not edit."),
        p("i_mid", "{plug_c2}", MM,
          "DERIVED. Plug inset at its vertical section: the plug reaches full width at the top, so the flare is the whole inset. Do not edit."),
        p("i_bot", "{plug_c2} + {c1}", MM,
          "DERIVED. Plug inset at the very bottom. Do not edit."),
        p("r_mid", "{corner_r} - {i_mid}", MM,
          "DERIVED. The radius follows the chamfer rather than being its own number. Do not edit."),
        p("r_bot", "{corner_r} - {i_bot}", MM, "DERIVED. Do not edit."),
        p("hollow_i", "{i_bot} + {rim}", MM,
          "DERIVED. The hollow is cut inside the plug's narrowest section, so the rim is thinnest at the bottom and thickens as the plug flares. Do not edit."),
        p("hollow_r_min", n(spec::LID_HOLLOW_R), MM,
          "The smallest corner radius the hollow may have. Not a Gridfinity dimension: the hollow is inset past the outer radius, where a true offset has square corners, and sketch.rectangle.rounded refuses a radius of 0. Rounding instead only makes the cavity smaller, so it always leaves more material rather than less."),
        p("hollow_r", "max({corner_r} - {hollow_i}, {hollow_r_min})", MM,
          "DERIVED, and floored. Do not edit."),
        p("over", "1", MM,
          "How far below the lid the hollow's cut starts. Not a dimension: with the cut's bottom face exactly on the lid's, SMLib reads the cavity as a sealed void and refuses the boolean outright — 'Inner shell is not geometrically inside its containing outerShell'. Starting lower opens it properly and removes no extra material, because below the lid there is none to remove."),
        p("plate_z", "{plug_h}", MM, "DERIVED. Where the top plate starts. Do not edit."),
        p("socket_z", "{plug_h} + {plate}", MM,
          "DERIVED. Where the stacking socket starts, on top of the plate. Do not edit."),
        p("s_c1", n(spec::PLATE_C1), MM,
          "Socket bottom chamfer. The BASEPLATE pocket's 0.7, deliberately: a bin then seats on a lid exactly as it seats on a baseplate."),
        p("s_wall", n(spec::PLATE_WALL), MM, "Socket vertical section. The baseplate pocket's."),
        p("s_c2", n(spec::PLATE_C2), MM, "Socket top chamfer. The baseplate pocket's."),
        p("land", n(spec::LIP_LAND), MM,
          "The flat left at the top of the socket's rim. NOT cosmetic: a flare reaching full width exactly at the slab's top face leaves a knife edge, and the kernel refuses the boolean — 'Inner shell is not geometrically inside its containing outerShell'. Every lid above 1x1 failed on it. The bin's lip carries the same land for the same reason."),
        p("socket_flare", "{s_c2} - {land}", MM,
          "DERIVED. The socket's flare, stopping a land short of full width. Do not edit."),
        p("socket_flare_cut", "{socket_flare} + {over}", MM,
          "DERIVED. The flare CUT runs past the top of the slab, for the same reason the hollow starts below the lid: a cut face exactly coplanar with the body's own face is what SMLib refuses. It removes nothing extra — above the slab there is no material, and a 45 degree taper's inset at a given height does not change when the extrusion is made longer. Do not edit."),
        p("socket_h", "{s_c1} + {s_wall} + {socket_flare}", MM,
          "DERIVED 4.55: the baseplate's 4.65 less the land. A bin's foot is 4.75, so it stands 0.2 proud rather than the 0.1 STACK_GAP it would on a plate. The horizontal fit is unchanged, so it locates the same way. Do not edit."),
        p("s_i_mid", "{s_c2}", MM, "DERIVED. Socket inset at its vertical section. Do not edit."),
        p("s_i_bot", "{s_c2} + {s_c1}", MM, "DERIVED. Socket inset at the plate. Do not edit."),
        p("s_r_mid", "{corner_r} - {s_i_mid}", MM, "DERIVED. Do not edit."),
        p("s_r_bot", "{corner_r} - {s_i_bot}", MM, "DERIVED. Do not edit."),
        p("span_x", "{grid_x}*{pitch} - {clearance}", MM,
          "DERIVED. The footprint along X, the clearance taken once. Placing the next object reads this. Do not edit."),
        p("span_y", "{grid_y}*{pitch} - {clearance}", MM, "DERIVED. The footprint along Y. Do not edit."),
        p("height", "{plug_h} + {plate} + {style}*{socket_h}", MM,
          "DERIVED. Total height: 5.7 flat, 10.35 stacking, at the defaults. This one really does follow the style, which is safe because no FEATURE reads it — it is here to be read, not to drive geometry."),
    ]
}

pub fn build<R: Runner>(runner: &mut R, l: &Lid) -> Result<(u32, usize), BuildError> {
    let mut d = Design::new(runner);
    let existing: Vec<Existing> = d.existing_parameters()?;
    let at = scope::plan(&existing, Kind::Lid);
    d.enter(at.scope.clone());

    d.stage(0.0, "working out the dimensions")?;
    d.shared_params(&existing, &shared())?;
    d.params(&parameters(l, &at))?;

    // A rounded rectangle inset from the lid's outer wall.
    let ring = |inset: &str| {
        (
            (format!("{{x0}} + {inset}"), format!("{{y0}} + {inset}")),
            (
                format!("{{x0}} + {{span_x}} - {inset}"),
                format!("{{y0}} + {{span_y}} - {inset}"),
            ),
        )
    };

    d.stage(0.1, "the plug")?;

    // The plug, bottom to top: chamfer, vertical, flare — the foot profile with
    // the fit taken off its flare. The first extrude starts the body and the
    // rest join it; each meets the last exactly, so it stays one body.
    for (i, (sketch, feature, plane, inset, radius, dist, taper, body)) in [
        (
            "Plug bottom",
            "Plug chamfer",
            "0*{pitch}",
            "{i_bot}",
            "{r_bot}",
            "{c1}",
            Taper::Out,
            Body::New,
        ),
        (
            "Plug middle",
            "Plug wall",
            "{c1}",
            "{i_mid}",
            "{r_mid}",
            "{foot_wall}",
            Taper::None,
            Body::Own,
        ),
        (
            "Plug flare base",
            "Plug flare",
            "{c1} + {foot_wall}",
            "{i_mid}",
            "{r_mid}",
            "{plug_c2}",
            Taper::Out,
            Body::Own,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (p0, p1) = ring(inset);
        d.rrect(sketch, plane, (&p0.0, &p0.1), (&p1.0, &p1.1), radius)?;
        let op = if i == 0 { Op::New } else { Op::Join };
        d.extrude(feature, sketch, dist, taper, op, body)?;
    }

    d.stage(0.35, "the top plate")?;
    let (p0, p1) = ring("0*{pitch}");
    d.rrect(
        "Plate outline",
        "{plate_z}",
        (&p0.0, &p0.1),
        (&p1.0, &p1.1),
        "{corner_r}",
    )?;
    d.extrude(
        "Plate",
        "Plate outline",
        "{plate}",
        Taper::None,
        Op::Join,
        Body::Own,
    )?;

    d.stage(0.5, "hollowing it out")?;
    // Cut straight up through the plug to the plate's underside, leaving a rim.
    // Cut AFTER the plate exists so the cut's roof is the plate rather than
    // open air.
    //
    // It starts BELOW the lid and runs up to the plate. A cut whose bottom face
    // is coincident with the body's leaves the cavity looking sealed, and the
    // kernel refuses the whole boolean: "Bad Inner shells: Inner shell is not
    // geometrically inside its containing outerShell". Measured the hard way —
    // every lid bigger than 1x1 failed on it. The overshoot removes nothing
    // extra, since there is no material below the lid.
    let (h0, h1) = ring("{hollow_i}");
    d.rrect(
        "Hollow outline",
        "0*{pitch} - {over}",
        (&h0.0, &h0.1),
        (&h1.0, &h1.1),
        "{hollow_r}",
    )?;
    d.extrude(
        "Hollow",
        "Hollow outline",
        "{plug_h} + {over}",
        Taper::None,
        Op::Cut,
        Body::Own,
    )?;

    d.stage(0.65, "the stacking socket")?;
    // A slab on top of the plate, with the baseplate's pocket cut into it. Built
    // whether or not it is wanted: a configuration rule cannot drive a feature
    // that was never created, so leaving it out would make `style` silently do
    // nothing. It is cheap here — four features, no pattern.
    let (s0, s1) = ring("0*{pitch}");
    d.rrect(
        "Socket slab outline",
        "{socket_z}",
        (&s0.0, &s0.1),
        (&s1.0, &s1.1),
        "{corner_r}",
    )?;
    let slab = d.extrude(
        "Socket slab",
        "Socket slab outline",
        "{socket_h}",
        Taper::None,
        Op::Join,
        Body::Own,
    )?;

    let mut socket: Vec<(&str, u64, &str)> = vec![("socketslab", slab, "Socket slab")];
    // TOP DOWN, and that is not a style choice.
    //
    // Cut bottom-up — chamfer, wall, flare, the order the baseplate uses — and
    // after the first two the cavity is a hole with solid slab still over it: a
    // sealed void. The kernel validates after EVERY boolean, so that
    // intermediate state is refused on its own, even though the flare would
    // have opened it on the very next feature. "Bad Inner shells: Inner shell
    // is not geometrically inside its containing outerShell", on the wall cut.
    //
    // The baseplate gets away with the other order because its pocket opens
    // onto the plate's underside from the first cut. A lid's socket has the
    // top plate beneath it, so it can only be opened from above.
    for (id, sketch, feature, plane, inset, radius, dist, taper) in [
        (
            "socketc2",
            "Socket flare base",
            "Socket flare cut",
            "{socket_z} + {s_c1} + {s_wall}",
            "{s_i_mid}",
            "{s_r_mid}",
            "{socket_flare_cut}",
            Taper::Out,
        ),
        (
            "socketwall",
            "Socket middle",
            "Socket wall cut",
            "{socket_z} + {s_c1}",
            "{s_i_mid}",
            "{s_r_mid}",
            "{s_wall}",
            Taper::None,
        ),
        (
            "socketc1",
            "Socket bottom",
            "Socket chamfer cut",
            "{socket_z}",
            "{s_i_bot}",
            "{s_r_bot}",
            "{s_c1}",
            Taper::Out,
        ),
    ] {
        let (c0, c1) = ring(inset);
        d.rrect(sketch, plane, (&c0.0, &c0.1), (&c1.0, &c1.1), radius)?;
        let fid = d.extrude(feature, sketch, dist, taper, Op::Cut, Body::Own)?;
        socket.push((id, fid, feature));
    }

    d.stage(0.9, "switching the socket to the style asked for")?;
    // A row has to exist before any rule is accepted, and the row is the
    // design's rather than this object's — asserting a name the table already
    // has just updates it, so a second object is harmless.
    d.config_row("As generated")?;
    // One pair per feature, never one rule: `drive_suppression` applies while
    // its condition holds and is NOT reverted when it stops, so a single rule
    // would leave the socket off for good.
    d.toggles(&switched_by("style", "eq", "ne", "0", &socket))?;
    if l.style == 0 {
        d.suppress_now(&[
            "Socket slab",
            "Socket chamfer cut",
            "Socket wall cut",
            "Socket flare cut",
        ])?;
    }

    d.stage(1.0, "done")?;
    d.view_fit()?;
    Ok((l.grid_x * l.grid_y, d.calls()))
}
