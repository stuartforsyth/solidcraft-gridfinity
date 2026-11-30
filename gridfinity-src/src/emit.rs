//! The seam between the builders and the host.
//!
//! Everything the plugin does is a SolidCraft command with JSON arguments, so
//! the builders talk to this trait and nothing else. The Wasm guest supplies
//! the real implementation; `Recorder` supplies a fake, which is what lets the
//! builders be tested natively with no CAD kernel and no Wasm toolchain.
//!
//! `Design` also carries the object's [`Scope`], and every name and expression
//! that passes through here is resolved against it. That is deliberate: a
//! builder that could emit a raw parameter name would collide with the other
//! objects in the design, and making this the only road to the host means the
//! builders cannot do it by accident. Expressions are written as templates with
//! their parameter names in braces — see [`Scope::ex`].

use serde_json::{json, Value};

use crate::scope::{Existing, Scope};

/// Runs one SolidCraft command and returns its reply.
pub trait Runner {
    fn run(&mut self, command: &str, args: Value) -> Result<Value, String>;

    /// How far along the build is, for the host's progress indicator.
    ///
    /// Worth having because the time is spent *inside* the host calls: every
    /// `solid.extrude` blocks while the kernel computes it, and a 6×6×6 bin is
    /// around half a minute of that. Reporting between stages is therefore
    /// reporting real progress, not guessing at it.
    fn progress(&mut self, _fraction: f32, _message: &str) {}

    /// Whether the user has asked to stop. Checked between stages, which is
    /// the only place the guest is running rather than blocked in the host.
    fn cancelled(&mut self) -> bool {
        false
    }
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
    /// Floats it to the top of the parameters table.
    pub favorite: bool,
}

impl Param {
    /// Mark this one a favourite, so it sorts above the derived values.
    ///
    /// An object emits around sixty parameters and only a handful of them are
    /// knobs; the rest are derived and say "Do not edit". Without this the
    /// table is alphabetical, so `grid_x` sits between `foot_wall` and
    /// `inner_x` and the user has to know which of sixty rows to touch.
    pub fn fav(mut self) -> Self {
        self.favorite = true;
        self
    }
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
        favorite: false,
    }
}

pub const UNITLESS: &str = "";
pub const MM: &str = "mm";
pub const DEG: &str = "deg";

pub struct Design<'r, R: Runner> {
    runner: &'r mut R,
    calls: usize,
    scope: Scope,
}

impl<'r, R: Runner> Design<'r, R> {
    pub fn new(runner: &'r mut R) -> Self {
        Design {
            runner,
            calls: 0,
            scope: Scope::unscoped(),
        }
    }

    /// Adopt the scope this object's names belong to. Called once, after
    /// reading the design to work out which object this is.
    pub fn enter(&mut self, scope: Scope) {
        self.scope = scope;
    }

    pub fn scope(&self) -> &Scope {
        &self.scope
    }

    /// How many host calls have been made. The host allows 256 per run and will
    /// not raise it without the user changing a preference, so a builder that
    /// grows past that is a defect, not a configuration problem.
    pub fn calls(&self) -> usize {
        self.calls
    }

    /// Mark the start of a stage of the build: report it, and give the user a
    /// chance to have cancelled.
    ///
    /// `fraction` is roughly how much of the work is behind us. The weights are
    /// not even, because the stages are not: the patterned ones cost with the
    /// cell count and dominate a large grid.
    pub fn stage(&mut self, fraction: f32, message: &str) -> Result<(), crate::BuildError> {
        if self.runner.cancelled() {
            return Err(crate::BuildError::Cancelled);
        }
        self.runner.progress(fraction, message);
        Ok(())
    }

    pub fn cmd(&mut self, command: &str, args: Value) -> Result<Value, String> {
        self.calls += 1;
        self.runner.run(command, args)
    }

