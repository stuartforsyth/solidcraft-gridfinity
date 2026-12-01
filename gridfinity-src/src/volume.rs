//! What a bin and a baseplate *should* measure, computed from the spec alone.
//!
//! Nothing here reads a model. That is the point: a feature that quietly does
//! nothing still reports success, so the only thing that can tell a cut which
//! missed from one that worked is an expectation derived independently. A wrong
//! model and a wrong expectation cannot agree by accident.
//!
//! `scripts/sweep.py` carries the same arithmetic in Python and checks it
//! against the hand-built reference designs across the whole parameter range.
//! Keep the two in step: if a term changes here, it changes there.
//!
//! Every closed form is exact. The one integral that has no tidy closed form —
//! the corner overlap below — is evaluated after a substitution that makes its
//! integrand analytic, so quadrature reaches machine precision instead of the
//! four decimals a naive sum gets.

use std::f64::consts::PI;

use crate::spec;

/// A rounded rectangle of sides `w` by `h` with radius `r` has area
/// `w*h - K*r^2`: the four quarter-circles replace four corner squares.
const K: f64 = 4.0 - PI;

/// Area of a rounded rectangle.
fn rrect(w: f64, h: f64, r: f64) -> f64 {
    w * h - K * r * r
}

/// Volume of a rounded-rectangle prism of square side `side` and corner radius
/// `radius`, tapered 45 degrees outward over height `h`.
fn taper(side: f64, radius: f64, h: f64) -> f64 {
    ((side + 2.0 * h).powi(3) - side.powi(3)) / 6.0
        - K * ((radius + h).powi(3) - radius.powi(3)) / 3.0
}

/// One foot: a 45 degree chamfer, a straight section, a 45 degree flare.
pub fn one_foot() -> f64 {
    let top = spec::PITCH - spec::CLEARANCE;
    let (r_mid, mid) = (spec::CORNER_R - spec::FOOT_C2, top - 2.0 * spec::FOOT_C2);
    let (r_bot, bot) = (r_mid - spec::FOOT_C1, mid - 2.0 * spec::FOOT_C1);
    taper(bot, r_bot, spec::FOOT_C1)
        + (mid * mid - K * r_mid * r_mid) * spec::FOOT_WALL
        + taper(mid, r_mid, spec::FOOT_C2)
}

/// Volume of a prism whose cross-section is a rounded rectangle inset
/// linearly from `i0` to `i1` over height `h`.
///
/// Simpson's rule is **exact** here rather than approximate: the area of a
/// rounded rectangle is quadratic in its inset, and Simpson integrates any
/// quadratic exactly.
fn inset_seg(area: impl Fn(f64) -> f64, i0: f64, i1: f64, h: f64) -> f64 {
    h * (area(i0) + 4.0 * area((i0 + i1) / 2.0) + area(i1)) / 6.0
}

/// How much of a full-width prism across a compartment lands in material that
/// is already solid, and so adds nothing.
///
/// The scoop and the label shelf are each extruded across the whole width of a
/// compartment, but the compartment void is a **rounded** rectangle. Near the
/// two corners of the wall the prism hangs off, the void is narrower than the
/// full width, and the prism there sits in the wall. At depth `u` into the
/// compartment the two sides together are short by
/// `2*(r - sqrt(2*r*u - u^2))`, and `height_at(u)` is how tall the prism is.
///
/// So the overlap is
///
/// ```text
///     ∫₀ʳ 2·(r − √(2ru − u²))·height_at(u) du
/// ```
///
/// which has no tidy closed form for the scoop, whose own profile is a second
/// circle. Integrating it directly converges badly: `√(2ru − u²)` behaves like
/// `√u` at the origin, so its derivative is unbounded there and a midpoint sum
/// needs hundreds of thousands of steps for four decimals.
///
/// Substituting `u = r(1 − cos θ)` removes the singularity outright. Then
/// `√(2ru − u²) = √(r² − (r−u)²) = r·sin θ` and `du = r·sin θ·dθ`, giving
///
/// ```text
///     2r² ∫₀^{π/2} (1 − sin θ)·sin θ·height_at(r(1 − cos θ)) dθ
/// ```
///
/// whose integrand is analytic on a closed interval. Composite Simpson then
/// converges as `h⁴`, which is measured rather than assumed: against the closed
/// form that *does* exist for the shelf's linear profile, the error falls
/// 7.1e-10 → 2.8e-12 → 3.2e-14 as the steps go 256 → 1024 → 4096, a clean
/// factor of 256 per quartering of the step. 4096 is therefore round-off
/// limited, and the term it computes is itself only ~16 mm³ of a ~27,500 mm³
/// bin, so it contributes nothing to the 1e-9 the test cases compare at.
///
/// `overlap_is_exact_for_a_linear_profile` pins it against that closed form and
/// `overlap_has_converged` checks that refining the step further changes
/// nothing.
fn corner_overlap(r: f64, height_at: impl Fn(f64) -> f64) -> f64 {
    corner_overlap_in(4096, r, height_at)
}

