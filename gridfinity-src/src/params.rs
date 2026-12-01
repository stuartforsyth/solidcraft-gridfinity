//! What the dialog sends, and what we refuse.
//!
//! The host draws the dialog from `plugin.json`'s input schema and checks types
//! and ranges before we see anything, so this layer exists for the checks the
//! schema cannot express — ones that depend on more than one field.

use serde_json::Value;

use crate::spec;
use crate::volume;

/// A field the user got wrong, named so the host can point at it.
pub type Invalid = (String, String);

fn bad(field: &str, why: impl Into<String>) -> Invalid {
    (field.to_owned(), why.into())
}

/// The names the dialog offers for `base_holes`, each at the number the model
/// uses.
///
/// Two constraints meet here and they pull opposite ways. **The dialog can only
/// draw a dropdown on strings** — the renderer matches `("string", true)` and
/// nothing else, and one undrawable field blanks the entire form
/// (`FINDINGS.md` §0, which cost this project three releases). But **the
/// parameter written into the design has to be a number**, because the
/// configuration rules compare it with `eq` and `ge`, and those rules are what
/// make the option editable in the parameters table afterwards.
///
/// So the schema offers names, the model carries numbers, and this table is the
/// only thing that crosses between them. `plugin.json`'s `enum` must list
/// exactly these, in this order — `every_dropdown_offers_exactly_the_names_the
/// _builder_resolves` in `lib.rs` fails if they drift, because nothing else
/// would notice: every test case, every MCP call and every `--param` passes the
/// number.
pub const BASE_HOLES: &[&str] = &["none", "magnet", "screw", "slit"];

/// The same, for `stacking_lip`. See [`BASE_HOLES`] for why it works this way.
pub const STACKING_LIP: &[&str] = &["none", "stacking", "thin"];

#[derive(Clone, Debug, PartialEq)]
pub struct Bin {
    pub grid_x: u32,
    pub grid_y: u32,
    pub grid_z: u32,
    pub wall: f64,
    pub div_x: u32,
    pub div_y: u32,
    /// Indexes [`BASE_HOLES`]: 0 none, 1 magnet, 2 magnet and screw, 3 with
    /// the printable slit.
    pub base_holes: u32,
    pub magnet_d: f64,
    pub magnet_depth: f64,
    /// Indexes [`STACKING_LIP`]: 0 none, 1 the stacking profile, 2 the thin
    /// one.
    pub stacking_lip: u32,
    pub scoop: bool,
    pub label_shelf: bool,
}

impl Default for Bin {
    fn default() -> Self {
        Bin {
            grid_x: 2,
            grid_y: 1,
            grid_z: 3,
            wall: spec::default::WALL,
            div_x: 1,
            div_y: 1,
            base_holes: 2,
            magnet_d: spec::default::MAGNET_D,
            magnet_depth: spec::default::MAGNET_DEPTH,
            stacking_lip: 1,
            scoop: false,
            label_shelf: false,
        }
    }
}

impl Bin {
    pub fn from_json(v: &Value) -> Self {
        let d = Bin::default();
        let int = |k: &str, fallback: u32| {
            v.get(k)
                .and_then(Value::as_f64)
                .map_or(fallback, |n| n.round().max(0.0) as u32)
        };
        let num = |k: &str, fallback: f64| v.get(k).and_then(Value::as_f64).unwrap_or(fallback);
        let flag = |k: &str, fallback: bool| v.get(k).and_then(Value::as_bool).unwrap_or(fallback);
        // Every caller through the host sends a **name**, not a number.
        //
        // The host validates params against the input schema before the plugin
        // runs, so once these fields are strings a number is refused outright
        // with "must be of type string" — measured: making the switch failed
        // 6 of 16 plugin cases until each was changed to a name. There is no
        // numeric path left through the host, for MCP, the CLI or a test case.
        //
        // The numeric arm stays anyway, and deliberately. It cannot fire on
        // today's host, but if it is ever reached — a looser host, or the
        // component driven directly — falling back to the default instead would
        // build a bin nobody asked for and report success. Being unreachable is
        // cheaper than being silently wrong.
        //
        // An unrecognised name becomes an out-of-range number rather than the
        // default, for the same reason: `validate` then refuses it by name.
        let choice = |k: &str, names: &[&str], fallback: u32| match v.get(k) {
            Some(Value::String(s)) => names
                .iter()
                .position(|n| n.eq_ignore_ascii_case(s.trim()))
                .map_or(u32::MAX, |i| i as u32),
            other => other
                .and_then(Value::as_f64)
                .map_or(fallback, |n| n.round().max(0.0) as u32),
        };
        Bin {
            grid_x: int("grid_x", d.grid_x),
            grid_y: int("grid_y", d.grid_y),
            grid_z: int("grid_z", d.grid_z),
            wall: num("wall", d.wall),
            div_x: int("div_x", d.div_x),
            div_y: int("div_y", d.div_y),
            base_holes: choice("base_holes", BASE_HOLES, d.base_holes),
            magnet_d: num("magnet_d", d.magnet_d),
            magnet_depth: num("magnet_depth", d.magnet_depth),
            stacking_lip: choice("stacking_lip", STACKING_LIP, d.stacking_lip),
            scoop: flag("scoop", d.scoop),
            label_shelf: flag("label_shelf", d.label_shelf),
        }
    }

