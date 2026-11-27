//! The seam between the builders and the host.
//!
//! Everything the plugin does is a SolidCraft command with JSON arguments, so
//! the builders talk to this trait and nothing else. The Wasm guest supplies
//! the real implementation; `Recorder` supplies a fake, which is what lets the
//! builders be tested natively with no CAD kernel and no Wasm toolchain.

use serde_json::{json, Value};

/// Runs one SolidCraft command and returns its reply.
pub trait Runner {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, String>;
}

/// A design parameter.
///
/// `comment` is not decoration: the parameters table is the only documentation
/// the generated model carries, and this project's whole premise is that the
/// table is where the model gets edited. A parameter with no comment is a
/// number the user cannot safely touch.
pub struct Param {
    pub name: &'static str,
    pub expr: String,
    pub unit: &'static str,
    pub comment: &'static str,
}

/// Shorthand for one parameter. Every name and comment is a literal; only the
/// expression is built at run time.
pub fn p(
    name: &'static str,
    expr: impl Into<String>,
    unit: &'static str,
    comment: &'static str,
) -> Param {
    Param {
        name,
        expr: expr.into(),
        unit,
        comment,
    }
}

pub const UNITLESS: &str = "";
pub const MM: &str = "mm";

pub struct Design<'r, R: Runner> {
    runner: &'r mut R,
    calls: usize,
}

impl<'r, R: Runner> Design<'r, R> {
    pub fn new(runner: &'r mut R) -> Self {
        Design { runner, calls: 0 }
    }

    /// How many host calls have been made. The host allows 256 per run and will
    /// not raise it without the user changing a preference, so a builder that
    /// grows past that is a defect, not a configuration problem.
    pub fn calls(&self) -> usize {
        self.calls
    }

    pub fn cmd(&mut self, command: &str, args: Value) -> Result<Value, String> {
        self.calls += 1;
        self.runner.run(command, args)
    }