/// `corner_overlap` with the step count exposed, so a test can refine it.
fn corner_overlap_in(steps: usize, r: f64, height_at: impl Fn(f64) -> f64) -> f64 {
    debug_assert!(
        steps.is_multiple_of(2),
        "composite Simpson needs an even step count"
    );
    let h = (PI / 2.0) / steps as f64;
    let f = |theta: f64| {
        let (sin, cos) = theta.sin_cos();
        (1.0 - sin) * sin * height_at(r * (1.0 - cos))
    };
    let mut sum = f(0.0) + f(PI / 2.0);
    for i in 1..steps {
        let w = if i.is_multiple_of(2) { 2.0 } else { 4.0 };
        sum += w * f(i as f64 * h);
    }
    2.0 * r * r * sum * h / 3.0
}

/// One compartment's scoop: a 45-degree-tangent fillet of material in the
/// floor-to-front-wall corner, swept across the compartment.
pub fn scoop(comp_w: f64, radius: f64, inside_r: f64) -> f64 {
    // The fillet's cross-section: a square minus a quarter circle.
    let area = radius * radius * (1.0 - PI / 4.0);
    area * comp_w
        - corner_overlap(inside_r, |u| {
            // The scoop's own profile, a circle of its radius.
            radius - (2.0 * radius * u - u * u).max(0.0).sqrt()
        })
}

/// One compartment's label shelf: a ledge on the back wall with a 45 degree
/// underside, so it prints without support.
pub fn shelf(comp_w: f64, width: f64, thickness: f64, inside_r: f64) -> f64 {
    let area = width * thickness + width * width / 2.0;
    area * comp_w
        - corner_overlap(inside_r, |u| {
            // Thickness plus what is left of the 45 degree underside. Clamped
            // at zero for the short-bin case where the shelf is narrower than
            // the corner radius and so does not reach this deep at all.
            (thickness + width - u).max(0.0)
        })
}

/// Net material the stacking lip adds.
///
/// Built as a slab refilling the top of the interior with the foot socket cut
/// back out of it, because `drive_parameter` does not fire on a parameter
/// change and so no other feature's dimensions may depend on the lip toggle.
/// The socket's profile *is* the bin's own foot — it is what the next bin's
/// foot drops into.
pub fn lip(bx: f64, by: f64, cells: f64, comp_void: f64, wall: f64, region: f64) -> f64 {
    let inset_max = spec::FOOT_C1 + spec::FOOT_C2;
    let top = spec::FOOT_C2 - spec::LIP_LAND;
    let taper_h = inset_max - wall;
    let area = |i: f64| rrect(bx - 2.0 * i, by - 2.0 * i, spec::CORNER_R - i);
    let seg = |i0: f64, i1: f64, h: f64| inset_seg(area, i0, i1, h);

    let socket = seg(spec::FOOT_C2, spec::LIP_LAND, top)
        + seg(spec::FOOT_C2, spec::FOOT_C2, spec::FOOT_WALL)
        + seg(inset_max, spec::FOOT_C2, spec::FOOT_C1)
        + seg(inset_max, inset_max, spec::LIP_VERT)
        + seg(wall, inset_max, taper_h);

    // The slab only adds material where the compartments left a void.
    region * cells * comp_void - socket
}