    /// Outer size and total external height.
    ///
    /// The clearance comes off **once per bin, not per cell** — measured, and
    /// the difference is 0.62 mm per extra cell if you get it wrong. The height
    /// carries `base_offset` because the measured total is `7n + 4.85`; a bin
    /// built to `7n` would not stack.
    pub fn size(&self) -> (f64, f64, f64) {
        (
            self.grid_x as f64 * spec::PITCH - spec::CLEARANCE,
            self.grid_y as f64 * spec::PITCH - spec::CLEARANCE,
            self.grid_z as f64 * spec::UNIT_H + spec::foot_h() + spec::STACK_GAP,
        )
    }

    /// One compartment's width and depth, and the interior they divide.
    fn compartment(&self) -> (f64, f64) {
        let (bx, by, _) = self.size();
        let (dx, dy) = (self.div_x as f64, self.div_y as f64);
        let div = spec::default::DIVIDER;
        (
            ((bx - 2.0 * self.wall) - (dx - 1.0) * div) / dx,
            ((by - 2.0 * self.wall) - (dy - 1.0) * div) / dy,
        )
    }

    /// How far the stacking lip reaches down the wall, and the highest anything
    /// inside the bin may reach.
    ///
    /// `inner_top` applies **whether or not the lip is on**, because nothing
    /// may depend on a toggle — which also keeps a lipped and a lipless bin
    /// interchangeable.
    fn lip_region(&self) -> f64 {
        let inset = spec::FOOT_C1 + spec::FOOT_C2;
        (spec::FOOT_C2 - spec::LIP_LAND)
            + spec::FOOT_WALL
            + spec::FOOT_C1
            + spec::LIP_VERT
            + (inset - self.wall)
    }

    /// How far the **thin** lip reaches down the wall. Shorter than the
    /// default's, because it has no vertical below the socket and its chamfer
    /// doubles as the approach.
    fn thin_region(&self) -> f64 {
        (spec::THIN_INSET - self.wall) + spec::THIN_WALL + (spec::THIN_INSET - spec::LIP_LAND)
    }

    fn inner_top(&self) -> f64 {
        self.size().2 - self.lip_region() - spec::STACK_ROOM
    }

    /// The scoop's radius and the shelf's width, each clamped to what the
    /// interior height allows. The model clamps them the same way, with
    /// `min()` in the parameter expressions.
    fn scoop_eff(&self) -> f64 {
        spec::default::SCOOP_R.min(self.inner_top() - spec::UNIT_H)
    }

    fn shelf_eff(&self) -> f64 {
        spec::default::SHELF_W.min(self.inner_top() - spec::default::SHELF_T - spec::UNIT_H)
    }

    /// What the bin should measure, computed from the spec.
    ///
    /// Not a convenience: it is the only thing that can tell a cut that missed
    /// from one that worked, because a feature that quietly does nothing still
    /// reports success. The plugin's own test cases assert the **measured**
    /// volume against this one, so a wrong model and a wrong expectation cannot
    /// agree by accident.
    ///
    /// Every optional feature has a term. It did not always: until 2026-11-28
    /// this ignored the stacking lip, the scoop and the label shelf, so the
    /// volume the entry replied with was the lipless one — 26032.37 against a
    /// measured 27502.46 on the default settings, which are lipped. The test
    /// cases missed it because they compared the measured volume against a
    /// constant rather than against this.
    pub fn volume(&self) -> f64 {
        let (bx, by, bh) = self.size();
        let cells = (self.grid_x * self.grid_y) as f64;
        let compartments = (self.div_x * self.div_y) as f64;
        let (comp_w, comp_d) = self.compartment();
        let inside_r = spec::default::INSIDE_R;
        let void = volume::comp_void(comp_w, comp_d, inside_r);

        let mut v = cells * volume::one_foot() + volume::body_prism(bx, by, bh - spec::foot_h())
            - compartments * void * (bh - spec::UNIT_H);

        if self.scoop {
            v += compartments * volume::scoop(comp_w, self.scoop_eff(), inside_r);
        }
        if self.label_shelf {
            v += compartments
                * volume::shelf(comp_w, self.shelf_eff(), spec::default::SHELF_T, inside_r);
        }
        if self.stacking_lip == 1 {
            v += volume::lip(bx, by, compartments, void, self.wall, self.lip_region());
        }
        if self.stacking_lip == 2 {
            v += volume::thin_lip(bx, by, compartments, void, self.wall, self.thin_region());
        }

        let holes = 4.0 * cells;
        if self.base_holes >= 1 {
            v -= holes * volume::cylinder(self.magnet_d, self.magnet_depth);
        }
        if self.base_holes >= 2 {
            v -= holes
                * volume::cylinder(
                    spec::default::SCREW_D,
                    spec::default::SCREW_DEPTH - self.magnet_depth,
                );
        }
        if self.base_holes >= 3 {
            v -= holes
                * volume::slit(
                    self.magnet_d,
                    spec::default::SCREW_D,
                    spec::default::SLIT,
                    spec::default::SLIT_GAP,
                );
        }
        v
    }