    /// The user parameters the design already has.
    ///
    /// Parameters are design-wide, not per body, so a second Gridfinity object
    /// in the same design would collide with the first on `pitch`, `grid_x` and
    /// the rest. Checked up front so the run refuses cleanly instead of failing
    /// part-built.
    pub fn existing_parameters(&mut self) -> Result<Vec<String>, String> {
        let reply = self.cmd("parameters.list", json!({"filter": "user"}))?;
        Ok(reply["parameters"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|p| p["name"].as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default())
    }

    pub fn params(&mut self, params: &[Param]) -> Result<(), String> {
        for p in params {
            self.cmd(
                "parameters.add",
                json!({"name": p.name, "expression": &p.expr,
                       "unit": p.unit, "comment": p.comment}),
            )?;
        }
        Ok(())
    }

    /// A rounded rectangle on XY at `offset`, given by opposite corners and a
    /// radius — all expressions, so the sketch follows the parameters. This one
    /// shape builds the whole of Gridfinity: every foot, pocket, lip and
    /// compartment is a rounded rectangle, tapered or not.
    pub fn rrect(
        &mut self,
        name: &str,
        offset: &str,
        p0: (&str, &str),
        p1: (&str, &str),
        radius: &str,
    ) -> Result<(), String> {
        self.cmd(
            "sketch.create",
            json!({"plane": "XY", "offset": offset, "name": name}),
        )?;
        self.cmd(
            "sketch.rectangle.rounded",
            json!({"p0": [p0.0, p0.1], "p1": [p1.0, p1.1], "radius": radius}),
        )?;
        self.cmd("sketch.finish", json!({}))?;
        Ok(())
    }

    /// Extrude a sketch. `taper` is a 45 degree draft either way, which is how
    /// every chamfer in Gridfinity is made: with `corner: round` the taper grows
    /// the corner radius by exactly the offset, so the radii come out right with
    /// no fillet feature and therefore **no edge picks**.
    pub fn extrude(
        &mut self,
        name: &str,
        sketch: &str,
        distance: &str,
        taper: Taper,
        op: Op,
        body: Body,
    ) -> Result<u64, String> {
        self.extrude_dir(name, sketch, distance, Dir::Up, taper, op, body)
    }

    /// As `extrude`, choosing which way the sketch plane is left.
    #[allow(clippy::too_many_arguments)]
    pub fn extrude_dir(
        &mut self,
        name: &str,
        sketch: &str,
        distance: &str,
        dir: Dir,
        taper: Taper,
        op: Op,
        body: Body,
    ) -> Result<u64, String> {
        let mut args = json!({
            "name": name, "sketch": sketch, "distance": distance,
            "operation": op.as_str(),
        });
        let map = args.as_object_mut().expect("object");
        if let Dir::Down = dir {
            map.insert("direction".into(), json!("negative"));
        }
        match taper {
            Taper::None => {}
            Taper::Out => {
                map.insert("taper".into(), json!("45 deg"));
                map.insert("corner".into(), json!("round"));
            }
            // `0 deg - 45 deg`, not `-45 deg`: SOLIDCRAFT.md section 3 notes the
            // `0 - x` form parses reliably where a leading minus may not.
            Taper::In => {
                map.insert("taper".into(), json!("0 deg - 45 deg"));
                map.insert("corner".into(), json!("round"));
            }
        }
        match body {
            Body::New(n) => map.insert("body_name".into(), json!(n)),
            Body::Into(n) => map.insert("targets".into(), json!([n])),
        };
        let reply = self.cmd("solid.extrude", args)?;
        Ok(reply["feature"].as_u64().unwrap_or(0))
    }

    /// Copy features across the grid. `count` is an **expression**, which is the
    /// single fact the whole design rests on: the pattern then follows its
    /// parameter, so the feature count never grows with the grid.
    pub fn grid(
        &mut self,
        name: &str,
        features: &[&str],
        count_x: &str,
        spacing_x: &str,
        count_y: &str,
        spacing_y: &str,
    ) -> Result<u64, String> {
        let reply = self.cmd(
            "solid.pattern.rectangular",
            json!({
                "name": name, "features": features,
                "dir1": [1, 0, 0], "count1": count_x, "spacing1": spacing_x,
                "dir2": [0, 1, 0], "count2": count_y, "spacing2": spacing_y,
            }),
        )?;
        Ok(reply["feature"].as_u64().unwrap_or(0))
    }

    /// A sketch of circles at `centres`, patterned across the grid.
    ///
    /// The pattern lives in the **sketch**, so one extrude-cut over it drills
    /// the whole grid in a single feature. It has to be an extrude-cut and not
    /// `solid.hole`: a hole feature captures its sketch's points when it is
    /// created and never sees the ones a parametric pattern adds later, which
    /// fails silently — closed body, plausible volume, missing holes.
    #[allow(clippy::too_many_arguments)]
    pub fn circle_grid(
        &mut self,
        name: &str,
        offset: &str,
        centres: &[(String, String)],
        diameter: &str,
        count_x: &str,
        spacing_x: &str,
        count_y: &str,
        spacing_y: &str,
    ) -> Result<(), String> {
        self.cmd(
            "sketch.create",
            json!({"plane": "XY", "offset": offset, "name": name}),
        )?;
        let mut ids = Vec::new();
        for (i, (cx, cy)) in centres.iter().enumerate() {
            self.cmd(
                "sketch.circle.center",
                json!({"center": [cx, cy], "diameter": diameter}),
            )?;
            ids.push(format!("c{}", i + 1));
        }
        self.cmd(
            "sketch.pattern.rectangular",
            json!({"entities": ids, "count": count_x, "spacing": spacing_x,
                   "count2": count_y, "spacing2": spacing_y}),
        )?;
        self.cmd("sketch.finish", json!({}))?;
        Ok(())
    }

    /// Make a feature follow a parameter's value by suppressing it.
    ///
    /// Always a **pair**: `drive_suppression` applies while its condition holds
    /// and is never reverted when the condition stops, so a single rule would
    /// suppress the feature permanently. `drive_parameter` is no use here at
    /// all — it only fires on configuration activation, not on a parameter
    /// change — which is why nothing else may depend on a toggle.
    pub fn toggles(&mut self, toggles: &[Toggle]) -> Result<(), String> {
        for t in toggles {
            self.cmd("config.column", json!({"feature": t.feature_name}))?;
        }
        let rules: Vec<Value> = toggles
            .iter()
            .flat_map(|t| {
                let off = json!({
                    "id": format!("{}-off", t.id),
                    "name": format!("No {} below {} {}", t.feature_name, t.param, t.threshold),
                    "condition": {"type": "parameter", "parameter": t.param,
                                  "operator": t.off_op, "expression": t.threshold},
                    "effect": {"type": "drive_suppression", "feature": t.feature, "value": true},
                });
                let on = json!({
                    "id": format!("{}-on", t.id),
                    "name": format!("{} from {} {}", t.feature_name, t.param, t.threshold),
                    "condition": {"type": "parameter", "parameter": t.param,
                                  "operator": t.on_op, "expression": t.threshold},
                    "effect": {"type": "drive_suppression", "feature": t.feature, "value": false},
                });
                [off, on]
            })
            .collect();
        // One call for every rule: the host checks the whole table once, and it
        // keeps the run well inside its 256 host calls.
        self.cmd("config.rule", json!({"rules": rules}))?;
        Ok(())
    }

    /// Start a sketch on YZ, whose x is world Y and whose y is world Z.
    /// Used for the profiles that are swept across a compartment rather than
    /// stamped on the grid: the scoop and the label shelf.
    pub fn sketch_yz(&mut self, name: &str, offset: &str) -> Result<(), String> {
        self.cmd(
            "sketch.create",
            json!({"plane": "YZ", "offset": offset, "name": name}),
        )?;
        Ok(())
    }

    /// A polyline. Each point is `["x expr", "y expr"]`, or the id of a point
    /// another curve already made (`"l1.end"`), which is how a profile closes
    /// onto itself without repeating a coordinate.
    pub fn line(&mut self, points: Value, closed: bool, ids: Option<Value>) -> Result<(), String> {
        let mut args = json!({"points": points});
        let map = args.as_object_mut().expect("object");
        if closed {
            map.insert("closed".into(), json!(true));
        }
        if let Some(ids) = ids {
            map.insert("ids".into(), ids);
        }
        self.cmd("sketch.line", args)?;
        Ok(())
    }

    /// An arc by centre, start and end, counter-clockwise.
    pub fn arc(&mut self, center: Value, start: Value, end: Value) -> Result<(), String> {
        self.cmd(
            "sketch.arc.center_point",
            json!({"center": center, "start": start, "end": end}),
        )?;
        Ok(())
    }

    pub fn finish_sketch(&mut self) -> Result<(), String> {
        self.cmd("sketch.finish", json!({}))?;
        Ok(())
    }

    /// Suppress features outright.
    ///
    /// Needed because **a configuration rule does not apply itself when it is
    /// created**. Rules fire on a parameter change or on activation, and by the
    /// time we add them the parameters already hold their values, so nothing
    /// fires and a feature the user asked to be off is still there. The rules
    /// make the toggle work *afterwards*; this sets where it starts.
    pub fn suppress_now(&mut self, features: &[&str]) -> Result<(), String> {
        if features.is_empty() {
            return Ok(());
        }
        self.cmd(
            "timeline.suppress",
            json!({"features": features, "suppressed": true}),
        )?;
        Ok(())
    }

    /// Configuration rules are refused until the table has a row.
    pub fn config_row(&mut self, name: &str) -> Result<(), String> {
        self.cmd("config.row", json!({"name": name}))?;
        Ok(())
    }

    pub fn view_fit(&mut self) -> Result<(), String> {
        self.cmd("view.fit", json!({}))?;
        Ok(())
    }
}

/// One feature's visibility, tied to a parameter.
///
/// Always a **pair** of rules: `drive_suppression` applies while its condition
/// holds and is never reverted when the condition stops, so a single rule would
/// suppress the feature permanently.
pub struct Toggle<'a> {
    pub id: &'a str,
    pub feature: u64,
    pub feature_name: &'a str,
    pub param: &'a str,
    /// The comparison that turns the feature OFF, and its complement.
    pub off_op: &'a str,
    pub on_op: &'a str,
    pub threshold: &'a str,
}