/// Net material the **thin** stacking lip adds.
///
/// Same shape of calculation as [`lip`] — a slab over the interior with a
/// socket cut back out — but its own three stages rather than the default's
/// five: the chamfer off the wall, the vertical, and the flare. There is no
/// vertical section below the socket and no separate approach; the chamfer *is*
/// the approach, which is what makes the region 4.40 rather than 7.60.
pub fn thin_lip(bx: f64, by: f64, cells: f64, comp_void: f64, wall: f64, region: f64) -> f64 {
    let inset = spec::THIN_INSET;
    let area = |i: f64| rrect(bx - 2.0 * i, by - 2.0 * i, spec::CORNER_R - i);
    let seg = |i0: f64, i1: f64, h: f64| inset_seg(area, i0, i1, h);

    let socket = seg(wall, inset, inset - wall)
        + seg(inset, inset, spec::THIN_WALL)
        + seg(inset, spec::LIP_LAND, inset - spec::LIP_LAND);

    region * cells * comp_void - socket
}

/// The baseplate's pocket, cut once per cell.
pub fn pocket() -> f64 {
    let area = |i: f64| (spec::PITCH - 2.0 * i).powi(2) - K * (spec::PLATE_R - i).powi(2);
    let seg = |i0: f64, i1: f64, h: f64| inset_seg(area, i0, i1, h);
    let i_mid = spec::PLATE_C2;
    let i_bot = spec::PLATE_C2 + spec::PLATE_C1;
    seg(i_bot, i_mid, spec::PLATE_C1)
        + seg(i_mid, i_mid, spec::PLATE_WALL)
        + seg(i_mid, 0.0, spec::PLATE_C2)
}

/// A perimeter profile on a lid's footprint: rounded-rectangle segments inset
/// from the outer wall, each `(from, to, height)`.
///
/// A lid's profiles run **once round the outside**, not once per cell. The
/// measurement says so: the stacking feature adds 1045.8 mm3 to a 1x1 but only
/// 2236.6 to a 1x2, and nothing patterned per cell scales like that
/// (`spec/DIMENSIONS.md` §8).
fn lid_profile(bx: f64, by: f64, segs: &[(f64, f64, f64)]) -> f64 {
    let area = |i: f64| rrect(bx - 2.0 * i, by - 2.0 * i, spec::CORNER_R - i);
    segs.iter()
        .map(|&(i0, i1, h)| inset_seg(area, i0, i1, h))
        .sum()
}

/// A lid's plug, which seats in a bin's stacking lip: the **foot** profile
/// (§2) with its flare shortened by `fit`.
pub fn lid_plug(bx: f64, by: f64, fit: f64) -> f64 {
    let c2 = spec::FOOT_C2 - fit;
    lid_profile(
        bx,
        by,
        &[
            (c2 + spec::FOOT_C1, c2, spec::FOOT_C1),
            (c2, c2, spec::FOOT_WALL),
            (c2, 0.0, c2),
        ],
    )
}

/// What the hollow under a lid's plate takes back out of the plug.
pub fn lid_hollow(bx: f64, by: f64, fit: f64, rim: f64) -> f64 {
    let i = spec::FOOT_C2 - fit + spec::FOOT_C1 + rim;
    // The same floor the model applies — see `spec::LID_HOLLOW_R`. Past the
    // outer radius the true offset has square corners, which the kernel will
    // not draw, so both sides round them by the same amount.
    let r = (spec::CORNER_R - i).max(spec::LID_HOLLOW_R);
    rrect(bx - 2.0 * i, by - 2.0 * i, r) * spec::lid_plug_h(fit)
}

/// A stackable lid's socket: a slab of the **baseplate's** height with the
/// baseplate's pocket profile (§5) cut once round the perimeter.
///
/// Deliberately the plate's pocket rather than a lid-specific shape, so a bin
/// seats on a lid exactly as it seats on a baseplate — including the measured
/// 0.1 `STACK_GAP` left under its 4.75 foot.
pub fn lid_socket(bx: f64, by: f64) -> f64 {
    let i_mid = spec::PLATE_C2;
    let i_bot = spec::PLATE_C2 + spec::PLATE_C1;
    let land = spec::LIP_LAND;
    rrect(bx, by, spec::CORNER_R) * spec::lid_socket_h()
        - lid_profile(
            bx,
            by,
            &[
                (i_bot, i_mid, spec::PLATE_C1),
                (i_mid, i_mid, spec::PLATE_WALL),
                // Stops `land` short of full width, so the rim's top is a thin
                // flat and not a knife edge — the same reason the bin's lip has
                // one. See `spec::lid_socket_h`.
                (i_mid, land, spec::PLATE_C2 - land),
            ],
        )
}