    pub fn validate(&self) -> Result<(), Invalid> {
        for (field, n) in [("grid_x", self.grid_x), ("grid_y", self.grid_y)] {
            if n < 1 {
                return Err(bad(field, "at least 1 grid unit"));
            }
        }
        if self.grid_z < 2 {
            return Err(bad(
                "grid_z",
                "at least 2 height units; a 1-unit bin has no room inside",
            ));
        }
        if !(0.4..=4.0).contains(&self.wall) {
            return Err(bad("wall", "0.4 to 4 mm"));
        }
        // Phrased with the names first, because that is what the dialog shows
        // and what an unrecognised string lands here as.
        if self.base_holes as usize >= BASE_HOLES.len() {
            return Err(bad(
                "base_holes",
                format!(
                    "one of {} — or 0 to {} as a number",
                    BASE_HOLES.join(", "),
                    BASE_HOLES.len() - 1
                ),
            ));
        }
        if self.stacking_lip as usize >= STACKING_LIP.len() {
            return Err(bad(
                "stacking_lip",
                format!(
                    "one of {} — or 0 to {} as a number",
                    STACKING_LIP.join(", "),
                    STACKING_LIP.len() - 1
                ),
            ));
        }
        // The thin lip's chamfer is its inset less the wall, so a wall as thick
        // as the inset leaves no chamfer at all, and a thicker one would invert
        // it. The default lip reaches in 2.95 and never hits this.
        if self.stacking_lip == 2 && self.wall >= spec::THIN_INSET {
            return Err(bad(
                "wall",
                format!(
                    "too thick for the thin lip, which only reaches in {} mm; use the \
                     stacking lip or a thinner wall",
                    spec::THIN_INSET
                ),
            ));
        }

        // Checks the schema cannot make, because they need more than one field.
        let (bx, by, _) = self.size();
        for (field, count, span) in [("div_x", self.div_x, bx), ("div_y", self.div_y, by)] {
            if count < 1 {
                return Err(bad(field, "at least 1 compartment"));
            }
            let inner = span - 2.0 * self.wall;
            let each = (inner - (count - 1) as f64 * spec::default::DIVIDER) / count as f64;
            if each < 5.0 {
                return Err(bad(
                    field,
                    format!("each compartment would be {each:.1} mm across; use fewer"),
                ));
            }
        }
        // The scoop and the label shelf are extruded across the compartment from
        // opposite walls. If they met, the model would be a shape nobody asked
        // for and `volume()` would double-count the overlap, so refuse rather
        // than build something whose own arithmetic cannot describe it.
        // `scripts/sweep.py` refuses the same case for the same reason.
        if self.scoop && self.label_shelf {
            let (_, comp_d) = self.compartment();
            let reach = self.scoop_eff() + self.shelf_eff();
            if reach > comp_d {
                return Err(bad(
                    "div_y",
                    format!(
                        "the scoop and the label shelf would meet: together they reach \
                         {reach:.1} mm into a {comp_d:.1} mm compartment. Use fewer \
                         compartments across the depth, a taller bin, or turn one of them off"
                    ),
                ));
            }
        }

        if self.base_holes >= 1 {
            // The pocket has to leave some foot around it: its edge sits at
            // 13 + d/2 from the cell centre, and the foot's at 17.8. The
            // schema's own bounds are tighter than this, so it only bites a
            // caller that bypasses the dialog.
            if self.magnet_d / 2.0 + 13.0 > 17.8 {
                return Err(bad(
                    "magnet_d",
                    "too wide: the pocket would break out of the foot",
                ));
            }
            if self.magnet_depth >= spec::foot_h() {
                return Err(bad("magnet_depth", "deeper than the 4.75 mm foot"));
            }
        }
        if self.base_holes >= 3 {
            // The slot's ends are arcs of the pocket wall, so a pocket no wider
            // than the slit has no arc to follow and the profile degenerates.
            let slit_w = spec::default::SCREW_D + spec::default::SLIT_GAP;
            if self.magnet_d <= slit_w {
                return Err(bad(
                    "magnet_d",
                    format!(
                        "too narrow for the printable slit, which is {slit_w} mm across; \
                         widen the pocket or use base_holes 2"
                    ),
                ));
            }
            // No check that the two bridging layers fit between the pocket's
            // floor and the end of the screw hole: they always do, and a guard
            // that cannot fire is worse than none because it reads as though
            // the case were possible. The pocket is already refused at the
            // 4.75 mm foot, and 4.75 + 2 x 0.2 is still inside the 6 mm screw
            // hole. `the_slit_always_fits_under_the_screw_hole` holds the
            // arithmetic to that, so changing a constant fails there instead of
            // shipping a bin with a slit hanging in open air.
        }
        Ok(())
    }
}

