//! Every Gridfinity dimension, and nothing else.
//!
//! Each value traces to `spec/DIMENSIONS.md`, which records its source and how
//! confident we are in it. Values marked `choice` there are fit allowances
//! rather than specification — they are defaults for a user parameter, never
//! constants to build against.
//!
//! Several numbers that other implementations carry independently are *derived*
//! here, because measurement showed they are consequences rather than choices
//! (DIMENSIONS §7.5): a corner radius follows its chamfer, and the stacking
//! lip's socket is the bin's own foot.

/// Grid pitch. Agreed by every source.
pub const PITCH: f64 = 42.0;
/// One height unit.
pub const UNIT_H: f64 = 7.0;

/// Total gap between a bin and its grid cell, applied **once per bin, not per
/// cell** — measured: a 1×1 bin is 41.38 wide and a 2×1 is 83.38. A fit
/// allowance, so a parameter: the written sources say 0.5, a real generator
/// uses 0.62.
pub const CLEARANCE: f64 = 0.5;

/// Outer corner radius at the top of the foot.
pub const CORNER_R: f64 = 3.75;

/// The foot, bottom to top: 45° chamfer, straight wall, 45° flare.
pub const FOOT_C1: f64 = 0.8;
pub const FOOT_WALL: f64 = 1.8;
pub const FOOT_C2: f64 = 2.15;

/// How far the foot stands proud of a baseplate pocket (foot 4.75, pocket
/// 4.65). Inferred from the measured total height.
pub const STACK_GAP: f64 = 0.1;

/// How far dividers, the scoop and the label shelf stop under the lip, clear of
/// the feet of a bin stacked on top.
pub const STACK_ROOM: f64 = 1.0;

/// Flat left at the lip's tip instead of a knife edge. The measured part rounds
/// it by 0.1; a flat prints the same and avoids a degenerate top face.
pub const LIP_LAND: f64 = 0.1;
/// The lip's vertical section below the socket. Measured.
pub const LIP_VERT: f64 = 1.2;

/// The **thin** stacking lip, measured on `bin-1x1x6-lip-thin.stl`
/// (`spec/DIMENSIONS.md` §7.2): 0.75 chamfer, 1.8 vertical, 1.95 flare,
/// reaching in 1.95 at its deepest.
///
/// Only two of those are independent, which is the useful part. At 45° the
/// flare's height has to equal the inset it closes (1.95, and the measurement
/// says 1.950), and the chamfer's height has to be the inset less the wall
/// (1.95 − 1.2 = 0.75, and the measurement says 0.750). So the two measured
/// chamfers are confirmation rather than input.
///
/// A different shape from the default lip, not a trimmed one: the default is
/// the foot profile, 0.8/1.8/2.15. The written sources describe **this** style.
pub const THIN_INSET: f64 = 1.95;
/// The thin lip's vertical section. Measured, and the same 1.8 as the default
/// lip's — kept separate because the measurement is independent, not because
/// the two are known to be tied.
pub const THIN_WALL: f64 = 1.8;

/// Baseplate pocket, bottom to top. Measured; the top is **one** 2.15 chamfer,
/// not 1.75 plus a vertical ledge.
pub const PLATE_C1: f64 = 0.7;
pub const PLATE_WALL: f64 = 1.8;
pub const PLATE_C2: f64 = 2.15;
/// Baseplate outer radius, which is also the pocket's radius at the top: the
/// ridges between cells are knife edges, so the plate's outer corner *is* a
/// pocket corner.
pub const PLATE_R: f64 = 4.0;

/// How far apart separate Gridfinity objects are placed in one design.
///
/// Not a Gridfinity dimension at all — a layout convenience. Each object is
/// made by its own action and they would otherwise all start at the origin and
/// interpenetrate. It seeds a per-object `x0`, which is a parameter, so moving
/// an object afterwards is editing one number.
pub const LAYOUT_GAP: f64 = 10.0;

/// Defaults for quantities that are fit allowances or taste, not specification.
pub mod default {
    pub const WALL: f64 = 1.2;
    pub const DIVIDER: f64 = 1.2;
    pub const INSIDE_R: f64 = 1.85;
    pub const MAGNET_D: f64 = 6.5;
    pub const MAGNET_DEPTH: f64 = 2.4;
    pub const SCREW_D: f64 = 3.0;
    pub const SCREW_DEPTH: f64 = 6.0;
    pub const SLIT: f64 = 0.2;
    /// How much wider the slit and its square are than the screw hole, in
    /// total — 0.01 mm each side. **Measured** from SolidCraft's own
    /// `solid.hole` `bridge`, which builds the same construction; see
    /// `spec/DIMENSIONS.md` §4a for the method. Not in any written source.
    pub const SLIT_GAP: f64 = 0.02;
    pub const SCOOP_R: f64 = 21.0;
    /// The **bin's label** shelf, not the wall shelf: `SHELF_BACK` and the
    /// `SHELF_GUSSET_*` values below belong to the `shelf` object.
    pub const SHELF_W: f64 = 12.0;
    pub const SHELF_T: f64 = 1.2;