/// Everything that follows the same on/off parameter, as a pair of rules each.
pub fn switched_by<'a>(
    param: &'a str,
    off_op: &'a str,
    on_op: &'a str,
    threshold: &'a str,
    features: &[(&'a str, u64, &'a str)],
) -> Vec<Toggle<'a>> {
    features
        .iter()
        .map(|(id, feature, feature_name)| Toggle {
            id,
            feature: *feature,
            feature_name,
            param,
            off_op,
            on_op,
            threshold,
        })
        .collect()
}

#[derive(Clone, Copy)]
pub enum Dir {
    Up,
    Down,
}

#[derive(Clone, Copy)]
pub enum Taper {
    None,
    /// Widening along the extrusion direction.
    Out,
    /// Narrowing along it.
    In,
}

#[derive(Clone, Copy)]
pub enum Op {
    New,
    Join,
    Cut,
}

impl Op {
    fn as_str(self) -> &'static str {
        match self {
            Op::New => "new",
            Op::Join => "join",
            Op::Cut => "cut",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Body<'a> {
    New(&'a str),
    Into(&'a str),
}

/// A `Runner` that records instead of running, for tests.
#[derive(Default)]
pub struct Recorder {
    pub calls: Vec<(String, Value)>,
    next_feature: u64,
}

impl Runner for Recorder {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, String> {
        self.calls.push((command.to_owned(), args));
        self.next_feature += 1;
        Ok(json!({"feature": self.next_feature}))
    }
}

impl Recorder {
    /// Every command id used, in order.
    pub fn commands(&self) -> Vec<&str> {
        self.calls.iter().map(|(c, _)| c.as_str()).collect()
    }

    /// The arguments of each call to `command`.
    pub fn args_for(&self, command: &str) -> Vec<&Value> {
        self.calls
            .iter()
            .filter(|(c, _)| c == command)
            .map(|(_, a)| a)
            .collect()
    }
}