/// The names the dialog offers for a lid's style, each at the number the model
/// uses. See [`BASE_HOLES`] for why a dropdown works this way.
///
/// Only the **top** is optional. A flat lid's twelve distinct Z levels are
/// exactly a stackable one's lowest twelve (`spec/DIMENSIONS.md` §8), so unlike
/// the bin's two lip styles these share a base and one set of suppressible
/// geometry covers the difference.
pub const LID_STYLE: &[&str] = &["flat", "stacking"];

/// A lid for a bin: a plate on a perimeter plug, optionally with a socket on
/// top so another bin stacks on the closed one.
///
/// Every dimension traces to a profile this project had already measured. The
/// plug is the **foot** (§2) with its flare shortened by `fit`; the socket is
/// the **baseplate pocket** (§5), so a bin seats on a lid exactly as it seats
/// on a baseplate. Nothing here is a new specification value.
#[derive(Clone, Debug, PartialEq)]
pub struct Lid {
    pub grid_x: u32,
    pub grid_y: u32,
    /// Indexes [`LID_STYLE`]: 0 flat, 1 with a stacking socket.
    pub style: u32,
    pub plate: f64,
    pub rim: f64,
    pub fit: f64,
}

impl Default for Lid {
    fn default() -> Self {
        Lid {
            grid_x: 2,
            grid_y: 1,
            style: 1,
            plate: spec::default::LID_PLATE,
            rim: spec::default::LID_RIM,
            fit: spec::default::LID_FIT,
        }
    }
}

impl Lid {
    pub fn from_json(v: &Value) -> Self {
        let d = Lid::default();
        let int = |k: &str, fallback: u32| {
            v.get(k)
                .and_then(Value::as_f64)
                .map_or(fallback, |n| n.round().max(0.0) as u32)
        };
        let num = |k: &str, fallback: f64| v.get(k).and_then(Value::as_f64).unwrap_or(fallback);
        // Same two-form reading as a bin's dropdowns, and the same reason.
        let choice = |k: &str, names: &[&str], fallback: u32| match v.get(k) {
            Some(Value::String(s)) => names
                .iter()
                .position(|n| n.eq_ignore_ascii_case(s.trim()))
                .map_or(u32::MAX, |i| i as u32),
            other => other
                .and_then(Value::as_f64)
                .map_or(fallback, |n| n.round().max(0.0) as u32),
        };
        Lid {
            grid_x: int("grid_x", d.grid_x),
            grid_y: int("grid_y", d.grid_y),
            style: choice("style", LID_STYLE, d.style),
            plate: num("plate", d.plate),
            rim: num("rim", d.rim),
            fit: num("fit", d.fit),
        }
    }

    /// Outer size and total external height.
    ///
    /// The outer size is the bin's rule — `42n` less the clearance **once per
    /// lid, not per cell** — measured on the reference meshes at 41.500 and
    /// 83.500 (`spec/DIMENSIONS.md` §8).
    pub fn size(&self) -> (f64, f64, f64) {
        (
            self.grid_x as f64 * spec::PITCH - spec::CLEARANCE,
            self.grid_y as f64 * spec::PITCH - spec::CLEARANCE,
            self.height(),
        )
    }

    /// How far the plug reaches below the plate.
    pub fn plug_h(&self) -> f64 {
        spec::lid_plug_h(self.fit)
    }

    pub fn height(&self) -> f64 {
        self.plug_h()
            + self.plate
            + if self.style == 1 {
                spec::lid_socket_h()
            } else {
                0.0
            }
    }

    pub fn volume(&self) -> f64 {
        let (bx, by, _) = self.size();
        let mut v = volume::lid_plug(bx, by, self.fit) + volume::lid_plate(bx, by, self.plate)
            - volume::lid_hollow(bx, by, self.fit, self.rim);
        if self.style == 1 {
            v += volume::lid_socket(bx, by);
        }
        v
    }