/// A lid's top plate, at the full footprint.
pub fn lid_plate(bx: f64, by: f64, thickness: f64) -> f64 {
    rrect(bx, by, spec::CORNER_R) * thickness
}

/// The slab a baseplate starts as.
pub fn plate_slab(px: f64, py: f64) -> f64 {
    rrect(px, py, spec::PLATE_R) * spec::plate_h()
}

/// The flat strip of deck between the back plate and the first cell, which is
/// what holds a bin clear of a seated Skådis clip.
///
/// Exactly `span_x * set * plate_h`, with **no corner term**, even though the
/// deck is a rounded rectangle: [`rrect`] subtracts `K * r²` for the four
/// corners regardless of the slab's depth, so deepening it by `set` adds a
/// plain rectangular strip and the correction cancels. The two-slab
/// difference and this product agree to the bit, which
/// `the_ledge_is_a_plain_strip` pins.
pub fn shelf_ledge(span_x: f64, set: f64) -> f64 {
    span_x * set * spec::plate_h()
}

/// A wall shelf's back plate: a plain slab, square-cornered.
///
/// No rounding to account for, unlike every other prism here. The deck's 4 mm
/// corner radius would round the plate's **vertical** corners, and the plate is
/// thinner than that radius, so `shelf.rs` draws a plain rectangle instead.
pub fn shelf_back(span_x: f64, thickness: f64, height: f64) -> f64 {
    span_x * thickness * height
}
/// A wall shelf's brace: `ribs` trapezoidal prisms.
///
/// **Only the ramp is at 45°, and that is the only part that needs to be.** A
/// right triangle with its vertical leg on the plate forces the rib to reach
/// out exactly as far as it reaches down, which makes a deep shelf's brace
/// demand an absurdly tall plate. A flat-bottomed web reaching `reach` out and
/// `leg` down, with the last `leg` of it rising at 45°, holds the deck just as
/// far out with none of that height — and the flat run is not an overhang at
/// all, so nothing about printing it is worse. Stuart's correction, drawn over
/// a screenshot, 2026-12-01.
///
/// Nothing is subtracted for where they meet the rest of the shelf, and that is
/// a claim rather than an omission: a rib occupies `y` from the plate's front
/// face forward and `z` from the deck's underside down, so it touches the plate
/// and the deck **across faces** and interpenetrates neither. The same holds
/// for the plate against the deck. `the_shelf_is_three_pieces_that_never_overlap`
/// in `lib.rs` pins it.
pub fn shelf_gusset(ribs: f64, reach: f64, leg: f64, thickness: f64) -> f64 {
    // A trapezoid, not a triangle: `reach` along the deck, `leg` down the
    // plate, and only the last `leg` of it ramping at 45°. Parallel sides
    // `reach` and `reach - leg`, height `leg`.
    ribs * (reach * leg - leg * leg / 2.0) * thickness
}

/// What one Skådis clip seat takes out of the back plate.
///
/// Two cuts, and they do **not** overlap in any way the arithmetic has to
/// correct for, which is worth stating because it is not obvious:
///
/// - a **conical recess** from the plate's outer face down to the ledge, from
///   `R_IN` at the bottom to `r_out(back)` at the face — a plain frustum;
/// - a **through-slot** the clip's foot passes, 5.2 × 15.2 with semicircular
///   ends, cut through the whole plate.
///
/// The slot is cut through the recess as well, so the two share the recess's
/// depth. But every point of the slot lies inside the recess's *smallest*
/// circle: a stadium 15.2 long reaches 7.6 from its centre at its furthest,
/// and `R_IN` is 7.7. (A 5.2 × 15.2 **rectangle** would reach 8.03 and this
/// would be false — the rounded ends are what make it true.) So the union is
/// the frustum plus the slot's area over the ledge alone, with no overlap term
/// and no integral. `the_slot_hides_inside_the_recess` pins the inequality,
/// and `Shelf::validate` refuses a slot edited past it.
pub fn shelf_seat(back: f64) -> f64 {
    let (r_in, r_out) = (spec::mount::R_IN, spec::mount::r_out(back));
    let frustum =
        PI / 3.0 * spec::mount::recess(back) * (r_in * r_in + r_in * r_out + r_out * r_out);
    frustum + slot_area() * spec::mount::LEDGE
}