    /// The user parameters the design already has, with their computed values.
    ///
    /// Parameters are design-wide, not per body, so this is the only record of
    /// what the design already holds: `crate::scope::plan` reads the object
    /// slugs out of these names and the free space out of their values.
    pub fn existing_parameters(&mut self) -> Result<Vec<Existing>, String> {
        let reply = self.cmd("parameters.list", json!({"filter": "user"}))?;
        Ok(reply["parameters"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|p| {
                        p["name"].as_str().map(|name| Existing {
                            name: name.to_owned(),
                            value: p["value"].as_f64(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    pub fn params(&mut self, params: &[Param]) -> Result<(), String> {
        for p in params {
            self.add_param(p)?;
        }
        Ok(())
    }

    fn add_param(&mut self, p: &Param) -> Result<(), String> {
        let name = self.scope.param(p.name);
        let expr = self.scope.ex(&p.expr);
        let mut args = json!({"name": name, "expression": expr,
                              "unit": p.unit, "comment": p.comment});
        if p.favorite {
            args.as_object_mut()
                .expect("object")
                .insert("favorite".into(), json!(true));
        }
        self.cmd("parameters.add", args)?;
        Ok(())
    }

    /// Add the shared constants this design does not have yet.
    ///
    /// `pitch` and `unit_h` are the Gridfinity grid itself, so every object in
    /// a design has to agree on them — change `pitch` and the bin and its
    /// baseplate both follow, which is exactly right. `parameters.add` refuses
    /// a name the design already has, so the second object must skip them
    /// rather than re-adding them.
    pub fn shared_params(&mut self, existing: &[Existing], params: &[Param]) -> Result<(), String> {
        for p in params {
            let name = self.scope.param(p.name);
            if existing.iter().any(|e| e.name == name) {
                continue;
            }
            self.add_param(p)?;
        }
        Ok(())
    }

    /// A rounded rectangle on XY at `offset`, given by opposite corners and a
    /// radius — all expression templates, so the sketch follows the parameters.
    /// This one shape builds the whole of Gridfinity: every foot, pocket, lip
    /// and compartment is a rounded rectangle, tapered or not.
    pub fn rrect(
        &mut self,
        name: &str,
        offset: &str,
        p0: (&str, &str),
        p1: (&str, &str),
        radius: &str,
    ) -> Result<(), String> {
        let (name, offset) = (self.scope.feature(name), self.scope.ex(offset));
        let p0 = [self.scope.ex(p0.0), self.scope.ex(p0.1)];
        let p1 = [self.scope.ex(p1.0), self.scope.ex(p1.1)];
        let radius = self.scope.ex(radius);
        self.cmd(
            "sketch.create",
            json!({"plane": "XY", "offset": offset, "name": name}),
        )?;
        self.cmd(
            "sketch.rectangle.rounded",
            json!({"p0": p0, "p1": p1, "radius": radius}),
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
            "name": self.scope.feature(name),
            "sketch": self.scope.feature(sketch),
            "distance": self.scope.ex(distance),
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
            Taper::OutBy(angle) => {
                map.insert("taper".into(), json!(self.scope.ex(angle)));
                map.insert("corner".into(), json!("round"));
            }
        }
        // The body belongs to the object, not to the feature, so it is the
        // scope's own name: `Bin`, `Bin 2`, `Baseplate`.
        let body_name = self.scope.body();
        match body {
            Body::New => map.insert("body_name".into(), json!(body_name)),
            Body::Own => map.insert("targets".into(), json!([body_name])),
        };
        // Name the feature in the failure. The host reports the body and the
        // kernel's complaint but not which extrude asked for it, and with
        // twenty-odd of them per object that is the difference between a
        // one-line fix and a bisection.
        let reply = self
            .cmd("solid.extrude", args)
            .map_err(|e| format!("extruding `{name}`: {e}"))?;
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
        let features: Vec<String> = features.iter().map(|f| self.scope.feature(f)).collect();
        let args = json!({
            "name": self.scope.feature(name), "features": features,
            "dir1": [1, 0, 0], "count1": self.scope.ex(count_x),
            "spacing1": self.scope.ex(spacing_x),
            "dir2": [0, 1, 0], "count2": self.scope.ex(count_y),
            "spacing2": self.scope.ex(spacing_y),
        });
        let reply = self.cmd("solid.pattern.rectangular", args)?;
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
        let (name, offset) = (self.scope.feature(name), self.scope.ex(offset));
        self.cmd(
            "sketch.create",
            json!({"plane": "XY", "offset": offset, "name": name}),
        )?;
        let mut ids = Vec::new();
        for (i, (cx, cy)) in centres.iter().enumerate() {
            let centre = [self.scope.ex(cx), self.scope.ex(cy)];
            let diameter = self.scope.ex(diameter);
            self.cmd(
                "sketch.circle.center",
                json!({"center": centre, "diameter": diameter}),
            )?;
            ids.push(format!("c{}", i + 1));
        }
        let args = json!({"entities": ids,
                          "count": self.scope.ex(count_x), "spacing": self.scope.ex(spacing_x),
                          "count2": self.scope.ex(count_y), "spacing2": self.scope.ex(spacing_y)});
        self.cmd("sketch.pattern.rectangular", args)?;
        self.cmd("sketch.finish", json!({}))?;
        Ok(())
    }

    /// Make a feature follow a parameter's value by suppressing it.
    ///
    /// Always a **pair**: `drive_suppression` applies while its condition holds
    /// and is never reverted when the condition stops, so a single rule would
    /// suppress the feature permanently. `drive_parameter` is no use here at
    /// all — it only fires on configuration activation, not on a parameter
    /// change (re-tested on 0.51.1) — which is why nothing else may depend on a
    /// toggle.
    pub fn toggles(&mut self, toggles: &[Toggle]) -> Result<(), String> {
        for t in toggles {
            let feature = self.scope.feature(t.feature_name);
            self.cmd("config.column", json!({"feature": feature}))?;
        }
        let rules: Vec<Value> = toggles
            .iter()
            .flat_map(|t| {
                let (param, feature) = (
                    self.scope.param(t.param),
                    self.scope.feature(t.feature_name),
                );
                // Resolved like any other expression. Every threshold today is
                // a bare number, but a rule's condition is an expression, so
                // one that compared against a parameter would otherwise be the
                // single place a name escaped its scope.
                let threshold = self.scope.ex(t.threshold);
                let off = json!({
                    "id": self.scope.rule_id(&format!("{}-off", t.id)),
                    "name": format!("No {feature} below {param} {threshold}"),
                    "condition": {"type": "parameter", "parameter": param,
                                  "operator": t.off_op, "expression": threshold},
                    "effect": {"type": "drive_suppression", "feature": t.feature, "value": true},
                });
                let on = json!({
                    "id": self.scope.rule_id(&format!("{}-on", t.id)),
                    "name": format!("{feature} from {param} {threshold}"),
                    "condition": {"type": "parameter", "parameter": param,
                                  "operator": t.on_op, "expression": threshold},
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

    /// Start a sketch on XY at `offset`, for a profile that `rrect` and
    /// `circle_grid` cannot draw — the printable slit's slot, whose ends are
    /// arcs of the magnet pocket.
    pub fn sketch_xy(&mut self, name: &str, offset: &str) -> Result<(), String> {
        let (name, offset) = (self.scope.feature(name), self.scope.ex(offset));
        self.cmd(
            "sketch.create",
            json!({"plane": "XY", "offset": offset, "name": name}),
        )?;
        Ok(())
    }

    /// Copy everything in the open sketch across the grid.
    ///
    /// Patterning in the **sketch** is what keeps one extrude-cut covering the
    /// whole grid, so the feature count never follows the cell count. It
    /// handles a mixed profile: verified on the real kernel with eight lines
    /// and eight arcs, which came out as six slots of exactly the right area.
    pub fn sketch_grid(
        &mut self,
        entities: &[String],
        count_x: &str,
        spacing_x: &str,
        count_y: &str,
        spacing_y: &str,
    ) -> Result<(), String> {
        let args = json!({"entities": entities,
                          "count": self.scope.ex(count_x), "spacing": self.scope.ex(spacing_x),
                          "count2": self.scope.ex(count_y), "spacing2": self.scope.ex(spacing_y)});
        self.cmd("sketch.pattern.rectangular", args)?;
        Ok(())
    }

    /// Start a sketch on XZ, whose x is world X and whose y is **world −Z**
    /// (`sketch.create`'s own words: "on XZ, +X and -Z"). Its normal is +Y, so
    /// `offset` is a world Y and an undirected extrude runs **away from the
    /// wall**, out along +Y.
    ///
    /// The one plane that cuts into a shelf's back plate, which is the only
    /// thing in this project that faces sideways.
    pub fn sketch_xz(&mut self, name: &str, offset: &str) -> Result<(), String> {
        let (name, offset) = (self.scope.feature(name), self.scope.ex(offset));
        self.cmd(
            "sketch.create",
            json!({"plane": "XZ", "offset": offset, "name": name}),
        )?;
        Ok(())
    }

    /// One circle in the open sketch. `circle_grid` makes its own XY sketch;
    /// this is for a profile drawn on a plane of the caller's choosing.
    pub fn circle(&mut self, centre: (&str, &str), diameter: &str) -> Result<(), String> {
        let centre = [self.scope.ex(centre.0), self.scope.ex(centre.1)];
        let diameter = self.scope.ex(diameter);
        self.cmd(
            "sketch.circle.center",
            json!({"center": centre, "diameter": diameter}),
        )?;
        Ok(())
    }

    /// Start a sketch on YZ, whose x is world Y and whose y is world Z.
    /// Used for the profiles that are swept across a compartment rather than
    /// stamped on the grid: the scoop and the label shelf. `offset` is
    /// therefore a world **X**, so it carries the object's origin.
    pub fn sketch_yz(&mut self, name: &str, offset: &str) -> Result<(), String> {
        let (name, offset) = (self.scope.feature(name), self.scope.ex(offset));
        self.cmd(
            "sketch.create",
            json!({"plane": "YZ", "offset": offset, "name": name}),
        )?;
        Ok(())
    }

    /// A polyline. Each point is `["x template", "y template"]`, or the id of a
    /// point another curve already made (`"l1.end"`), which is how a profile
    /// closes onto itself without repeating a coordinate. Resolution leaves an
    /// id alone, because an id carries no braces.
    pub fn line(&mut self, points: Value, closed: bool, ids: Option<Value>) -> Result<(), String> {
        let mut args = json!({"points": self.resolve(points)});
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
        let args = json!({
            "center": self.resolve(center),
            "start": self.resolve(start),
            "end": self.resolve(end),
        });
        self.cmd("sketch.arc.center_point", args)?;
        Ok(())
    }

    /// Resolve every string in a JSON value as an expression template.
    fn resolve(&self, v: Value) -> Value {
        match v {
            Value::String(s) => Value::String(self.scope.ex(&s)),
            Value::Array(a) => Value::Array(a.into_iter().map(|x| self.resolve(x)).collect()),
            other => other,
        }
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
        let features: Vec<String> = features.iter().map(|f| self.scope.feature(f)).collect();
        self.cmd(
            "timeline.suppress",
            json!({"features": features, "suppressed": true}),
        )?;
        Ok(())
    }

    /// Configuration rules are refused until the table has a row.
    ///
    /// The row is the design's, not the object's: a configuration row is a set
    /// of values for the whole design. `config.row` adds a row for a name the
    /// table does not have and otherwise just updates that row, so a second
    /// object asserting the same name is harmless rather than a duplicate.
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
    /// Widening along the extrusion direction, at 45 degrees.
    Out,
    /// Narrowing along it, at 45 degrees.
    In,
    /// Widening at an angle of the caller's choosing, as an expression
    /// template over a parameter in degrees.
    ///
    /// Every other taper in this project is 45 degrees, because every other
    /// one is Gridfinity's own geometry. The Skådis clip seat's recess is not:
    /// it is a cone the clip's foot twists inside, and the angle is whatever
    /// the measured radii say it is.
    OutBy(&'static str),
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

/// Which body an extrude lands in. Always this object's own — the name comes
/// from the scope, so one object can never reach into another's body.
#[derive(Clone, Copy)]
pub enum Body {
    /// Start this object's body.
    New,
    /// Add to or cut from it.
    Own,
}

/// A `Runner` that records instead of running, for tests.
///
/// It answers `parameters.list` from the parameters it has been asked to add,
/// which is what lets one `Recorder` build a bin and then a baseplate exactly
/// as the host would — the second build reads the first's parameters and scopes
/// itself around them. Values are not evaluated (there is no expression engine
/// here), so an expression comes back as `None`, the same as a parameter the
/// host cannot work out.
#[derive(Default)]
pub struct Recorder {
    pub calls: Vec<(String, Value)>,
    /// Every `(fraction, message)` the builder reported, in order.
    pub stages: Vec<(f32, String)>,
    /// Report cancellation once this many stages have been reported.
    pub cancel_after: Option<usize>,
    next_feature: u64,
    params: Vec<Existing>,
}

impl Runner for Recorder {
    fn progress(&mut self, fraction: f32, message: &str) {
        self.stages.push((fraction, message.to_owned()));
    }

    fn cancelled(&mut self) -> bool {
        self.cancel_after
            .is_some_and(|after| self.stages.len() >= after)
    }

    fn run(&mut self, command: &str, args: Value) -> Result<Value, String> {
        if command == "parameters.list" {
            let rows: Vec<Value> = self
                .params
                .iter()
                .map(|p| json!({"name": p.name, "value": p.value}))
                .collect();
            self.calls.push((command.to_owned(), args));
            return Ok(json!({"parameters": rows, "count": rows.len()}));
        }
        if command == "parameters.add" {
            let name = args["name"].as_str().unwrap_or_default().to_owned();
            if self.params.iter().any(|p| p.name == name) {
                // The host refuses a duplicate name, and a test that did not
                // would miss the whole point of scoping.
                return Err(format!("parameters.add: `{name}` already exists"));
            }
            // Only a literal number has a value without an engine to evaluate
            // it; that is enough, because placement reads `x0` and `span_x`,
            // and a builder seeds `x0` as a literal for exactly this reason.
            let value = args["expression"]
                .as_str()
                .and_then(|e| e.parse::<f64>().ok());
            self.params.push(Existing { name, value });
        }
        self.calls.push((command.to_owned(), args));
        self.next_feature += 1;
        Ok(json!({"feature": self.next_feature}))
    }
}

impl Recorder {
    /// A recorder that reports cancellation once `stages` have been reported,
    /// for testing that a build stops when the user asks it to.
    pub fn cancelling_after(stages: usize) -> Self {
        Recorder {
            cancel_after: Some(stages),
            ..Recorder::default()
        }
    }

    /// Give a parameter the value the host would have computed.
    ///
    /// There is no expression engine here, so an expression's value is `None`
    /// and only a literal has one. Placement reads `span_x`, which is derived,
    /// so a test that wants a second object placed realistically has to supply
    /// what the real `parameters.list` would report. The value comes from
    /// `Bin::size()`, which is the same arithmetic the test cases assert.
    pub fn set_value(&mut self, name: &str, value: f64) {
        if let Some(p) = self.params.iter_mut().find(|p| p.name == name) {
            p.value = Some(value);
        } else {
            self.params.push(Existing {
                name: name.to_owned(),
                value: Some(value),
            });
        }
    }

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

    /// Every parameter name added, in order.
    pub fn parameter_names(&self) -> Vec<&str> {
        self.params.iter().map(|p| p.name.as_str()).collect()
    }

    /// Every string that reached the host, wherever it sat in the arguments.
    /// Used to prove no expression template escaped unresolved.
    pub fn strings(&self) -> Vec<&str> {
        fn walk<'a>(v: &'a Value, out: &mut Vec<&'a str>) {
            match v {
                Value::String(s) => out.push(s),
                Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
                Value::Object(o) => o.values().for_each(|x| walk(x, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for (_, args) in &self.calls {
            walk(args, &mut out);
        }
        out
    }
}