    pub fn validate(&self) -> Result<(), Invalid> {
        for (field, n) in [("grid_x", self.grid_x), ("grid_y", self.grid_y)] {
            if n < 1 {
                return Err(bad(field, "at least 1 grid unit"));
            }
        }
        if self.style as usize >= LID_STYLE.len() {
            return Err(bad(
                "style",
                format!(
                    "one of {} — or 0 to {} as a number",
                    LID_STYLE.join(", "),
                    LID_STYLE.len() - 1
                ),
            ));
        }
        if !(0.4..=5.0).contains(&self.plate) {
            return Err(bad("plate", "0.4 to 5 mm"));
        }
        if !(0.4..=5.0).contains(&self.rim) {
            return Err(bad("rim", "0.4 to 5 mm"));
        }
        // The plug's flare is the foot's less the fit, so a fit as large as the
        // flare leaves no flare at all and a larger one would invert it. At the
        // other end a negative fit would make the plug wider than the socket.
        if !(0.0..spec::FOOT_C2).contains(&self.fit) {
            return Err(bad(
                "fit",
                format!(
                    "0 to {} mm: the plug's flare is the foot's {} less this, so it cannot \
                     take the whole flare",
                    spec::FOOT_C2,
                    spec::FOOT_C2
                ),
            ));
        }
        // The rim is cut inside the plug's narrowest section, so two rims plus
        // the hollow have to fit across the lid.
        let (bx, by, _) = self.size();
        let i = spec::FOOT_C2 - self.fit + spec::FOOT_C1 + self.rim;
        if bx - 2.0 * i <= 0.0 || by - 2.0 * i <= 0.0 {
            return Err(bad("rim", "too thick: nothing would be left to hollow out"));
        }
        Ok(())
    }
}

/// A baseplate. Far fewer knobs than a bin, because almost every dimension is
/// spec rather than taste: the whole plate is `42n` by `42m` by 4.65, and the
/// pocket profile is fixed.
#[derive(Clone, Debug, PartialEq)]
pub struct Baseplate {
    pub grid_x: u32,
    pub grid_y: u32,
    /// The drawer to fill, in mm, or **0 to size by cell count instead**.
    ///
    /// Drawer-fit is a *dialog* convenience, not a design parameter: it picks
    /// the largest whole number of cells that fits and seeds `grid_x` with it.
    /// Nothing in the model reads it afterwards, which is deliberate — the grid
    /// is what the parameters table should edit, and a `fit_x` left behind in
    /// the design would be a number that silently stopped meaning anything.
    pub fit_x: f64,
    pub fit_y: f64,
}

impl Default for Baseplate {
    fn default() -> Self {
        Baseplate {
            grid_x: 3,
            grid_y: 2,
            fit_x: 0.0,
            fit_y: 0.0,
        }
    }
}

impl Baseplate {
    pub fn from_json(v: &Value) -> Self {
        let d = Baseplate::default();
        let int = |k: &str, fallback: u32| {
            v.get(k)
                .and_then(Value::as_f64)
                .map_or(fallback, |n| n.round().max(0.0) as u32)
        };
        let num = |k: &str, fallback: f64| v.get(k).and_then(Value::as_f64).unwrap_or(fallback);
        let (fit_x, fit_y) = (num("fit_x", d.fit_x), num("fit_y", d.fit_y));
        // A drawer measurement wins over a cell count, because someone who
        // gave one has said what they actually care about. Whole cells only:
        // a baseplate is 42n exactly and there is no part cell.
        let cells = |fit: f64, given: u32| {
            if fit > 0.0 {
                (fit / spec::PITCH).floor().max(0.0) as u32
            } else {
                given
            }
        };
        Baseplate {
            grid_x: cells(fit_x, int("grid_x", d.grid_x)),
            grid_y: cells(fit_y, int("grid_y", d.grid_y)),
            fit_x,
            fit_y,
        }
    }

    /// How much of the drawer is left over once whole cells are taken, in mm.
    /// Zero when sizing by cell count, since then there is no drawer.
    pub fn margin(&self) -> (f64, f64) {
        let (sx, sy, _) = self.size();
        let left = |fit: f64, span: f64| if fit > 0.0 { fit - span } else { 0.0 };
        (left(self.fit_x, sx), left(self.fit_y, sy))
    }

    /// Outer size and height. **No clearance**: a baseplate is `42n` exactly,
    /// measured. The clearance lives entirely in the bin.
    pub fn size(&self) -> (f64, f64, f64) {
        (
            self.grid_x as f64 * spec::PITCH,
            self.grid_y as f64 * spec::PITCH,
            spec::plate_h(),
        )
    }