/// The cross-section of the clip slot: a stadium, `SLOT_W` wide and `SLOT_L`
/// long overall — a rectangle plus the two semicircular ends, which together
/// are one circle.
pub fn slot_area() -> f64 {
    let (w, l) = (spec::mount::SLOT_W, spec::mount::SLOT_L);
    w * (l - w) + PI * (w / 2.0).powi(2)
}

/// The prism a bin's body starts as, above the feet.
pub fn body_prism(bx: f64, by: f64, above: f64) -> f64 {
    rrect(bx, by, spec::CORNER_R) * above
}

/// One compartment's void cross-section.
pub fn comp_void(comp_w: f64, comp_d: f64, inside_r: f64) -> f64 {
    rrect(comp_w, comp_d, inside_r)
}

/// Area of a circle of radius `r` clipped to a strip of width `w` through its
/// centre — the printable slit's slot layer, whose ends follow the magnet
/// pocket's wall rather than cutting straight across.
///
/// ```text
///     ∫_{-w/2}^{w/2} 2√(r² − y²) dy  =  2·[ a√(r² − a²) + r²·asin(a/r) ],  a = w/2
/// ```
///
/// Measured against SolidCraft's own `solid.hole` `bridge`, which builds the
/// same construction: `spec/DIMENSIONS.md` §4a.
pub fn clipped_strip(r: f64, w: f64) -> f64 {
    let a = w / 2.0;
    if a >= r {
        return PI * r * r;
    }
    2.0 * (a * (r * r - a * a).sqrt() + r * r * (a / r).asin())
}

/// What the printable slit removes at one hole, beyond the screw hole that
/// already passes through both of its layers.
///
/// Two layers, each `slit` thick, between the magnet pocket's floor and the
/// screw hole: the slot, then the square. Both are wider than the screw hole
/// by `gap` in total, so each contributes its own area less the screw circle's.
pub fn slit(magnet_d: f64, screw_d: f64, slit: f64, gap: f64) -> f64 {
    let w = screw_d + gap;
    let screw = PI * (screw_d / 2.0).powi(2);
    let slot = clipped_strip(magnet_d / 2.0, w);
    let square = w * w;
    slit * ((slot - screw) + (square - screw))
}

