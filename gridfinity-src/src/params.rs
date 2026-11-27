//! What the dialog sends, and what we refuse.
//!
//! The host draws the dialog from `plugin.json`'s input schema and checks types
//! and ranges before we see anything, so this layer exists for the checks the
//! schema cannot express — ones that depend on more than one field.

use serde_json::Value;

use crate::spec;

/// A field the user got wrong, named so the host can point at it.
pub type Invalid = (String, String);

fn bad(field: &str, why: impl Into<String>) -> Invalid {
    (field.to_owned(), why.into())
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bin {
    pub grid_x: u32,
    pub grid_y: u32,
    pub grid_z: u32,
    pub wall: f64,
    pub div_x: u32,
    pub div_y: u32,
    /// 0 none, 1 magnet, 2 magnet and screw.
    pub base_holes: u32,
    pub magnet_d: f64,
    pub magnet_depth: f64,
    /// 0 none, 1 the stacking profile.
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
        Bin {
            grid_x: int("grid_x", d.grid_x),
            grid_y: int("grid_y", d.grid_y),
            grid_z: int("grid_z", d.grid_z),
            wall: num("wall", d.wall),
            div_x: int("div_x", d.div_x),
            div_y: int("div_y", d.div_y),
            base_holes: int("base_holes", d.base_holes),
            magnet_d: num("magnet_d", d.magnet_d),
            magnet_depth: num("magnet_depth", d.magnet_depth),
            stacking_lip: int("stacking_lip", d.stacking_lip),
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

    /// What the bin should measure, computed from the spec.
    ///
    /// Not a convenience: it is the only thing that can tell a cut that missed
    /// from one that worked, because a feature that quietly does nothing still
    /// reports success. The plugin's own test cases assert against this, so a
    /// wrong model and a wrong expectation cannot agree by accident.
    pub fn volume(&self) -> f64 {
        use std::f64::consts::PI;
        // A rounded rectangle W x H with radius r has area W*H - K*r^2.
        const K: f64 = 4.0 - PI;
        let (bx, by, bh) = self.size();
        let foot_h = spec::foot_h();

        let taper = |side: f64, radius: f64, h: f64| {
            ((side + 2.0 * h).powi(3) - side.powi(3)) / 6.0
                - K * ((radius + h).powi(3) - radius.powi(3)) / 3.0
        };
        let top = spec::PITCH - spec::CLEARANCE;
        let (r_mid, mid) = (spec::CORNER_R - spec::FOOT_C2, top - 2.0 * spec::FOOT_C2);
        let (r_bot, bot) = (r_mid - spec::FOOT_C1, mid - 2.0 * spec::FOOT_C1);
        let one_foot = taper(bot, r_bot, spec::FOOT_C1)
            + (mid * mid - K * r_mid * r_mid) * spec::FOOT_WALL
            + taper(mid, r_mid, spec::FOOT_C2);

        let cells = (self.grid_x * self.grid_y) as f64;
        let mut v = cells * one_foot + (bx * by - K * spec::CORNER_R.powi(2)) * (bh - foot_h);

        let inner_x = bx - 2.0 * self.wall;
        let inner_y = by - 2.0 * self.wall;
        let (dx, dy) = (self.div_x as f64, self.div_y as f64);
        let comp_w = (inner_x - (dx - 1.0) * spec::default::DIVIDER) / dx;
        let comp_d = (inner_y - (dy - 1.0) * spec::default::DIVIDER) / dy;
        let floor_h = spec::UNIT_H;
        v -= dx * dy * (comp_w * comp_d - K * spec::default::INSIDE_R.powi(2)) * (bh - floor_h);

        let holes = 4.0 * cells;
        if self.base_holes >= 1 {
            v -= holes * PI * (self.magnet_d / 2.0).powi(2) * self.magnet_depth;
        }
        if self.base_holes >= 2 {
            let below = spec::default::SCREW_DEPTH - self.magnet_depth;
            v -= holes * PI * (spec::default::SCREW_D / 2.0).powi(2) * below;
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
        if self.base_holes > 2 {
            return Err(bad("base_holes", "0 none, 1 magnet, or 2 magnet and screw"));
        }
        if self.stacking_lip > 1 {
            return Err(bad(
                "stacking_lip",
                "0 none or 1 stacking; the thin style is not built yet",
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
}

impl Default for Baseplate {
    fn default() -> Self {
        Baseplate {
            grid_x: 3,
            grid_y: 2,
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
        Baseplate {
            grid_x: int("grid_x", d.grid_x),
            grid_y: int("grid_y", d.grid_y),
        }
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
        use std::f64::consts::PI;
        const K: f64 = 4.0 - PI;
        let (px, py, ph) = self.size();

        // A pocket cross-section, inset `i` from the cell's 42 mm square.
        let area = |i: f64| (spec::PITCH - 2.0 * i).powi(2) - K * (spec::PLATE_R - i).powi(2);
        // Simpson is exact here: the area is quadratic in the inset.
        let seg = |i0: f64, i1: f64, h: f64| {
            h * (area(i0) + 4.0 * area((i0 + i1) / 2.0) + area(i1)) / 6.0
        };
        let i_mid = spec::PLATE_C2;
        let i_bot = spec::PLATE_C2 + spec::PLATE_C1;
        let pocket = seg(i_bot, i_mid, spec::PLATE_C1)
            + seg(i_mid, i_mid, spec::PLATE_WALL)
            + seg(i_mid, 0.0, spec::PLATE_C2);

        (px * py - K * spec::PLATE_R.powi(2)) * ph - (self.grid_x * self.grid_y) as f64 * pocket
    }

    pub fn validate(&self) -> Result<(), Invalid> {
        for (field, n) in [("grid_x", self.grid_x), ("grid_y", self.grid_y)] {
            if n < 1 {
                return Err(bad(field, "at least 1 grid unit"));
            }
        }
        Ok(())
    }
}