    pub fn volume(&self) -> f64 {
        let (px, py, _) = self.size();
        volume::plate_slab(px, py) - (self.grid_x * self.grid_y) as f64 * volume::pocket()
    }

    pub fn validate(&self) -> Result<(), Invalid> {
        // Checked before the grid, so a drawer too small to hold one cell is
        // refused by naming the drawer rather than the cell count it produced.
        for (field, fit) in [("fit_x", self.fit_x), ("fit_y", self.fit_y)] {
            if fit < 0.0 {
                return Err(bad(field, "0 to size by cell count, or the drawer in mm"));
            }
            if fit > 0.0 && fit < spec::PITCH {
                return Err(bad(
                    field,
                    format!(
                        "a drawer {fit} mm across does not hold one {} mm cell",
                        spec::PITCH
                    ),
                ));
            }
        }
        for (field, n) in [("grid_x", self.grid_x), ("grid_y", self.grid_y)] {
            if n < 1 {
                return Err(bad(field, "at least 1 grid unit"));
            }
        }
        Ok(())
    }
}

/// A wall shelf: a Gridfinity deck on a back plate, with an optional brace.
///
/// Three pieces, and only one of them is new. The **deck** is the baseplate —
/// the same 4.65 slab at `42n` with the same pocket — so a bin seats on a shelf
/// exactly as it seats on a plate, and no dimension here is a new
/// specification value. The **back plate** is a plain slab, defaulting to the
/// measured depth of a Skådis clip seat (`spec/MOUNTS.md`) so that a shelf
/// printed now can still take a seat when the mount phase arrives. The
/// **brace** is a row of 45° ribs, suppressible as a unit.
///
/// **No mount.** Where the seats go is set by the board's hole pitch, and
/// nobody here has measured one.
#[derive(Clone, Debug, PartialEq)]
pub struct Shelf {
    pub grid_x: u32,
    pub grid_y: u32,
    /// Back plate thickness.
    pub back: f64,
    /// How far the back plate reaches below the deck's underside — what the
    /// brace ribs land on.
    pub back_below: f64,
    /// How far it reaches above the deck.
    pub back_above: f64,
    pub gusset: bool,
    /// One rib's reach, out along the deck and down the plate. Equal, because
    /// the rib is a 45° triangle.
    ///
    /// **0 means auto**: reach the middle of the last row, which is where a
    /// brace earns its keep — a 1-deep shelf gets a short rib and a 4-deep one
    /// a long rib. 0 was never a legal reach, so it is free as a sentinel, the
    /// way the baseplate's `fit_x` uses it.
    pub gusset_leg: f64,
    pub gusset_t: f64,
    /// Cut Skådis T-clip seats into the back plate.
    pub mount: bool,
}

impl Default for Shelf {
    fn default() -> Self {
        Shelf {
            grid_x: 3,
            grid_y: 1,
            back: spec::default::SHELF_BACK,
            back_below: spec::default::SHELF_BACK_BELOW,
            back_above: spec::default::SHELF_BACK_ABOVE,
            // Off. A shallow shelf does not need it, and how deep a shelf has
            // to be before it does is a question for whoever hangs things on
            // one — see HANDOFF.md.
            gusset: false,
            gusset_leg: spec::default::SHELF_GUSSET_LEG,
            gusset_t: spec::default::SHELF_GUSSET_T,
            // On. A shelf is for hanging on something, and the plate already
            // defaults to the thickness a seat needs.
            mount: true,
        }
    }
}

impl Shelf {
    pub fn from_json(v: &Value) -> Self {
        let d = Shelf::default();
        let int = |k: &str, fallback: u32| {
            v.get(k)
                .and_then(Value::as_f64)
                .map_or(fallback, |n| n.round().max(0.0) as u32)
        };
        let num = |k: &str, fallback: f64| v.get(k).and_then(Value::as_f64).unwrap_or(fallback);
        let flag = |k: &str, fallback: bool| v.get(k).and_then(Value::as_bool).unwrap_or(fallback);
        Shelf {
            grid_x: int("grid_x", d.grid_x),
            grid_y: int("grid_y", d.grid_y),
            back: num("back", d.back),
            back_below: num("back_below", d.back_below),
            back_above: num("back_above", d.back_above),
            gusset: flag("gusset", d.gusset),
            gusset_leg: num("gusset_leg", d.gusset_leg),
            gusset_t: num("gusset_t", d.gusset_t),
            mount: flag("mount", d.mount),
        }
    }