    /// A wall shelf's back plate thickness.
    ///
    /// **Measured, indirectly.** A Skådis T-clip seat is 5.400 mm deep
    /// (`spec/MOUNTS.md`, read off `Clip Seat.step`), so a plate at least this
    /// thick can still take a seat when the mount phase adds one. Nothing the
    /// shelf builds today needs it, which is exactly why it is a parameter: a
    /// shelf that is not going on a pegboard can have a thinner one.
    pub const SHELF_BACK: f64 = 5.4;
    /// How far the back plate reaches below the deck. `choice`: it is what the
    /// brace ribs land on, so it defaults to the brace's own reach.
    pub const SHELF_BACK_BELOW: f64 = 20.0;
    /// How far the back plate reaches above the deck. `choice`, and the number
    /// comes from the seat again: a 20 mm square at 45° is 28.3 mm across its
    /// diagonal, so this holds one seat clear of the deck.
    pub const SHELF_BACK_ABOVE: f64 = 30.0;
    /// A brace rib's reach, out along the deck and down the plate. Equal
    /// because the rib is a 45° triangle, which prints unsupported in the
    /// shelf's own orientation. `choice`.
    pub const SHELF_GUSSET_LEG: f64 = 20.0;
    /// A brace rib's thickness. `choice`: two 1.2 mm walls.
    pub const SHELF_GUSSET_T: f64 = 2.4;

    /// How much narrower a lid's plug is than the lip socket it drops into.
    ///
    /// **Measured** off an Anylid mesh (`spec/DIMENSIONS.md` §8): its plug is
    /// 0.8 / 1.8 / **1.90** against this project's foot at 0.8 / 1.8 / 2.15 —
    /// the same profile with its flare shortened by 0.25, which drops the
    /// total and the bottom inset by 0.25 each and leaves the chamfer and the
    /// vertical alone. A fit allowance, so printer- and filament-dependent: a
    /// parameter, never a constant.
    pub const LID_FIT: f64 = 0.25;
    /// A lid's top plate. `choice`: Anylid uses 0.8 and both print, so this
    /// follows the project's own wall default instead.
    pub const LID_PLATE: f64 = 1.2;
    /// The rim left under that plate. The lid is hollow below it — a solid
    /// plug would be about 7,750 mm3 of plastic on a 1x1.
    pub const LID_RIM: f64 = 1.2;
}

/// The smallest corner radius a lid's hollow may have.
///
/// Not a Gridfinity dimension — a kernel accommodation, and a safe one. The
/// hollow is inset further than the outer radius (3.90 against 3.75 at the
/// defaults), and the true inward offset of a rounded rectangle past its own
/// radius has **square** corners. `sketch.rectangle.rounded` refuses a radius
/// of 0: "radius must be positive". Rounding the corner instead only makes the
/// cavity *smaller* — area is `w*h - K*r^2`, so a larger radius removes less —
/// so a floor here always leaves more material than a true offset would, never
/// less. `volume.rs` applies the same floor, so the arithmetic still matches
/// the kernel exactly.
pub const LID_HOLLOW_R: f64 = 0.4;

/// A stacking lid's socket: the baseplate's pocket, `LIP_LAND` shallower.
///
/// The land is not cosmetic. A flare that reaches full width exactly at the
/// slab's top face leaves the rim a **knife edge**, and the kernel refuses the
/// boolean outright: "Bad Inner shells: Inner shell is not geometrically
/// inside its containing outerShell". Measured — every lid above 1x1 failed on
/// it, and 1x1 passed only by luck. The bin's lip carries `LIP_LAND` for the
/// same reason, which is why this reuses it rather than inventing a number.
///
/// The cost is that a bin stands `STACK_GAP + LIP_LAND` proud of a lid rather
/// than `STACK_GAP`: 0.2 instead of 0.1. The horizontal fit is unchanged, so
/// the bin locates exactly as it does on a baseplate.
pub const fn lid_socket_h() -> f64 {
    PLATE_C1 + PLATE_WALL + PLATE_C2 - LIP_LAND
}

/// A lid's plug: the foot with its flare shortened by the fit allowance.
pub const fn lid_plug_h(fit: f64) -> f64 {
    FOOT_C1 + FOOT_WALL + FOOT_C2 - fit
}

/// The foot's height, and so the offset between a bin's height in units and its
/// real one: total = `grid_z * UNIT_H + FOOT_H + STACK_GAP`.
pub const fn foot_h() -> f64 {
    FOOT_C1 + FOOT_WALL + FOOT_C2
}

/// The baseplate's height.
pub const fn plate_h() -> f64 {
    PLATE_C1 + PLATE_WALL + PLATE_C2
}