/// A cylinder, for the base holes. They are extrude-cuts rather than
/// `solid.hole` counterbores, so every void is a plain cylinder.
pub fn cylinder(diameter: f64, depth: f64) -> f64 {
    PI * (diameter / 2.0).powi(2) * depth
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The overlap integral by brute force, the way `sweep.py` did it: a
    /// midpoint sum over `u` with no substitution. Slow and only good to a few
    /// decimals, which is exactly why production does not use it — but it is
    /// derived from the integral independently, so it is worth agreeing with.
    fn overlap_by_brute_force(r: f64, height_at: impl Fn(f64) -> f64) -> f64 {
        const STEPS: usize = 2_000_000;
        let h = r / STEPS as f64;
        let mut sum = 0.0;
        for i in 0..STEPS {
            let u = (i as f64 + 0.5) * h;
            sum += 2.0 * (r - (2.0 * r * u - u * u).max(0.0).sqrt()) * height_at(u);
        }
        sum * h
    }

    #[test]
    fn overlap_is_exact_for_a_linear_profile() {
        // A linear `height_at` is the shelf's, and that case *does* have a
        // closed form. Substituting w = r - u:
        //   ∫₀ʳ (r - √(r²-w²))(A + w) dw  with A = thickness + width - r
        //     = A·r²(1 - π/4) + r³/6
        // because ∫₀ʳ√(r²-w²)dw = πr²/4 and ∫₀ʳ w√(r²-w²)dw = r³/3.
        let r = spec::default::INSIDE_R;
        for (thickness, width) in [(1.2, 12.0), (0.8, 3.0), (2.0, 20.0)] {
            let a = thickness + width - r;
            let exact = 2.0 * (a * r * r * (1.0 - PI / 4.0) + r.powi(3) / 6.0);
            let got = corner_overlap(r, |u| thickness + width - u);
            assert!(
                (got - exact).abs() < 1e-12,
                "{got} against the closed form {exact}"
            );
            // And the order of the rule itself: quartering the step must cut
            // the error by about 256, or it is not the fourth-order rule the
            // step count was chosen against.
            let coarse = (corner_overlap_in(256, r, |u| thickness + width - u) - exact).abs();
            let finer = (corner_overlap_in(1024, r, |u| thickness + width - u) - exact).abs();
            assert!(
                (coarse / finer) > 100.0,
                "error fell only {:.0}x, so this is not fourth order",
                coarse / finer
            );
        }
    }

    #[test]
    fn overlap_has_converged() {
        // Doubling the step count must not move the answer. Checked on the
        // scoop's profile, which is the one with no closed form to compare to.
        let r = spec::default::INSIDE_R;
        let radius = spec::default::SCOOP_R;
        let profile = |u: f64| radius - (2.0 * radius * u - u * u).max(0.0).sqrt();
        let used = corner_overlap(r, profile);
        let finer = corner_overlap_in(8192, r, profile);
        assert!((used - finer).abs() < 1e-12, "{used} against {finer}");
    }

    #[test]
    fn overlap_agrees_with_the_brute_force_sum() {
        // sweep.py's docstring records 16.1038 mm3, predicted and measured on
        // the model, for the scoop at inside_r 1.85 and scoop radius 14. Both
        // routes must land there.
        let r = 1.85;
        let radius = 14.0;
        let profile = |u: f64| radius - (2.0 * radius * u - u * u).max(0.0).sqrt();
        let quick = corner_overlap(r, profile);
        let slow = overlap_by_brute_force(r, profile);
        assert!(
            (quick - 16.1038).abs() < 5e-5,
            "{quick} is not the measured 16.1038"
        );
        // The brute-force sum is only good to a few decimals, hence the loose
        // bound: it is a check on the derivation, not on the precision.
        assert!((quick - slow).abs() < 1e-3, "{quick} against {slow}");
    }

    #[test]
    fn the_slit_matches_what_solidcraft_bridge_builds() {
        // Measured on 2026-11-28 against 0.51.1 by slicing a counterbored hole
        // with a 0.04 mm probe; see spec/DIMENSIONS.md 4a. The slot's area at
        // a 6.5 mm pocket and a 3 mm hole came to 18.898911 mm2, and a profile
        // rebuilt independently as two lines and two arcs cut exactly that.
        let slot = clipped_strip(6.5 / 2.0, 3.0 + 0.02);
        assert!((slot - 18.898911).abs() < 1e-6, "{slot}");
        // And at the other combinations probed.
        for (cb, sd, want) in [
            (6.5, 4.0, 24.352473),
            (8.0, 3.0, 23.573237),
            (8.0, 4.0, 30.750016),
        ] {
            let got = clipped_strip(cb / 2.0, sd + 0.02);
            assert!(
                (got - want).abs() < 1e-6,
                "cb {cb} sd {sd}: {got} not {want}"
            );
        }
        // The square's side is that same width, so its area is the side
        // squared — which is what the probe read at both hole diameters.
        for (sd, want) in [(3.0_f64, 9.1204), (4.0, 16.1604)] {
            let side = sd + 0.02;
            assert!((side * side - want).abs() < 1e-9, "sd {sd}: {side}");
        }

        // A strip wider than the circle is the whole circle, not more.
        assert!((clipped_strip(1.5, 99.0) - PI * 2.25).abs() < 1e-12);

        // The whole slit removes a little under 3 mm3 at the stock sizes, and
        // scales with the bridging height.
        let one = slit(6.5, 3.0, 0.2, 0.02);
        assert!((one - 2.776429).abs() < 1e-5, "{one}");
        let thicker = slit(6.5, 3.0, 0.4, 0.02);
        assert!((thicker - 2.0 * one).abs() < 1e-12);
    }

    #[test]
    fn a_foot_is_the_size_the_reference_model_measured() {
        // 4.75 mm tall, and the profile is fixed by the spec.
        assert!((spec::foot_h() - 4.75).abs() < 1e-12);
        assert!(one_foot() > 0.0);
    }
}