    /// How far apart a pair of clip seats sit, and how many there are.
    ///
    /// **A whole multiple of the board's hole pitch, or the clips will not
    /// both reach a hole.** That is the registration problem `spec/MOUNTS.md`
    /// predicted, and this is the whole of the answer: put one seat near each
    /// end, as far apart as a multiple of 40 allows, and centre the pair on
    /// the plate. A shelf too narrow for two gets one in the middle.
    ///
    /// The model computes the same two numbers as expressions over `span_x`,
    /// so widening the shelf in the parameters table moves the seats with it.
    pub fn mount_pitch(&self) -> f64 {
        let hole = spec::mount::HOLE;
        let steps = ((self.size().0 - spec::mount::diameter()) / hole).floor();
        (steps * hole).max(hole)
    }

    /// How many clip seats: two whenever one whole hole pitch fits between
    /// them, otherwise one.
    pub fn seats(&self) -> u32 {
        let steps = ((self.size().0 - spec::mount::diameter()) / spec::mount::HOLE).floor();
        if steps >= 1.0 {
            2
        } else {
            1
        }
    }

    /// Where the brace wants to reach: **the middle of the last row**.
    ///
    /// Stuart's rule, 2026-12-01. A rib that stops short of the last row
    /// leaves the part of the deck that bends most unsupported, and a rib that
    /// runs the full depth is holding up the far edge where there is least
    /// load. The middle of the last row is the honest compromise, and it makes
    /// the brace follow the grid: 25.25 one row deep, 151.25 four rows deep.
    pub fn gusset_reach(&self) -> f64 {
        self.deck_set() + (self.grid_y as f64 - 0.5) * spec::PITCH
    }

    /// Whether the rib's reach is being worked out rather than dictated.
    fn gusset_auto(&self) -> bool {
        self.gusset_leg == 0.0
    }

    /// How far the plate reaches below the deck. Exactly what was asked for.
    ///
    /// It used to grow to carry the brace, because a right-triangular rib
    /// reaches out only as far as it reaches down. A trapezoidal rib does not
    /// have that problem, so the plate is left alone.
    pub fn back_below_at(&self) -> f64 {
        self.back_below
    }

    /// The rib's **45° ramp leg** — how far down the plate it drops, which is
    /// also how long the ramp is along the deck, the two being equal at 45°.
    ///
    /// Auto takes the whole plate below the deck, so the rib's flat bottom
    /// sits on the plate's bottom edge. Clamped to the reach, since the ramp
    /// cannot be longer than the rib.
    pub fn gusset_leg_at(&self) -> f64 {
        if self.gusset_auto() {
            self.back_below.min(self.gusset_reach())
        } else {
            self.gusset_leg
        }
    }

    /// Outer size: the footprint across, the footprint out from the wall, and
    /// the total height.
    ///
    /// The deck is `42n` exactly with **no clearance**, the baseplate's rule
    /// rather than the bin's: the clearance lives in the bin. The footprint out
    /// from the wall is the plate's thickness plus the deck's depth, because
    /// the two sit behind one another rather than overlapping.
    pub fn size(&self) -> (f64, f64, f64) {
        (
            self.grid_x as f64 * spec::PITCH,
            self.back + self.deck_set() + self.deck_y(),
            self.back_below_at() + spec::plate_h() + self.back_above,
        )
    }

    /// How deep the deck's **cells** reach. `42n` exactly.
    pub fn deck_y(&self) -> f64 {
        self.grid_y as f64 * spec::PITCH
    }

    /// The flat ledge between the back plate and the first cell, which is
    /// what keeps a bin clear of a seated clip.
    ///
    /// Found by printing one: at the 5.4 plate the clip stands 3.75 proud and
    /// the bin cannot go back. See [`spec::mount::deck_set`].
    ///
    /// **It is applied whether or not the mount is on.** A dimension may not
    /// follow a toggle here — `drive_parameter` does not fire on
    /// `parameters.change`, so only whole features can be suppressed — and a
    /// deck whose cells moved when `mount` was unticked would be exactly that.
    /// A shelf that is not going on a pegboard sets this to 0 by hand.
    pub fn deck_set(&self) -> f64 {
        spec::mount::deck_set(self.back)
    }

    /// How many brace ribs: one per cell boundary, counting both ends.
    pub fn ribs(&self) -> u32 {
        self.grid_x + 1
    }

    pub fn volume(&self) -> f64 {
        let (span_x, _, height) = self.size();
        let mut v = volume::plate_slab(span_x, self.deck_y())
            + volume::shelf_ledge(span_x, self.deck_set())
            - (self.grid_x * self.grid_y) as f64 * volume::pocket()
            + volume::shelf_back(span_x, self.back, height);
        if self.gusset {
            v += volume::shelf_gusset(
                self.ribs() as f64,
                self.gusset_reach(),
                self.gusset_leg_at(),
                self.gusset_t,
            );
        }
        if self.mount {
            v -= self.seats() as f64 * volume::shelf_seat(self.back);
        }
        v
    }

    pub fn validate(&self) -> Result<(), Invalid> {
        for (field, n) in [("grid_x", self.grid_x), ("grid_y", self.grid_y)] {
            if n < 1 {
                return Err(bad(field, "at least 1 grid unit"));
            }
        }
        if !(0.8..=20.0).contains(&self.back) {
            return Err(bad("back", "0.8 to 20 mm"));
        }
        if !(0.0..=300.0).contains(&self.back_below) {
            return Err(bad("back_below", "0 to 300 mm"));
        }
        if !(0.0..=300.0).contains(&self.back_above) {
            return Err(bad("back_above", "0 to 300 mm"));
        }
        if !(0.4..=20.0).contains(&self.gusset_t) {
            return Err(bad("gusset_t", "0.4 to 20 mm"));
        }
        if self.gusset_leg < 0.0 {
            return Err(bad(
                "gusset_leg",
                "0 to reach the middle of the last row, or a length",
            ));
        }
        // The ribs are spaced so the outer two are flush with the ends of the
        // deck, which leaves `(span_x - gusset_t)/grid_x` between them. Ribs
        // thicker than that would run into one another.
        let (span_x, _, _) = self.size();
        if self.gusset_t * self.ribs() as f64 >= span_x {
            return Err(bad(
                "gusset_t",
                format!(
                    "too thick: {} ribs this thick would meet across a {span_x} mm deck",
                    self.ribs()
                ),
            ));
        }
        if self.mount {
            // The seat is a recess with a ledge behind it: too thin a plate
            // and there is no recess at all, and the clip has nothing to
            // clamp.
            if self.back <= spec::mount::LEDGE {
                return Err(bad(
                    "back",
                    format!(
                        "too thin for a clip seat: {} mm of it is the ledge the clip clamps \
                         against, and the measured plate is {} mm. Thicken it, or turn the \
                         mount off",
                        spec::mount::LEDGE,
                        spec::mount::BACK_REF
                    ),
                ));
            }
            // The seat is a circle the clip's head sweeps. It has to fit in
            // the plate above the deck, which is what back_above sets.
            let d = spec::mount::diameter();
            if self.back_above < d {
                return Err(bad(
                    "back_above",
                    format!(
                        "a clip seat is {d:.3} mm across and the plate only reaches {} mm \
                         above the deck",
                        self.back_above
                    ),
                ));
            }
            // And across the plate, for the one seat a narrow shelf gets.
            if self.size().0 < d {
                return Err(bad(
                    "grid_x",
                    format!("a clip seat is {d:.3} mm across and the shelf is not that wide"),
                ));
            }
            // `volume::shelf_seat` adds the frustum and the slot with no
            // overlap term, which is only right while the slot stays inside
            // the recess's smallest circle. It does, by 0.1 mm, and nothing
            // in the dialog can change it — but the parameters table can.
            if spec::mount::SLOT_L / 2.0 > spec::mount::R_IN {
                return Err(bad(
                    "mount",
                    "the clip slot reaches outside the recess, which this plugin's \
                     arithmetic does not describe",
                ));
            }
        }

        // Checks that need more than one field, so the schema cannot make them.
        // Both only bite when the brace is on: with it off the ribs are built
        // and immediately suppressed, and their size means nothing.
        if self.gusset {
            // The rib's flat bottom sits on the plate, so it may not be
            // deeper than the plate reaches.
            if self.gusset_leg_at() > self.back_below_at() {
                return Err(bad(
                    "gusset_leg",
                    format!(
                        "a {} mm deep rib has nothing to land on: the back plate only reaches \
                         {} mm below the deck. Raise back_below, make the rib shallower, or \
                         leave it at 0 and it will take the whole plate",
                        self.gusset_leg_at(),
                        self.back_below_at()
                    ),
                ));
            }
            // And its 45° ramp has to fit within its reach, or the ramp turns
            // back on itself and the profile crosses.
            if self.gusset_leg_at() > self.gusset_reach() {
                return Err(bad(
                    "gusset_leg",
                    format!(
                        "a {} mm deep rib cannot ramp up inside a {} mm reach: at 45 degrees \
                         the ramp is as long as the rib is deep",
                        self.gusset_leg_at(),
                        self.gusset_reach()
                    ),
                ));
            }
            // Against the whole slab, ledge included: the rib starts at the
            // plate's front face, which is where the ledge starts too.
            let deck = self.deck_set() + self.deck_y();
            if self.gusset_reach() > deck {
                return Err(bad(
                    "gusset_leg",
                    format!(
                        "a {} mm rib reaches past the front of a {deck} mm deck",
                        self.gusset_reach()
                    ),
                ));
            }
        }
        Ok(())
    }
}
