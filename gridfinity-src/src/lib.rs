//! Gridfinity bins and baseplates for SolidCraft.
//!
//! What lands in the design is an **editable parametric model**, not a mesh:
//! every dimension is a design parameter and every feature field an expression
//! over them, so the dialog seeds the model and the parameters table edits it
//! afterwards. Change `grid_x` and the bin grows — feet, holes and dividers
//! with it — because `solid.pattern.rectangular` takes its count as an
//! expression.
//!
//! The dimensions are in `spec`, and each traces to `spec/DIMENSIONS.md`, which
//! records its source and confidence. Several were settled by measuring
//! reference models rather than reading documentation, because the written
//! sources disagreed.

pub mod baseplate;
pub mod bin;
pub mod emit;
pub mod lid;
pub mod params;
pub mod scope;
pub mod shelf;
pub mod spec;
pub mod volume;

pub use emit::{Recorder, Runner};

/// Why a build stopped.
#[derive(Debug)]
pub enum BuildError {
    /// A command failed; the host's own message is the useful one.
    Host(String),
    /// A valid request this plugin cannot carry out.
    Unsupported(String),
    /// The user asked to stop while it was building.
    Cancelled,
}

impl From<String> for BuildError {
    fn from(s: String) -> Self {
        BuildError::Host(s)
    }
}

pub use params::{Baseplate, Bin, Invalid, Lid, Shelf};

use serde_json::Value;

/// Check an entry's parameters without building anything.
pub fn check(entry: &str, params: &Value) -> Result<(), Invalid> {
    match entry {
        "bin" => Bin::from_json(params).validate(),
        "baseplate" => Baseplate::from_json(params).validate(),
        "lid" => Lid::from_json(params).validate(),
        "shelf" => Shelf::from_json(params).validate(),
        other => Err(("entry".into(), format!("no entry `{other}`"))),
    }
}

#[cfg(target_arch = "wasm32")]
mod guest {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use super::*;
    use craft::plugin::{
        commands, control, log,
        types::{FieldFailure, PluginError},
    };
    use serde_json::json;

    /// Runs commands on the host, keeping the first failure exactly as the host
    /// reported it so the user sees the real reason rather than our paraphrase.
    struct Host {
        failure: Option<PluginError>,
    }

    impl Runner for Host {
        fn progress(&mut self, fraction: f32, message: &str) {
            control::progress(fraction, message);
        }

        fn cancelled(&mut self) -> bool {
            control::cancelled()
        }

        fn run(&mut self, command: &str, args: Value) -> Result<Value, String> {
            match commands::run(command, &args.to_string()) {
                Ok(s) => Ok(serde_json::from_str(&s).unwrap_or(Value::Null)),
                Err(e) => {
                    let text = format!("{command}: {e:?}");
                    self.failure.get_or_insert(e);
                    Err(text)
                }
            }
        }
    }

    struct Gridfinity;

    impl exports::craft::plugin::entry::Guest for Gridfinity {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            let v: Value = serde_json::from_str(&params).unwrap_or(json!({}));
            if let Err((field, reason)) = check(&entry, &v) {
                return Err(PluginError::InvalidInput(FieldFailure { field, reason }));
            }
            let mut host = Host { failure: None };
            let built = if entry == "baseplate" {
                let p = Baseplate::from_json(&v);
                let (mx, my) = p.margin();
                log::log(
                    log::Level::Info,
                    &if p.fit_x > 0.0 || p.fit_y > 0.0 {
                        format!(
                            "making a {}x{} baseplate, fitted to {}x{} mm with {mx:.1}x{my:.1} mm spare",
                            p.grid_x, p.grid_y, p.fit_x, p.fit_y
                        )
                    } else {
                        format!("making a {}x{} baseplate", p.grid_x, p.grid_y)
                    },
                );
                baseplate::build(&mut host, &p).map(|(cells, calls)| (cells, calls, p.volume()))
            } else if entry == "lid" {
                let l = Lid::from_json(&v);
                log::log(
                    log::Level::Info,
                    &format!(
                        "making a {}x{} {} lid",
                        l.grid_x,
                        l.grid_y,
                        params::LID_STYLE
                            .get(l.style as usize)
                            .copied()
                            .unwrap_or("?"),
                    ),
                );
                lid::build(&mut host, &l).map(|(cells, calls)| (cells, calls, l.volume()))
            } else if entry == "shelf" {
                let s = Shelf::from_json(&v);
                log::log(
                    log::Level::Info,
                    &format!(
                        "making a {}x{} shelf{}",
                        s.grid_x,
                        s.grid_y,
                        if s.gusset {
                            format!(", braced by {} ribs", s.ribs())
                        } else {
                            String::new()
                        },
                    ),
                );
                shelf::build(&mut host, &s).map(|(cells, calls)| (cells, calls, s.volume()))
            } else {
                let b = Bin::from_json(&v);
                log::log(
                    log::Level::Info,
                    &format!("making a {}x{}x{} bin", b.grid_x, b.grid_y, b.grid_z),
                );
                bin::build(&mut host, &b).map(|(cells, calls)| (cells, calls, b.volume()))
            };
            match built {
                Ok((cells, calls, volume)) => Ok(json!({
                    "cells": cells, "commands": calls, "volume_mm3": volume,
                })
                .to_string()),
                Err(BuildError::Unsupported(why)) => Err(PluginError::Unsupported(why)),
                Err(BuildError::Cancelled) => Err(PluginError::Cancelled),
                Err(BuildError::Host(text)) => {
                    Err(host.failure.take().unwrap_or(PluginError::Trap(text)))
                }
            }
        }
    }

    export!(Gridfinity);
}

/// The shipped manifest, so the tests can check the dialog the host draws from
/// it. Compiled in rather than read at run time: a test that silently skipped
/// when the file moved would be worse than no test.
#[cfg(test)]
const MANIFEST: &str = include_str!("../../gridfinity/plugin.json");

#[cfg(test)]
mod manifest {
    use super::MANIFEST;
    use serde_json::Value;

    /// Annotations the dialog's field builder accepts on ANY field: the
    /// `ANNOTATIONS` list in `field()`, `crates/ui-egui/src/plugin_menu.rs`,
    /// solidcraft commit `6ee89ced` (the 0.49 renderer). This is the renderer's
    /// real contract, read from its source — not inferred from the guide's
    /// examples. Note `unit` IS accepted (the official plate-maker example
    /// ships one), which is why deleting it in 0.3.1/0.3.2 fixed nothing.
    const FIELD_KEYS: &[&str] = &[
        "type",
        "title",
        "description",
        "default",
        "unit",
        "x-unit",
        "units",
        "examples",
        "$comment",
        "deprecated",
        "x-solidcraft-visible-when",
        "x-solidcraft-enabled-when",
        "x-solidcraft-defaults",
        "x-solidcraft-grant",
        "x-solidcraft-section",
        "x-solidcraft-unit-from",
        "x-solidcraft-help",
    ];

    /// The constraint keywords `field()` accepts, by (type, has enum/oneOf).
    /// **Any combination missing here hits `_ => return None`.** In
    /// particular `("integer", true)`: dropdowns are STRING-ONLY — `choices()`
    /// also requires every `const` to be a string. One undrawable field makes
    /// `form()` return `None` for the WHOLE schema, and the dialog opens with
    /// zero fields, Run greyed out, under "This entry needs to be run from the
    /// agent or CLI". That was this plugin's bug through 0.3.2: `stacking_lip`
    /// and `base_holes` were integer `oneOf`s. Neither `plugin check` nor
    /// `plugin test` can catch it — they never draw a dialog — so this test is
    /// the only guard.
    fn constraints(ty: &str, choice: bool) -> Option<&'static [&'static str]> {
        match (ty, choice) {
            ("number", false) => Some(&[
                "minimum",
                "maximum",
                "exclusiveMinimum",
                "exclusiveMaximum",
                "multipleOf",
            ]),
            ("integer", false) => {
                Some(&["minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum"])
            }
            ("boolean", false) => Some(&[]),
            // The installed 0.49.1 (commit 7b2bd2be) allows nothing else on a
            // dropdown; newer builds add minLength/maxLength/format. Keep the
            // stricter list so the dialog draws on both.
            ("string", true) => Some(&["enum", "oneOf"]),
            ("string", false) => Some(&["minLength", "maxLength", "format", "x-solidcraft-font"]),
            _ => None,
        }
    }

    /// Keywords on the schema root. `form()` rejects a root carrying `$ref`,
    /// `oneOf`, `anyOf`, `allOf`, `if` or `not`, or a `type` that is not
    /// "object"; this list is the conservative subset this plugin uses.
    const ROOT_KEYS: &[&str] = &[
        "type",
        "properties",
        "required",
        "x-solidcraft-field-order",
        "x-solidcraft-sections",
    ];

    /// Every unit SolidCraft knows, from the host's own refusal message:
    /// `unknown unit \`u\` (mm, cm, m, um, µm, in, …)`.
    const UNITS: &[&str] = &[
        "mm", "cm", "m", "um", "µm", "in", "inch", "ft", "yd", "km", "mil", "nm", "deg", "rad",
        "g", "kg", "lb", "ml", "mm³", "cm³", "m³", "in³", "ft³", "mm²", "cm²", "m²", "in²", "ft²",
    ];

    fn entries() -> Vec<Value> {
        let m: Value = serde_json::from_str(MANIFEST).expect("the manifest is JSON");
        m["runtime"]["entries"].as_array().expect("entries").clone()
    }

    #[test]
    fn every_unit_is_one_the_host_knows() {
        // `grid_x`, `grid_y` and `grid_z` once declared `"unit": "u"` for
        // "cells", and `u` is not a unit — `parameters.add` answers
        // ``unknown unit `u` `` and lists the real ones. An input schema the
        // host cannot draw leaves Run switched off under "This entry needs to
        // be run from the agent or CLI".
        //
        // That was never the cause of the dead dialog (see
        // `the_schema_uses_only_keywords_the_dialog_draws`), and chasing it
        // cost two releases. But it is a real way to break the form, and 0.3.2
        // removed every `unit` key while hunting the wrong bug, which took this
        // guard with it. The units are back on `wall`, `magnet_d` and
        // `magnet_depth`, so the guard is too.
        for e in entries() {
            let name = e["name"].as_str().unwrap_or("?");
            for (field, schema) in e["input_schema"]["properties"]
                .as_object()
                .expect("properties")
            {
                let Some(unit) = schema["unit"].as_str() else {
                    continue;
                };
                assert!(
                    UNITS.contains(&unit),
                    "{name}.{field} declares unit `{unit}`, which the host does not know, \
                     so the whole dialog refuses to draw"
                );
            }
        }
    }

    #[test]
    fn every_dropdown_offers_exactly_the_names_the_builder_resolves() {
        // The dialog can only draw a dropdown on strings, but the design has to
        // carry a number, because the configuration rules compare it with
        // `eq`/`ge`. So `params.rs` holds a name-per-number table and the
        // manifest holds the names, and they must not drift: a schema offering
        // an option the table does not know would resolve to an out-of-range
        // number and be refused, and one in a different ORDER would silently
        // build the wrong variant.
        //
        // Nothing else would catch either. Every plugin test case, every MCP
        // call and every `--param` in `scripts/sweep.py` passes the number and
        // never reads this enum.
        for (entry, field, names) in [
            ("bin", "stacking_lip", crate::params::STACKING_LIP),
            ("bin", "base_holes", crate::params::BASE_HOLES),
            ("lid", "style", crate::params::LID_STYLE),
        ] {
            let e = entries()
                .into_iter()
                .find(|e| e["name"] == entry)
                .unwrap_or_else(|| panic!("no entry {entry}"));
            let f = &e["input_schema"]["properties"][field];
            let offered: Vec<&str> = f["enum"]
                .as_array()
                .unwrap_or_else(|| panic!("{entry}.{field} has no enum"))
                .iter()
                .map(|v| v.as_str().expect("a string option"))
                .collect();
            assert_eq!(offered, names, "{entry}.{field} offers the wrong names");
            let default = f["default"]
                .as_str()
                .unwrap_or_else(|| panic!("{entry}.{field}'s default is not one of its names"));
            assert!(
                names.contains(&default),
                "{entry}.{field} defaults to `{default}`, which it does not offer"
            );
        }
    }

    #[test]
    fn the_schema_uses_only_keywords_the_dialog_draws() {
        // **This is why the dialog never worked.** The renderer's `field()`
        // matches on (type, has enum/oneOf) and returns `None` for every
        // combination it does not draw — above all an integer with `oneOf`,
        // because dropdowns exist only on strings. One `None` field makes the
        // whole form `None`, and the dialog opens blank with Run greyed out
        // under "This entry needs to be run from the agent or CLI".
        //
        // Nothing else catches this. `plugin check` said "no problems" and
        // every plugin test passed, because a test calls the entry with
        // parameters and never opens a dialog. So this port of `field()`'s
        // keyword tables is the guard: widen it only against the renderer's
        // source (`crates/ui-egui/src/plugin_menu.rs`), never against prose.
        for e in entries() {
            let name = e["name"].as_str().unwrap_or("?");
            let schema = &e["input_schema"];
            for key in schema.as_object().expect("a schema").keys() {
                assert!(
                    ROOT_KEYS.contains(&key.as_str()),
                    "{name}'s schema root has `{key}`, which the dialog does not draw"
                );
            }
            for (field, f) in schema["properties"].as_object().expect("properties") {
                let f = f.as_object().expect("a field");
                let ty = f["type"].as_str().expect("a type");
                let choice = f.contains_key("enum") || f.contains_key("oneOf");
                let allowed = constraints(ty, choice).unwrap_or_else(|| {
                    panic!(
                        "{name}.{field} is a {ty} with enum/oneOf — the dialog draws \
                         dropdowns on strings ONLY, and one such field blanks the \
                         whole dialog (Run off, \"run from the agent or CLI\")"
                    )
                });
                if choice {
                    assert!(
                        f.contains_key("enum") != f.contains_key("oneOf"),
                        "{name}.{field} has both enum and oneOf; the dialog draws neither"
                    );
                    let consts: Vec<&Value> = f
                        .get("enum")
                        .and_then(Value::as_array)
                        .map(|a| a.iter().collect())
                        .unwrap_or_else(|| {
                            f["oneOf"]
                                .as_array()
                                .expect("oneOf options")
                                .iter()
                                .map(|o| &o["const"])
                                .collect()
                        });
                    for v in consts {
                        assert!(
                            v.is_string(),
                            "{name}.{field} offers {v}: dropdown values must be strings, \
                             or the dialog blanks"
                        );
                    }
                }
                for key in f.keys() {
                    assert!(
                        FIELD_KEYS.contains(&key.as_str()) || allowed.contains(&key.as_str()),
                        "{name}.{field} ({ty}) has `{key}`, which the dialog does not \
                         draw — one of these blanks the whole dialog, not just the field"
                    );
                }
            }
        }
    }

    #[test]
    fn every_condition_names_a_value_its_controller_can_take() {
        // The other way to break the dialog: a `visible-when` naming a value
        // outside the controller's `oneOf` is rejected when the plugin loads.
        // It also catches the subtler mistake, which this had: `base_holes`
        // grew a third option for the printable slit while the magnet pocket
        // fields stayed visible only for 1 and 2 — so choosing the slit, which
        // needs the pocket, hid the pocket's own fields.
        for e in entries() {
            let name = e["name"].as_str().unwrap_or("?");
            let props = e["input_schema"]["properties"]
                .as_object()
                .expect("properties");
            for (field, schema) in props {
                let Some(when) = schema.get("x-solidcraft-visible-when") else {
                    continue;
                };
                let controller = when["field"].as_str().expect("a controller");
                let target = props
                    .get(controller)
                    .unwrap_or_else(|| panic!("{name}.{field} names missing {controller}"));
                // A bounded integer's values are its range; a dropdown's are
                // its consts. (A dropdown is string-only in the dialog, but an
                // old manifest reintroducing one should still be checked.)
                let allowed: Vec<Value> = if let Some(options) = target["oneOf"].as_array() {
                    options.iter().map(|o| o["const"].clone()).collect()
                } else if let Some(values) = target["enum"].as_array() {
                    // The form a dropdown actually takes here: a string `enum`.
                    // Without this arm the whole check would fall through to
                    // `continue` and silently stop guarding anything.
                    values.clone()
                } else if target["type"] == "integer" {
                    let lo = target["minimum"].as_i64().expect("a minimum");
                    let hi = target["maximum"].as_i64().expect("a maximum");
                    (lo..=hi).map(Value::from).collect()
                } else {
                    continue;
                };
                let allowed: Vec<&Value> = allowed.iter().collect();
                let wanted: Vec<&Value> = when["in"]
                    .as_array()
                    .map(|a| a.iter().collect())
                    .unwrap_or_else(|| vec![&when["eq"]]);
                for v in &wanted {
                    assert!(
                        allowed.contains(v),
                        "{name}.{field} is shown for {controller} = {v}, which is not \
                         a value it can take"
                    );
                }
                // Every option the pocket is needed for must show its fields.
                if controller == "base_holes" && field.starts_with("magnet") {
                    for v in &allowed {
                        // `base_holes` is a string in the schema and a number in
                        // the model. Resolve through the same table `params.rs`
                        // reads, so this cannot be fooled by a rename.
                        let n = match v.as_str() {
                            Some(s) => crate::params::BASE_HOLES
                                .iter()
                                .position(|x| *x == s)
                                .unwrap_or_else(|| {
                                    panic!("base_holes offers `{s}`, unknown to params.rs")
                                }) as u64,
                            None => v.as_u64().unwrap_or(0),
                        };
                        assert_eq!(
                            n >= 1,
                            wanted.contains(v),
                            "{name}.{field} visibility disagrees with base_holes = {n}: \
                             every option from 1 up uses the magnet pocket"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_manifest_matches_the_entries_the_crate_builds() {
        // A manifest field the builder does not read, or an entry name that
        // does not exist, would both pass `plugin check`.
        let all = entries();
        let names: Vec<&str> = all
            .iter()
            .map(|e| e["name"].as_str().expect("a name"))
            .collect();
        assert_eq!(names, vec!["bin", "baseplate", "lid", "shelf"]);
        for e in entries() {
            let name = e["name"].as_str().unwrap();
            let params: serde_json::Map<String, Value> = e["input_schema"]["properties"]
                .as_object()
                .expect("properties")
                .iter()
                .map(|(k, v)| (k.clone(), v["default"].clone()))
                .collect();
            crate::check(name, &Value::Object(params))
                .unwrap_or_else(|(f, why)| panic!("{name} defaults are refused: {f}: {why}"));
        }
    }

    /// The release's own identity. `build.sh` names the zip from
    /// `Cargo.toml`, while the manifest carries the version the host installs
    /// and reports, so a drift ships `gridfinity-0.7.0.zip` that calls itself
    /// 0.6.0 — and the installed version is the one a bug report cites.
    #[test]
    fn the_manifest_version_is_the_crate_version() {
        let m: Value = serde_json::from_str(MANIFEST).expect("the manifest is JSON");
        assert_eq!(
            m["version"].as_str().expect("a version"),
            env!("CARGO_PKG_VERSION"),
            "gridfinity/plugin.json and Cargo.toml disagree about the version"
        );
    }

    /// The two manifest fields that only matter once it is downloaded rather
    /// than built. The manifest schema is closed — it takes `id`, `name`,
    /// `version`, `min_host_version`, `description`, `capabilities`,
    /// `optional_capabilities`, `extensions`, `runtime`, `shaders`, `themes`
    /// and `updates`, and nothing else: there is no `author`, `homepage` or
    /// `license` field, so attribution lives in the README and LICENSE the
    /// zip carries.
    ///
    /// `min_host_version` **is enforced**, measured directly: set to 99.0.0
    /// the host refuses the plugin with "needs SolidCraft 99.0.0 or newer;
    /// this version of SolidCraft is 0.53.0". Without it, a host too old to
    /// serve `craft:plugin@0.2.0` gives an opaque load failure instead. The
    /// floor is the WIT in `wit/PINNED`, not the newest host that works: the
    /// 0.51.1-pinned component passes all 31 cases on 0.53.0, so raising it
    /// would lock out tested versions for nothing.
    #[test]
    fn the_manifest_says_what_it_needs_and_where_to_update_from() {
        let m: Value = serde_json::from_str(MANIFEST).expect("the manifest is JSON");
        assert_eq!(
            m["min_host_version"].as_str(),
            Some("0.51.1"),
            "the host floor must match wit/PINNED"
        );
        assert_eq!(
            m["updates"]["github"].as_str(),
            Some("stuartforsyth/solidcraft-gridfinity"),
            "the host's update check reads this; a wrong repo silently never offers one"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn built(b: &Bin) -> Recorder {
        let mut r = Recorder::default();
        bin::build(&mut r, b).expect("builds");
        r
    }

    #[test]
    fn a_default_bin_builds() {
        let r = built(&Bin::default());
        let cmds = r.commands();
        assert!(cmds.contains(&"parameters.add"));
        // Feet, compartments, scoops and label shelves each get one.
        assert_eq!(
            cmds.iter()
                .filter(|c| **c == "solid.pattern.rectangular")
                .count(),
            4
        );
        // Every expectation in the model is checked against arithmetic, so the
        // builder must emit the parameters that arithmetic names.
        let names: Vec<&str> = r
            .args_for("parameters.add")
            .iter()
            .map(|a| a["name"].as_str().unwrap())
            .collect();
        for wanted in [
            "bin_grid_x",
            "bin_body_h",
            "bin_base_offset",
            "bin_comp_w",
            "bin_mag_offset",
        ] {
            assert!(names.contains(&wanted), "missing parameter {wanted}");
        }
        // The grid itself is shared, so it keeps its bare name: a bin and its
        // baseplate in one design must not disagree about the pitch.
        for shared in ["pitch", "unit_h"] {
            assert!(names.contains(&shared), "missing shared parameter {shared}");
        }
    }

    #[test]
    fn a_dropdown_name_and_its_number_mean_the_same_thing() {
        // Everything through the host sends "slit" — the host type-checks
        // params against the schema, so the numeric form no longer reaches the
        // plugin at all. This pins the resolution itself: the name must land on
        // the index the model and `volume()` use, or the dialog would build a
        // variant whose expected volume was computed for another one.
        for (table, field) in [
            (params::BASE_HOLES, "base_holes"),
            (params::STACKING_LIP, "stacking_lip"),
        ] {
            for (i, name) in table.iter().enumerate() {
                assert_eq!(
                    Bin::from_json(&json!({ field: name })),
                    Bin::from_json(&json!({ field: i })),
                    "{field} = {name:?} and {i} disagree"
                );
            }
        }
        // Case and stray whitespace are the dialog's problem, not the user's.
        assert_eq!(
            Bin::from_json(&json!({ "base_holes": " Slit " })).base_holes,
            3
        );
        // An unknown name must be refused by name, NOT quietly defaulted —
        // falling back to the default would build a bin the caller did not ask
        // for and report success.
        for wrong in ["magnets", "stacking", ""] {
            let b = Bin::from_json(&json!({ "base_holes": wrong }));
            let (field, why) = b
                .validate()
                .expect_err(&format!("base_holes {wrong:?} must be refused"));
            assert_eq!(field, "base_holes");
            assert!(
                why.contains("slit"),
                "the refusal should list the options: {why}"
            );
        }
    }

    #[test]
    fn the_run_fits_in_the_host_call_budget() {
        // A tripwire against accidental growth, **not** a ceiling. The 256 in
        // `plugin.inspect`'s `max_host_calls` is the default for an ordinary
        // entry; an entry declaring `"job": true` gets at least 1,048,576
        // (`docs/plugins.md`, *Long jobs*), and both entries here are jobs.
        //
        // The count does not vary with the grid — that is the whole design —
        // so this is the count for *every* bin: 78 `parameters.add` (one call
        // each), 21 sketches at two calls apiece, 21 extrudes, 18
        // `config.column` (one per driven feature, and **not** optional:
        // dropping them is refused with "rule target is not configured"), and
        // the rest patterns and cuts.
        //
        // Worth noticing if it jumps, since a jump means a feature is emitting
        // per-cell work it should be patterning instead.
        let b = Bin {
            grid_x: 6,
            grid_y: 6,
            grid_z: 12,
            div_x: 4,
            div_y: 4,
            base_holes: 3,
            scoop: true,
            label_shelf: true,
            ..Bin::default()
        };
        let mut r = Recorder::default();
        let (_, calls) = bin::build(&mut r, &b).expect("builds");
        assert!(
            calls <= 220,
            "{calls} host calls, up from 220. Not a limit — a job may make a \
             million — but a jump usually means per-cell work that should have \
             been a pattern. Check that, then raise this number."
        );
    }

    #[test]
    fn the_feature_count_does_not_grow_with_the_grid() {
        // The whole design rests on this: the pattern counts are expressions,
        // so a 6x6 costs exactly what a 1x1 costs.
        let small = built(&Bin {
            grid_x: 1,
            grid_y: 1,
            ..Bin::default()
        });
        let large = built(&Bin {
            grid_x: 6,
            grid_y: 6,
            ..Bin::default()
        });
        assert_eq!(small.calls.len(), large.calls.len());
    }

    #[test]
    fn the_grid_is_an_expression_not_a_number() {
        let r = built(&Bin::default());
        let patterns = r.args_for("solid.pattern.rectangular");
        assert_eq!(patterns[0]["count1"], json!("bin_grid_x"));
        assert_eq!(patterns[0]["spacing1"], json!("pitch"));
    }

    #[test]
    fn holes_are_cut_never_drilled() {
        // solid.hole captures its sketch's points when the feature is created
        // and never sees the ones a parametric pattern adds later.
        let r = built(&Bin::default());
        assert!(!r.commands().contains(&"solid.hole"));
    }

    #[test]
    fn no_edge_or_face_picks_anywhere() {
        // A pick breaks when topology changes, and here topology changes with
        // every parameter.
        for (_, args) in &built(&Bin::default()).calls {
            for key in ["edges", "faces", "face", "edge"] {
                assert!(args.get(key).is_none(), "a pick crept into {args}");
            }
        }
    }

    #[test]
    fn every_parameter_is_documented() {
        for a in built(&Bin::default()).args_for("parameters.add") {
            let name = a["name"].as_str().unwrap();
            let comment = a["comment"].as_str().unwrap_or("");
            assert!(!comment.is_empty(), "{name} has no comment");
        }
    }

    #[test]
    fn every_toggled_feature_gets_both_rules() {
        // drive_suppression applies while its condition holds and is never
        // reverted, so a feature with only one rule would be stuck off for
        // good. Each must have exactly one rule that suppresses it and one
        // that does not.
        use std::collections::HashMap;
        let r = built(&Bin::default());
        let mut seen: HashMap<u64, Vec<bool>> = HashMap::new();
        for a in r.args_for("config.rule") {
            for rule in a["rules"].as_array().expect("rules") {
                let e = &rule["effect"];
                assert_eq!(
                    e["type"], "drive_suppression",
                    "drive_parameter does not fire on a parameter change"
                );
                seen.entry(e["feature"].as_u64().unwrap())
                    .or_default()
                    .push(e["value"].as_bool().unwrap());
            }
        }
        assert!(!seen.is_empty());
        for (feature, mut values) in seen {
            values.sort_unstable();
            assert_eq!(
                values,
                vec![false, true],
                "feature {feature} is missing a rule"
            );
        }
    }

    #[test]
    fn what_the_user_switched_off_starts_off() {
        // The rules govern later edits and do not apply themselves, so the
        // builder has to set the starting state.
        let plain = Bin {
            base_holes: 0,
            stacking_lip: 0,
            ..Bin::default()
        };
        let r = built(&plain);
        // Two calls, not one: the slit is switched off the moment it is built,
        // because every later boolean would otherwise run against a body
        // carrying four slit voids per cell. Everything else goes at the end.
        let suppressed: Vec<&serde_json::Value> = r.args_for("timeline.suppress");
        assert_eq!(suppressed.len(), 2);
        let names: Vec<&serde_json::Value> = suppressed
            .iter()
            .flat_map(|a| a["features"].as_array().expect("features"))
            .collect();
        for wanted in [
            "Bin Magnet pocket cut",
            "Bin Screw hole cut",
            "Bin Lip slab",
            "Bin Scoop",
        ] {
            assert!(
                names.iter().any(|n| *n == wanted),
                "{wanted} should start suppressed"
            );
        }
        for wanted in ["Bin Slit slot cut", "Bin Slit square cut"] {
            assert!(names.iter().any(|n| *n == wanted), "{wanted} too");
        }
    }

    #[test]
    fn exactly_one_lip_style_is_ever_live() {
        // The two styles are different shapes, not one trimmed, so each has its
        // own slab and cuts and whichever is not chosen starts suppressed.
        // "Everything on" is therefore impossible, and that is the point: the
        // old version of this test asserted nothing was suppressed, which only
        // held while there was one style.
        let suppressed = |b: &Bin| -> Vec<String> {
            built(b)
                .args_for("timeline.suppress")
                .iter()
                .flat_map(|a| a["features"].as_array().expect("features").clone())
                .map(|n| n.as_str().expect("a name").to_owned())
                .collect()
        };
        let base = Bin {
            base_holes: 3,
            scoop: true,
            label_shelf: true,
            ..Bin::default()
        };
        let stacking = suppressed(&Bin {
            stacking_lip: 1,
            ..base.clone()
        });
        let thin = suppressed(&Bin {
            stacking_lip: 2,
            ..base.clone()
        });
        let none = suppressed(&Bin {
            stacking_lip: 0,
            ..base.clone()
        });

        // With the default lip chosen, the thin one is off, and vice versa.
        assert!(stacking.iter().all(|n| n.starts_with("Bin Thin lip")));
        assert!(stacking.contains(&"Bin Thin lip slab".to_owned()));
        assert!(thin.contains(&"Bin Lip slab".to_owned()));
        assert!(!thin.contains(&"Bin Thin lip slab".to_owned()));
        // With neither, both are off.
        assert!(none.contains(&"Bin Lip slab".to_owned()));
        assert!(none.contains(&"Bin Thin lip slab".to_owned()));
        assert_eq!(none.len(), stacking.len() + thin.len());

        // And nothing else is suppressed when everything else is asked for.
        for name in stacking.iter().chain(thin.iter()) {
            assert!(
                name.to_lowercase().contains("lip"),
                "{name} is not a lip feature"
            );
        }
    }

    #[test]
    fn the_thin_lip_is_its_own_shape_not_a_trimmed_one() {
        // DIMENSIONS.md 7.2: the default lip is the foot profile (0.8/1.8/2.15,
        // reaching in 2.95) and the thin one is 0.75/1.8/1.95 reaching in 1.95.
        // Its region is shorter, so it leaves the wall higher up.
        let thin = Bin {
            stacking_lip: 2,
            ..Bin::default()
        };
        let stacking = Bin {
            stacking_lip: 1,
            ..Bin::default()
        };
        let none = Bin {
            stacking_lip: 0,
            ..Bin::default()
        };

        // Both add material over no lip, and the thin one adds much less.
        let (t, s, n) = (thin.volume(), stacking.volume(), none.volume());
        assert!(t > n, "the thin lip adds material");
        assert!(s > t, "the default lip adds more: {s} against {t}");
        // Measured on the reference bins at 1x1x6: 905.44 against 187.17, so
        // roughly a fifth. Our tip is a flat where theirs is a round, so the
        // numbers differ a little; the ratio is the part worth pinning.
        let ratio = (s - n) / (t - n);
        assert!((3.5..6.0).contains(&ratio), "ratio {ratio} is out of range");

        // Its own slab and three cuts, and they really are separate features.
        let r = built(&thin);
        let names: Vec<&str> = r
            .args_for("solid.extrude")
            .iter()
            .map(|a| a["name"].as_str().unwrap())
            .collect();
        for wanted in [
            "Bin Thin lip slab",
            "Bin Thin lip transition cut",
            "Bin Thin lip socket wall cut",
            "Bin Thin lip top chamfer cut",
        ] {
            assert!(names.contains(&wanted), "missing {wanted}");
        }

        // A wall as thick as the thin lip's reach leaves it no chamfer.
        let fat = Bin {
            stacking_lip: 2,
            wall: 2.0,
            ..Bin::default()
        };
        assert_eq!(fat.validate().expect_err("no chamfer left").0, "wall");
        // The default lip reaches in 2.95 and is fine with that wall.
        Bin {
            stacking_lip: 1,
            wall: 2.0,
            ..Bin::default()
        }
        .validate()
        .expect("the default lip has room");
        // And 3 is not a style.
        assert_eq!(
            Bin {
                stacking_lip: 3,
                ..Bin::default()
            }
            .validate()
            .expect_err("no such style")
            .0,
            "stacking_lip"
        );
    }

    #[test]
    fn a_bin_is_taller_than_its_height_units() {
        // 7n alone is 4.85 mm short, and a bin built that way will not stack.
        let b = Bin {
            grid_z: 3,
            ..Bin::default()
        };
        assert!((b.size().2 - 25.85).abs() < 1e-9);
    }

    #[test]
    fn clearance_comes_off_once_per_bin_not_per_cell() {
        let two = Bin {
            grid_x: 2,
            ..Bin::default()
        };
        assert!((two.size().0 - 83.5).abs() < 1e-9);
    }

    #[test]
    fn bad_input_is_refused_naming_the_field() {
        let narrow = Bin {
            grid_x: 1,
            div_x: 8,
            ..Bin::default()
        };
        let (field, _) = narrow.validate().expect_err("too many compartments");
        assert_eq!(field, "div_x");

        let short = Bin {
            grid_z: 1,
            ..Bin::default()
        };
        assert_eq!(short.validate().expect_err("too short").0, "grid_z");

        assert_eq!(
            check("nope", &json!({})).expect_err("unknown entry").0,
            "entry"
        );
    }

    #[test]
    fn a_baseplate_builds_and_measures() {
        let mut r = Recorder::default();
        let p = Baseplate::default();
        baseplate::build(&mut r, &p).expect("builds");
        // Measured on reference/baseplate-3x2.sc.
        assert!(
            (p.volume() - 7_684.943_883_967_3).abs() < 1e-6,
            "{}",
            p.volume()
        );
        // 42n exactly: the clearance lives entirely in the bin.
        assert_eq!(p.size(), (126.0, 84.0, 4.65));
        assert_eq!(
            r.args_for("solid.pattern.rectangular")[0]["count1"],
            json!("plate_grid_x")
        );
        for (_, args) in &r.calls {
            for key in ["edges", "faces", "face", "edge"] {
                assert!(args.get(key).is_none(), "a pick crept into {args}");
            }
        }
    }

    // ---- more than one object in one design -------------------------------
    //
    // Each object is its own action; nothing here builds two at once. What
    // these check is that the second and third actions land cleanly beside
    // what is already there. One `Recorder` is the whole design, because it
    // answers `parameters.list` from what it has been asked to add — so the
    // second build reads the first's parameters exactly as the host would, and
    // a duplicate name comes back as the error the host would give.

    /// Build a bin and then a baseplate into one design, as two actions.
    fn bin_then_plate() -> Recorder {
        let mut r = Recorder::default();
        let b = Bin::default();
        bin::build(&mut r, &b).expect("the bin builds");
        // The host evaluates expressions; this fake does not, so stand in for
        // it with the same arithmetic the test cases assert against.
        r.set_value("bin_span_x", b.size().0);
        baseplate::build(&mut r, &Baseplate::default()).expect("the baseplate builds too");
        r
    }

    #[test]
    fn a_bin_and_a_baseplate_fit_in_one_design() {
        // This used to be refused outright. It is the first thing you hit when
        // you want a bin and the plate it sits on.
        let r = bin_then_plate();
        let names = r.parameter_names();
        assert!(names.contains(&"bin_grid_x"));
        assert!(names.contains(&"plate_grid_x"));
    }

    #[test]
    fn no_parameter_is_added_twice() {
        // The host refuses a duplicate name, and `Recorder` does too, so a
        // collision would already have failed the build above. This states the
        // property directly rather than relying on that.
        let r = bin_then_plate();
        let mut names = r.parameter_names();
        let count = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), count, "a parameter name was added twice");
    }

    #[test]
    fn the_shared_grid_is_added_once_and_reused() {
        // Not a saving — the point. Both objects read the same `pitch`, so
        // changing it moves the bin and its baseplate together, and they
        // cannot drift apart into something that will not mate.
        let r = bin_then_plate();
        let added: Vec<&str> = r
            .args_for("parameters.add")
            .iter()
            .map(|a| a["name"].as_str().unwrap())
            .collect();
        assert_eq!(added.iter().filter(|n| **n == "pitch").count(), 1);
        // And the baseplate really does use it, rather than carrying its own.
        let plate_spans: Vec<&serde_json::Value> = r
            .args_for("parameters.add")
            .into_iter()
            .filter(|a| a["name"] == "plate_span_x")
            .collect();
        assert_eq!(plate_spans[0]["expression"], json!("plate_grid_x*pitch"));
    }

    #[test]
    fn the_second_object_lands_clear_of_the_first() {
        // Both actions would otherwise start at the origin and interpenetrate.
        let r = bin_then_plate();
        let x0 = |name: &str| -> f64 {
            r.args_for("parameters.add")
                .into_iter()
                .find(|a| a["name"] == name)
                .and_then(|a| a["expression"].as_str())
                .and_then(|e| e.parse::<f64>().ok())
                .unwrap_or_else(|| panic!("no literal {name}"))
        };
        assert_eq!(x0("bin_x0"), 0.0);
        // A default bin is 2x1, so 83.5 wide, plus the layout gap.
        let expected = Bin::default().size().0 + spec::LAYOUT_GAP;
        assert!(
            (x0("plate_x0") - expected).abs() < 1e-9,
            "plate_x0 is {}, expected {expected}",
            x0("plate_x0")
        );
    }

    #[test]
    fn features_bodies_and_rule_ids_are_all_distinct() {
        // Four design-wide namespaces, all of which would collide. Two bins
        // is the hard case: their feature names are otherwise identical.
        let mut r = Recorder::default();
        let b = Bin::default();
        bin::build(&mut r, &b).expect("first bin");
        r.set_value("bin_span_x", b.size().0);
        bin::build(&mut r, &b).expect("second bin");

        let mut features: Vec<&str> = r
            .args_for("solid.extrude")
            .iter()
            .map(|a| a["name"].as_str().unwrap())
            .collect();
        let n = features.len();
        features.sort_unstable();
        features.dedup();
        assert_eq!(features.len(), n, "two features share a name");

        let mut ids: Vec<&str> = r
            .args_for("config.rule")
            .iter()
            .flat_map(|a| a["rules"].as_array().unwrap())
            .map(|rule| rule["id"].as_str().unwrap())
            .collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n, "two configuration rules share an id");

        // Each bin owns its own body, and the second is numbered.
        let bodies: Vec<&str> = r
            .args_for("solid.extrude")
            .iter()
            .filter_map(|a| a["body_name"].as_str())
            .collect();
        assert_eq!(bodies, vec!["Bin", "Bin 2"]);
    }

    #[test]
    fn a_second_bin_never_touches_the_first_body() {
        // Every cut and join targets the scope's own body, so a second bin
        // cannot modify the first.
        let mut r = Recorder::default();
        let b = Bin::default();
        bin::build(&mut r, &b).expect("first bin");
        r.set_value("bin_span_x", b.size().0);
        let before = r.calls.len();
        bin::build(&mut r, &b).expect("second bin");
        for (_, args) in &r.calls[before..] {
            if let Some(targets) = args["targets"].as_array() {
                assert_eq!(targets, &vec![json!("Bin 2")], "reached into {args}");
            }
        }
    }

    // ---- the expression templates ------------------------------------------

    #[test]
    fn no_expression_template_escapes_unresolved() {
        // A brace that reached the host would be a syntax error there, but the
        // real risk is subtler: a template resolved against the wrong scope.
        // This catches the whole class at the seam.
        let mut r = Recorder::default();
        bin::build(&mut r, &Bin::default()).expect("builds");
        baseplate::build(&mut r, &Baseplate::default()).expect("builds");
        lid::build(&mut r, &Lid::default()).expect("builds");
        shelf::build(&mut r, &Shelf::default()).expect("builds");
        for s in r.strings() {
            assert!(
                !s.contains('{') && !s.contains('}'),
                "an unresolved template reached the host: {s}"
            );
        }
    }

    #[test]
    fn every_name_an_expression_uses_is_a_parameter_that_exists() {
        // The failure this catches: `{foot_cl}` for `{foot_c1}` resolves
        // happily to `bin_foot_cl`, which no parameter declares. The host
        // would refuse it, but only at build time and only for the case that
        // reaches that feature — so a toggled-off path could ship broken.
        // Checked for both kinds and for a second bin's scope.
        use std::collections::HashSet;
        for bin_count in [1, 2] {
            let mut r = Recorder::default();
            let b = Bin {
                base_holes: 2,
                stacking_lip: 1,
                scoop: true,
                label_shelf: true,
                ..Bin::default()
            };
            for _ in 0..bin_count {
                bin::build(&mut r, &b).expect("builds");
                r.set_value("bin_span_x", b.size().0);
            }
            baseplate::build(&mut r, &Baseplate::default()).expect("builds");
            lid::build(&mut r, &Lid::default()).expect("builds");
            shelf::build(
                &mut r,
                &Shelf {
                    gusset: true,
                    ..Shelf::default()
                },
            )
            .expect("builds");

            let declared: HashSet<&str> = r.parameter_names().into_iter().collect();
            // Every identifier that appears in an expression we emitted. Sketch
            // curve ids (`l1.end`) and units (`deg`) are not parameters, so the
            // check is scoped to the arguments that are expressions over them.
            for a in r.args_for("parameters.add") {
                let expr = a["expression"].as_str().unwrap();
                for word in identifiers(expr) {
                    assert!(
                        declared.contains(word.as_str()),
                        "{} uses `{word}`, which no parameter declares",
                        a["name"]
                    );
                }
            }
        }
    }

    /// Every identifier in an expression that ought to be a parameter.
    ///
    /// Skips numbers, and skips a name followed by `(` — that is a function the
    /// expression language provides, `min` or `sqrt`, not a parameter. Picking
    /// those out by shape rather than by a list means a new one does not need
    /// this test edited, and a parameter typed with a trailing `(` is not a
    /// thing that can happen.
    fn identifiers(expr: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut word = String::new();
        for c in expr.chars() {
            if c.is_ascii_alphanumeric() || c == '_' {
                word.push(c);
                continue;
            }
            let taken = std::mem::take(&mut word);
            let is_name = !taken.is_empty() && !taken.starts_with(|c: char| c.is_ascii_digit());
            if is_name && c != '(' {
                out.push(taken);
            }
        }
        if !word.is_empty() && !word.starts_with(|c: char| c.is_ascii_digit()) {
            out.push(word);
        }
        out
    }

    #[test]
    fn the_identifier_scan_tells_parameters_from_functions() {
        // The scan above is only worth having if it really separates the two.
        assert_eq!(
            identifiers("min(scoop_r, inner_top - floor_h)"),
            vec!["scoop_r", "inner_top", "floor_h"]
        );
        assert_eq!(
            identifiers("sqrt(mag_d*mag_d - slit_w*slit_w)/2"),
            vec!["mag_d", "mag_d", "slit_w", "slit_w"]
        );
        assert_eq!(identifiers("42"), Vec::<String>::new());
        assert_eq!(
            identifiers("grid_z*unit_h + 4.85"),
            vec!["grid_z", "unit_h"]
        );
    }

    #[test]
    fn the_real_knobs_are_favourites_and_the_derived_ones_are_not() {
        // Sixty-odd parameters, alphabetical, most of them saying "Do not
        // edit". Without this the ones a user actually wants are buried.
        let r = built(&Bin::default());
        let fav = |name: &str| -> bool {
            r.args_for("parameters.add")
                .into_iter()
                .find(|a| a["name"] == name)
                .map(|a| a["favorite"] == json!(true))
                .unwrap_or(false)
        };
        for knob in [
            "bin_grid_x",
            "bin_grid_y",
            "bin_grid_z",
            "bin_wall",
            "bin_x0",
        ] {
            assert!(fav(knob), "{knob} should be a favourite");
        }
        for derived in ["bin_body_h", "bin_comp_w", "bin_lip_z0", "bin_r_bot"] {
            assert!(!fav(derived), "{derived} should not be a favourite");
        }
    }

    #[test]
    fn the_volume_matches_what_the_model_measured() {
        // `scripts/sweep.py` measures this exact bin on the real kernel and
        // prints 28063.3636 for "2x1x3 div 2x1 h2 LIP". The default bin is
        // lipped, so that is the number to match — and it is the one this used
        // to get wrong, asserting the lipless 26972.19 instead.
        let b = Bin {
            grid_x: 2,
            grid_y: 1,
            grid_z: 3,
            div_x: 2,
            div_y: 1,
            ..Bin::default()
        };
        assert_eq!(b.stacking_lip, 1, "the default bin is lipped");
        assert!(
            (b.volume() - 28_063.363_632_801_556).abs() < 1e-6,
            "{}",
            b.volume()
        );

        // And with the lip off, the number this file asserted before: the two
        // differ by the lip, which is what was missing.
        let lipless = Bin {
            stacking_lip: 0,
            ..b.clone()
        };
        assert!(
            (lipless.volume() - 26_972.188_753_106_95).abs() < 1e-6,
            "{}",
            lipless.volume()
        );
    }

    // ---- drawer-fit sizing --------------------------------------------------

    #[test]
    fn a_drawer_fills_with_whole_cells_and_reports_the_slack() {
        // A baseplate is 42n EXACTLY, so there is no part cell: take the
        // largest whole number that fits and say what is left over.
        for (fit_x, fit_y, gx, gy) in [
            (300.0, 220.0, 7, 5), // 7*42=294, 5*42=210
            (42.0, 42.0, 1, 1),   // exactly one cell, nothing spare
            (83.9, 84.1, 1, 2),   // just under and just over two cells
        ] {
            let p = Baseplate::from_json(&json!({"fit_x": fit_x, "fit_y": fit_y}));
            p.validate().expect("a legal drawer");
            assert_eq!((p.grid_x, p.grid_y), (gx, gy), "{fit_x}x{fit_y}");
            let (mx, my) = p.margin();
            assert!(
                (mx - (fit_x - gx as f64 * spec::PITCH)).abs() < 1e-9
                    && (my - (fit_y - gy as f64 * spec::PITCH)).abs() < 1e-9,
                "{fit_x}x{fit_y} left {mx}x{my}"
            );
            assert!(
                (0.0..spec::PITCH).contains(&mx),
                "slack must be under one cell"
            );
        }
    }

    #[test]
    fn a_drawer_measurement_beats_a_cell_count() {
        // Someone who measured a drawer has said what they actually care
        // about, so the cell count gives way rather than the two fighting.
        let p = Baseplate::from_json(&json!({"grid_x": 9, "grid_y": 9, "fit_x": 300.0}));
        assert_eq!(p.grid_x, 7, "the drawer wins along X");
        assert_eq!(p.grid_y, 9, "and leaves Y alone, since no drawer was given");
    }

    #[test]
    fn sizing_by_cells_is_untouched_and_has_no_drawer() {
        let p = Baseplate::from_json(&json!({"grid_x": 4, "grid_y": 3}));
        assert_eq!((p.grid_x, p.grid_y), (4, 3));
        assert_eq!(p.margin(), (0.0, 0.0), "no drawer, so no slack to report");
        // And the default is still the default.
        assert_eq!(Baseplate::from_json(&json!({})), Baseplate::default());
    }

    #[test]
    fn a_drawer_too_small_for_one_cell_is_refused_by_naming_the_drawer() {
        // Not by naming grid_x, which is where the error would otherwise
        // surface: floor(30/42) is 0, and "at least 1 grid unit" tells someone
        // who typed a drawer size nothing about what they did wrong.
        let (field, why) = Baseplate::from_json(&json!({"fit_x": 30.0}))
            .validate()
            .expect_err("30 mm holds no cell");
        assert_eq!(field, "fit_x");
        assert!(why.contains("42"), "{why}");
        let (field, _) = Baseplate::from_json(&json!({"fit_y": -5.0}))
            .validate()
            .expect_err("a negative drawer");
        assert_eq!(field, "fit_y");
    }

    #[test]
    fn a_fitted_plate_builds_exactly_what_the_same_grid_builds() {
        // Drawer-fit seeds the grid and then gets out of the way: nothing in
        // the design reads it, so a fitted plate and a counted one must be the
        // same object feature for feature.
        let fitted = Baseplate::from_json(&json!({"fit_x": 300.0, "fit_y": 220.0}));
        let counted = Baseplate::from_json(&json!({"grid_x": 7, "grid_y": 5}));
        assert_eq!(
            (fitted.grid_x, fitted.grid_y),
            (counted.grid_x, counted.grid_y)
        );
        assert!((fitted.volume() - counted.volume()).abs() < 1e-9);
        let mut a = Recorder::default();
        baseplate::build(&mut a, &fitted).expect("builds");
        let mut b = Recorder::default();
        baseplate::build(&mut b, &counted).expect("builds");
        assert_eq!(a.calls.len(), b.calls.len());
        assert_eq!(a.parameter_names(), b.parameter_names());
        assert!(
            !a.parameter_names().iter().any(|n| n.contains("fit")),
            "the drawer must not leak into the design as a parameter"
        );
    }

    // ---- the lid -----------------------------------------------------------

    fn lid_built(l: &Lid) -> Recorder {
        let mut r = Recorder::default();
        lid::build(&mut r, l).expect("builds");
        r
    }

    #[test]
    fn a_default_lid_builds_one_body_with_no_pattern() {
        let r = lid_built(&Lid::default());
        // Nine extrudes: three for the plug, the plate, the hollow, the socket
        // slab and its three cuts.
        assert_eq!(r.args_for("solid.extrude").len(), 9);
        // And NO pattern. Both of a lid's profiles run once round the
        // perimeter, which the reference meshes measured rather than assumed:
        // the stacking feature adds 1045.8 mm3 to a 1x1 but only 2236.6 to a
        // 1x2, and nothing patterned per cell scales like that.
        assert!(!r.commands().contains(&"solid.pattern.rectangular"));
        assert!(!r.commands().contains(&"sketch.pattern.rectangular"));
        // The grid is still shared, so a lid and its bin cannot disagree.
        assert!(r.parameter_names().contains(&"pitch"));
    }

    #[test]
    fn a_lids_feature_count_does_not_grow_with_the_grid() {
        let small = lid_built(&Lid {
            grid_x: 1,
            grid_y: 1,
            ..Lid::default()
        });
        let large = lid_built(&Lid {
            grid_x: 6,
            grid_y: 6,
            ..Lid::default()
        });
        assert_eq!(small.calls.len(), large.calls.len());
    }

    #[test]
    fn a_lid_takes_no_edge_or_face_picks() {
        for (_, args) in &lid_built(&Lid::default()).calls {
            for key in ["edges", "faces", "face", "edge"] {
                assert!(args.get(key).is_none(), "a pick crept into {args}");
            }
        }
    }

    #[test]
    fn every_socket_feature_gets_both_rules() {
        // Same trap as the bin's lip: `drive_suppression` is never reverted, so
        // one rule would leave the socket off for good. All four socket
        // features need a pair, and each pair needs a column as well as a row.
        use std::collections::HashMap;
        let r = lid_built(&Lid::default());
        let mut seen: HashMap<u64, Vec<bool>> = HashMap::new();
        for a in r.args_for("config.rule") {
            for rule in a["rules"].as_array().expect("rules") {
                let e = &rule["effect"];
                assert_eq!(e["type"], "drive_suppression");
                seen.entry(e["feature"].as_u64().unwrap())
                    .or_default()
                    .push(e["value"].as_bool().unwrap());
            }
        }
        assert_eq!(seen.len(), 4, "the slab and its three cuts");
        for (feature, mut values) in seen {
            values.sort_unstable();
            assert_eq!(values, vec![false, true], "feature {feature}");
        }
        assert_eq!(r.args_for("config.column").len(), 4);
    }

    #[test]
    fn a_flat_lid_starts_with_its_socket_already_off() {
        let flat = lid_built(&Lid {
            style: 0,
            ..Lid::default()
        });
        let off: Vec<&str> = flat
            .args_for("timeline.suppress")
            .iter()
            .flat_map(|a| a["features"].as_array().expect("features").iter())
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(off.len(), 4, "the slab and its three cuts, {off:?}");
        assert!(off.iter().all(|f| f.starts_with("Lid ")), "{off:?}");
        // The stacking lid leaves them all live.
        assert!(lid_built(&Lid::default())
            .args_for("timeline.suppress")
            .is_empty());
    }

    #[test]
    fn a_lids_two_styles_differ_by_exactly_the_socket() {
        // The reference meshes say the stacking feature is purely additive: a
        // flat lid's distinct Z levels are exactly a stackable one's lowest
        // twelve. So the arithmetic must agree — the difference is the socket
        // and nothing else, with the plug and plate identical.
        let flat = Lid {
            style: 0,
            ..Lid::default()
        };
        let stacking = Lid::default();
        let (bx, by, _) = flat.size();
        let socket = volume::lid_socket(bx, by);
        assert!(
            (stacking.volume() - flat.volume() - socket).abs() < 1e-9,
            "{} - {} is not the socket {socket}",
            stacking.volume(),
            flat.volume()
        );
        assert!((stacking.height() - flat.height() - spec::lid_socket_h()).abs() < 1e-12);
    }

    #[test]
    fn a_lid_is_sized_like_a_bin_and_seats_like_a_baseplate() {
        // Outer size: 42n less the clearance ONCE, not per cell. The reference
        // meshes measure 41.500 and 83.500, which is the rule section 1
        // measured for bins.
        let (x1, y1, _) = Lid {
            grid_x: 1,
            grid_y: 1,
            ..Lid::default()
        }
        .size();
        assert!((x1 - 41.5).abs() < 1e-12, "{x1}");
        assert!((y1 - 41.5).abs() < 1e-12);
        let (x2, _, _) = Lid {
            grid_x: 2,
            grid_y: 1,
            ..Lid::default()
        }
        .size();
        assert!((x2 - 83.5).abs() < 1e-12, "{x2}");

        // The plug is the foot with its flare shortened by the fit: at the
        // measured 0.25 that is 0.8 / 1.8 / 1.90, totalling 4.50 against the
        // foot's 4.75 — which is what the reference lid measures.
        let l = Lid::default();
        assert!((l.plug_h() - 4.5).abs() < 1e-12, "{}", l.plug_h());
        assert!((spec::foot_h() - l.plug_h() - l.fit).abs() < 1e-12);

        // The socket is the baseplate's pocket less the land that keeps the
        // rim off a knife edge, so a bin stands STACK_GAP + LIP_LAND proud of a
        // lid where it stands STACK_GAP proud of a plate.
        assert!((spec::foot_h() - spec::plate_h() - spec::STACK_GAP).abs() < 1e-12);
        assert!(
            (spec::foot_h() - spec::lid_socket_h() - spec::STACK_GAP - spec::LIP_LAND).abs()
                < 1e-12
        );
    }

    #[test]
    fn a_lid_refuses_what_it_cannot_build() {
        // A fit as large as the foot's flare would leave no flare at all.
        for fit in [spec::FOOT_C2, 3.0] {
            let l = Lid {
                fit,
                ..Lid::default()
            };
            assert_eq!(
                l.validate().unwrap_err().0,
                "fit",
                "fit {fit} must be refused"
            );
        }
        // A rim thick enough to close the hollow.
        let fat = Lid {
            grid_x: 1,
            grid_y: 1,
            rim: 5.0,
            ..Lid::default()
        };
        // 41.5 across, so two 5 mm rims still leave room: this one is legal.
        assert!(fat.validate().is_ok());
        // An unknown style name is refused by name, not silently defaulted.
        let wrong = Lid::from_json(&json!({"style": "flattop"}));
        let (field, why) = wrong.validate().expect_err("refused");
        assert_eq!(field, "style");
        assert!(why.contains("stacking"), "{why}");
        // And both names resolve to the same lid as their numbers.
        for (i, name) in params::LID_STYLE.iter().enumerate() {
            assert_eq!(
                Lid::from_json(&json!({ "style": name })),
                Lid::from_json(&json!({ "style": i }))
            );
        }
    }

    #[test]
    fn a_lid_lands_clear_of_what_is_already_there() {
        // Three actions all starting at the origin would interpenetrate.
        let mut r = Recorder::default();
        r.set_value("bin_x0", 0.0);
        r.set_value("bin_span_x", 83.5);
        lid::build(&mut r, &Lid::default()).expect("builds");
        let x0 = r
            .args_for("parameters.add")
            .into_iter()
            .find(|a| a["name"] == "lid_x0")
            .and_then(|a| a["expression"].as_str())
            .and_then(|e| e.parse::<f64>().ok())
            .expect("the lid declares a literal origin");
        assert!(
            (x0 - (83.5 + spec::LAYOUT_GAP)).abs() < 1e-9,
            "lid_x0 is {x0}"
        );
    }

    // ---- progress and cancellation ----------------------------------------

    #[test]
    fn both_builders_report_progress_that_only_goes_forwards() {
        // The time is spent inside the host calls — a 6x6x6 bin is about half a
        // minute of kernel work — so without this the user watches nothing
        // happen. A fraction that went backwards would be worse than none.
        let mut bin_r = Recorder::default();
        bin::build(&mut bin_r, &Bin::default()).expect("builds");
        let mut plate_r = Recorder::default();
        baseplate::build(&mut plate_r, &Baseplate::default()).expect("builds");
        let mut lid_r = Recorder::default();
        lid::build(&mut lid_r, &Lid::default()).expect("builds");
        let mut shelf_r = Recorder::default();
        shelf::build(&mut shelf_r, &Shelf::default()).expect("builds");

        for (what, r) in [
            ("bin", &bin_r),
            ("baseplate", &plate_r),
            ("lid", &lid_r),
            ("shelf", &shelf_r),
        ] {
            assert!(r.stages.len() >= 4, "{what} reports only {:?}", r.stages);
            let first = r.stages.first().expect("a first stage");
            let last = r.stages.last().expect("a last stage");
            assert_eq!(first.0, 0.0, "{what} should start at 0");
            assert_eq!(last.0, 1.0, "{what} should finish at 1");
            for pair in r.stages.windows(2) {
                assert!(
                    pair[1].0 > pair[0].0,
                    "{what} went backwards: {:?} then {:?}",
                    pair[0],
                    pair[1]
                );
            }
            for (fraction, message) in &r.stages {
                assert!((0.0..=1.0).contains(fraction), "{what}: {fraction}");
                assert!(!message.is_empty(), "{what} has a nameless stage");
                // The message goes in front of the user, so it reads as a
                // phrase rather than an identifier.
                assert!(
                    !message.contains('_'),
                    "{what}: `{message}` reads like a parameter name"
                );
            }
        }
    }

    #[test]
    fn progress_does_not_depend_on_the_options() {
        // Suppressed geometry is still built and then switched off, so the
        // stages are the same either way. If that ever stops being true, the
        // fractions have to stop being constants.
        let bare = Bin {
            base_holes: 0,
            stacking_lip: 0,
            scoop: false,
            label_shelf: false,
            ..Bin::default()
        };
        let full = Bin {
            base_holes: 2,
            stacking_lip: 1,
            scoop: true,
            label_shelf: true,
            ..Bin::default()
        };
        let stages = |b: &Bin| {
            let mut r = Recorder::default();
            bin::build(&mut r, b).expect("builds");
            r.stages
        };
        assert_eq!(stages(&bare), stages(&full));
    }

    #[test]
    fn cancelling_stops_the_build_without_finishing_it() {
        // A 6x6x6 bin is half a minute of kernel work, so the user needs a way
        // out. `control.cancelled` is checked between stages, which is the only
        // point at which the guest is running rather than blocked in the host.
        let mut r = Recorder::cancelling_after(3);
        match bin::build(&mut r, &Bin::default()) {
            Err(BuildError::Cancelled) => {}
            other => panic!("should have stopped: {other:?}"),
        }
        assert_eq!(r.stages.len(), 3, "it kept going past the cancel");
        // And it stopped early rather than doing the work and then reporting.
        let mut whole = Recorder::default();
        bin::build(&mut whole, &Bin::default()).expect("builds");
        assert!(
            r.calls.len() < whole.calls.len(),
            "cancelling saved nothing: {} calls against {}",
            r.calls.len(),
            whole.calls.len()
        );
    }

    #[test]
    fn a_runner_need_not_care_about_progress() {
        // `progress` and `cancelled` have default implementations, so a Runner
        // written before they existed still compiles and behaves.
        struct Bare(Recorder);
        impl Runner for Bare {
            fn run(
                &mut self,
                command: &str,
                args: serde_json::Value,
            ) -> Result<serde_json::Value, String> {
                self.0.run(command, args)
            }
        }
        let mut bare = Bare(Recorder::default());
        bin::build(&mut bare, &Bin::default()).expect("builds without progress");
    }

    #[test]
    fn the_printable_slit_is_the_shape_solidcraft_bridge_builds() {
        // Its geometry is measured, not transcribed: the written sources give
        // only the 0.2 mm layer height. SolidCraft builds the same thing in
        // `solid.hole`'s `bridge`, so that was sliced and read off —
        // spec/DIMENSIONS.md 4a. The volume this predicts matched the kernel
        // to 5e-11 on a 2x1x3, which is in the cross-check table above.
        let slit = Bin {
            base_holes: 3,
            ..Bin::default()
        };
        slit.validate().expect("the stock sizes are fine");

        let r = built(&slit);
        // Two more cuts, both extrude-cuts over a patterned sketch: a
        // `solid.hole` would not follow the pattern.
        let names: Vec<&str> = r
            .args_for("solid.extrude")
            .iter()
            .map(|a| a["name"].as_str().unwrap())
            .collect();
        assert!(names.contains(&"Bin Slit slot cut"));
        assert!(names.contains(&"Bin Slit square cut"));
        assert!(!r.commands().contains(&"solid.hole"));

        // The slot's ends are arcs of the pocket wall, so the sketch has arcs
        // in it, and the whole mixed profile is patterned as one.
        assert!(r.commands().contains(&"sketch.arc.center_point"));
        let patterns = r.args_for("sketch.pattern.rectangular");
        let slot_pattern = patterns
            .iter()
            .find(|a| {
                a["entities"].as_array().is_some_and(|e| {
                    e.iter()
                        .any(|x| x.as_str().is_some_and(|s| s.starts_with('a')))
                })
            })
            .expect("the slot's pattern carries its arcs");
        // Four holes per cell, four curves each.
        assert_eq!(slot_pattern["entities"].as_array().unwrap().len(), 16);
        assert_eq!(slot_pattern["count"], json!("bin_grid_x"));
    }

    #[test]
    fn a_slit_that_will_not_fit_is_refused() {
        // Two checks the dialog's own ranges cannot make, because each needs
        // more than one field.
        let narrow = Bin {
            base_holes: 3,
            magnet_d: 3.0,
            ..Bin::default()
        };
        let (field, why) = narrow.validate().expect_err("no arc to follow");
        assert_eq!(field, "magnet_d");
        assert!(why.contains("too narrow"), "{why}");

        // It does not bite without the slit asked for.
        Bin {
            base_holes: 2,
            ..narrow.clone()
        }
        .validate()
        .expect("fine without the slit");

        // And 4 is still not a value.
        assert_eq!(
            Bin {
                base_holes: 4,
                ..Bin::default()
            }
            .validate()
            .expect_err("no such option")
            .0,
            "base_holes"
        );
    }

    #[test]
    fn the_slit_always_fits_under_the_screw_hole() {
        // Why `validate` has no check for it. The deepest pocket allowed is
        // just under the foot, and the two bridging layers on top of that are
        // still inside the screw hole, so the case cannot arise. If a constant
        // moves, this fails rather than a bin shipping with a slit cut into
        // open air.
        let deepest = spec::foot_h();
        let needed = deepest + 2.0 * spec::default::SLIT;
        assert!(
            needed < spec::default::SCREW_DEPTH,
            "the slit no longer fits: {needed} against a {} mm screw hole",
            spec::default::SCREW_DEPTH
        );
        // And the deepest pocket really is refused at the foot, which is the
        // other half of the argument.
        assert_eq!(
            Bin {
                base_holes: 3,
                magnet_depth: deepest,
                ..Bin::default()
            }
            .validate()
            .expect_err("as deep as the foot")
            .0,
            "magnet_depth"
        );
    }

    #[test]
    fn a_scoop_and_a_shelf_that_would_meet_are_refused() {
        // Both are swept across the compartment from opposite walls, so in a
        // shallow compartment they overlap — and the overlap is material
        // `volume()` would count twice. Refusing is the honest answer until
        // there is a real clamp; `scripts/sweep.py` refuses the same case.
        let crowded = Bin {
            grid_x: 2,
            grid_y: 1,
            grid_z: 6,
            div_y: 3,
            scoop: true,
            label_shelf: true,
            ..Bin::default()
        };
        let (field, why) = crowded.validate().expect_err("they would meet");
        assert_eq!(field, "div_y");
        assert!(why.contains("would meet"), "{why}");

        // Either one alone is fine in the same compartment, which is what makes
        // this a collision check and not a size check.
        for only in [
            Bin {
                label_shelf: false,
                ..crowded.clone()
            },
            Bin {
                scoop: false,
                ..crowded.clone()
            },
        ] {
            only.validate().expect("one of them alone fits");
        }

        // And the case the test suite actually builds is nowhere near it.
        Bin {
            grid_x: 3,
            grid_y: 2,
            grid_z: 6,
            div_x: 2,
            div_y: 2,
            scoop: true,
            label_shelf: true,
            ..Bin::default()
        }
        .validate()
        .expect("the `everything` case still builds");
    }

    #[test]
    fn the_arithmetic_matches_what_the_kernel_measured_for_every_case() {
        // The cross-check the test cases were missing. Each number on the right
        // is `expect.model.total.volume_mm3` from gridfinity/tests/<name>.json,
        // measured by SMLib on the real model; the left side is this crate's
        // arithmetic, which reads no model at all. They agree only if both are
        // right, which is the whole reason the arithmetic exists.
        //
        // Keep these in step with the JSON. A case added there and not here is
        // a case whose reply nobody checks.
        let bins: &[(&str, Bin, f64)] = &[
            (
                "big-grid",
                Bin {
                    grid_x: 6,
                    grid_y: 6,
                    grid_z: 6,
                    base_holes: 2,
                    stacking_lip: 1,
                    ..Bin::default()
                },
                428_004.368_903_873,
            ),
            (
                "compartments",
                Bin {
                    grid_x: 2,
                    grid_y: 1,
                    grid_z: 3,
                    div_x: 2,
                    div_y: 1,
                    base_holes: 2,
                    ..Bin::default()
                },
                28_063.363_632_802,
            ),
            ("default", Bin::default(), 27_502.462_267_442),
            (
                "everything",
                Bin {
                    grid_x: 3,
                    grid_y: 2,
                    grid_z: 6,
                    div_x: 2,
                    div_y: 2,
                    base_holes: 2,
                    stacking_lip: 1,
                    scoop: true,
                    label_shelf: true,
                    ..Bin::default()
                },
                136_235.972_458_905,
            ),
            (
                "magnets-only",
                Bin {
                    grid_x: 3,
                    grid_y: 2,
                    grid_z: 6,
                    div_x: 2,
                    div_y: 2,
                    base_holes: 1,
                    ..Bin::default()
                },
                92_885.881_104_372,
            ),
            (
                "no-holes",
                Bin {
                    grid_x: 1,
                    grid_y: 1,
                    grid_z: 2,
                    base_holes: 0,
                    ..Bin::default()
                },
                13_840.133_038_538,
            ),
            (
                "no-lip",
                Bin {
                    grid_x: 2,
                    grid_y: 1,
                    grid_z: 3,
                    base_holes: 2,
                    stacking_lip: 0,
                    ..Bin::default()
                },
                26_032.367_354_26,
            ),
            (
                "slit",
                Bin {
                    grid_x: 2,
                    grid_y: 1,
                    grid_z: 3,
                    base_holes: 3,
                    ..Bin::default()
                },
                27_480.250_837_435,
            ),
            (
                "thin-lip",
                Bin {
                    grid_x: 2,
                    grid_y: 1,
                    grid_z: 3,
                    stacking_lip: 2,
                    ..Bin::default()
                },
                26_347.141_160_394,
            ),
            (
                "thin-lip-tall",
                Bin {
                    grid_x: 1,
                    grid_y: 1,
                    grid_z: 6,
                    base_holes: 0,
                    stacking_lip: 2,
                    ..Bin::default()
                },
                18_262.035_214_848,
            ),
        ];
        let plates: &[(&str, Baseplate, f64)] = &[
            (
                "plate-1x1",
                Baseplate {
                    grid_x: 1,
                    grid_y: 1,
                    ..Baseplate::default()
                },
                1_227.602_725_184,
            ),
            (
                "plate-5x4",
                Baseplate {
                    grid_x: 5,
                    grid_y: 4,
                    ..Baseplate::default()
                },
                25_765.499_128_56,
            ),
            ("plate-default", Baseplate::default(), 7_684.943_883_967),
        ];

        // The shelf: the deck is a baseplate, so only the back plate and the
        // ribs are new arithmetic.
        let shelves: &[(&str, Shelf, f64)] = &[
            ("shelf-default", Shelf::default(), 41_439.821_553_510_95),
            (
                "shelf-braced",
                Shelf {
                    gusset: true,
                    ..Shelf::default()
                },
                44_367.821_553_510_95,
            ),
            (
                "shelf-no-mount",
                Shelf {
                    mount: false,
                    ..Shelf::default()
                },
                43_484.474_188_697_044,
            ),
            (
                "shelf-1x1",
                Shelf {
                    grid_x: 1,
                    grid_y: 1,
                    ..Shelf::default()
                },
                13_429.921_407_590_688,
            ),
            (
                "shelf-4x2-braced",
                Shelf {
                    grid_x: 4,
                    grid_y: 2,
                    gusset: true,
                    ..Shelf::default()
                },
                74_861.807_712_294_22,
            ),
        ];

        // The JSON compares at 1e-9 relative. Match that here rather than
        // inventing a looser bound: the measured values are only written to
        // twelve significant figures, which is what sets the floor.
        for (name, b, measured) in bins {
            let got = b.volume();
            let rel = (got - measured).abs() / measured;
            assert!(
                rel < 1e-9,
                "{name}: arithmetic {got}, kernel {measured} ({rel:.2e})"
            );
        }
        for (name, p, measured) in plates {
            let got = p.volume();
            let rel = (got - measured).abs() / measured;
            assert!(
                rel < 1e-9,
                "{name}: arithmetic {got}, kernel {measured} ({rel:.2e})"
            );
        }
        for (name, s, measured) in shelves {
            let got = s.volume();
            let rel = (got - measured).abs() / measured;
            assert!(
                rel < 1e-9,
                "{name}: arithmetic {got}, kernel {measured} ({rel:.2e})"
            );
        }
    }

    // ---- the shelf ---------------------------------------------------------

    fn shelf_built(s: &Shelf) -> Recorder {
        let mut r = Recorder::default();
        shelf::build(&mut r, s).expect("builds");
        r
    }

    #[test]
    fn a_default_shelf_builds_one_body() {
        let r = shelf_built(&Shelf::default());
        let cmds = r.commands();
        // Two patterns: the deck's pockets, and the brace's ribs.
        assert_eq!(
            cmds.iter()
                .filter(|c| **c == "solid.pattern.rectangular")
                .count(),
            2
        );
        // One feature starts the body; every other one joins or cuts it, and
        // targets its own body by name, so a shelf cannot reach into the bin
        // standing next to it.
        let extrudes = r.args_for("solid.extrude");
        let new: Vec<&&Value> = extrudes
            .iter()
            .filter(|a| a["operation"] == json!("new"))
            .collect();
        assert_eq!(new.len(), 1, "exactly one feature starts the body");
        assert_eq!(new[0]["body_name"], json!("Shelf"));
        for a in &extrudes {
            if a["operation"] != json!("new") {
                assert_eq!(a["targets"], json!(["Shelf"]), "reached outside: {a}");
            }
        }

        let names = r.parameter_names();
        for wanted in [
            "shelf_grid_x",
            "shelf_back",
            "shelf_back_h",
            "shelf_deck_z",
            "shelf_deck_h",
            "shelf_span_x",
            "shelf_gusset_n",
            "shelf_gusset_px",
        ] {
            assert!(names.contains(&wanted), "missing parameter {wanted}");
        }
        // The grid is shared, so a bin and the shelf it sits on cannot
        // disagree about the pitch.
        assert!(names.contains(&"pitch"), "the shelf should reuse the grid");
    }

    #[test]
    fn a_shelfs_feature_count_does_not_grow_with_the_grid() {
        // The premise of the whole project, for the third part family: the
        // pockets and the ribs are patterns whose counts are expressions.
        let small = shelf_built(&Shelf::default());
        let large = shelf_built(&Shelf {
            grid_x: 6,
            grid_y: 4,
            ..Shelf::default()
        });
        assert_eq!(small.calls.len(), large.calls.len());
        // And the counts really are expressions rather than numbers.
        let counts: Vec<&Value> = large
            .args_for("solid.pattern.rectangular")
            .into_iter()
            .map(|a| &a["count1"])
            .collect();
        assert_eq!(
            counts,
            vec![&json!("shelf_grid_x"), &json!("shelf_gusset_n")]
        );
    }

    #[test]
    fn a_shelf_takes_no_edge_or_face_picks() {
        for (_, args) in &shelf_built(&Shelf::default()).calls {
            for key in ["edges", "faces", "face", "edge"] {
                assert!(args.get(key).is_none(), "a pick crept into {args}");
            }
        }
    }

    #[test]
    fn the_ledge_is_a_plain_strip() {
        // `volume::shelf_ledge` claims the deck's rounded corners drop out of
        // the difference between a slab and a deeper one. Check it against the
        // difference itself rather than trusting the algebra.
        for (span_x, deck_y, set) in [
            (42.0, 42.0, 3.75),
            (210.0, 84.0, 3.75),
            (126.0, 42.0, 0.0),
            (84.0, 336.0, 11.1),
        ] {
            let difference =
                volume::plate_slab(span_x, deck_y + set) - volume::plate_slab(span_x, deck_y);
            let strip = volume::shelf_ledge(span_x, set);
            assert!(
                (difference - strip).abs() < 1e-9,
                "{span_x}x{deck_y}+{set}: difference {difference}, strip {strip}"
            );
        }
    }

    #[test]
    fn a_thick_enough_plate_needs_no_ledge() {
        // The ledge exists because the clip stands out of a 5.4 plate. A plate
        // that swallows the clip needs none, and the figure must not go
        // negative and quietly eat a cell.
        let thin = Shelf {
            back: 5.4,
            ..Shelf::default()
        };
        assert!(
            (thin.deck_set() - 4.25).abs() < 1e-9,
            "a 5.4 plate and a 5 mm board leave 3.75 proud, plus 0.5 of gap: {}",
            thin.deck_set()
        );
        // 9.15 is where the clip comes flush (14.15 - 5 board). Flush is not
        // yet clear: the bin's rear face stands where the plate's front face
        // is, so the gap is still owed. The ledge only reaches 0 once the
        // clip is recessed by the whole gap, at 9.65.
        let flush = Shelf {
            back: 9.15,
            ..Shelf::default()
        };
        assert!(
            (flush.deck_set() - 0.5).abs() < 1e-9,
            "a flush clip still owes the gap: {}",
            flush.deck_set()
        );
        for back in [9.65, 12.0, 20.0] {
            let thick = Shelf {
                back,
                ..Shelf::default()
            };
            assert_eq!(
                thick.deck_set(),
                0.0,
                "a {back} plate recesses the clip past the gap, so no ledge"
            );
        }
    }

    #[test]
    fn the_deck_is_a_baseplate() {
        // Not a resemblance — the same arithmetic. A bin seats on a shelf
        // exactly as it seats on a plate, which is the whole reason the shelf
        // is cheap to build: no dimension in it is a new specification value.
        //
        // Since 0.6.1 the deck also carries a plain ledge at the back, to hold
        // a bin clear of a seated clip. Take it off and what is left must
        // still be a baseplate to the bit — the ledge is added material, not a
        // change to the grid.
        for (gx, gy) in [(1, 1), (3, 1), (5, 2)] {
            let s = Shelf {
                grid_x: gx,
                grid_y: gy,
                ..Shelf::default()
            };
            let (span_x, _, height) = s.size();
            let deck = s.volume() - volume::shelf_back(span_x, s.back, height)
                + s.seats() as f64 * volume::shelf_seat(s.back)
                - volume::shelf_ledge(span_x, s.deck_set());
            let plate = Baseplate {
                grid_x: gx,
                grid_y: gy,
                ..Baseplate::default()
            }
            .volume();
            assert!(
                (deck - plate).abs() < 1e-9,
                "{gx}x{gy}: deck {deck}, plate {plate}"
            );
        }
    }

    #[test]
    fn the_shelf_is_three_pieces_that_never_overlap() {
        // `Shelf::volume` adds the deck, the back plate and the ribs with
        // nothing subtracted, which is only right if no two of them share
        // space. They meet across faces instead: the plate is behind the deck,
        // the ribs are under it. Stated here because the arithmetic silently
        // depends on it.
        let cases = [
            Shelf {
                gusset: true,
                ..Shelf::default()
            },
            Shelf {
                grid_x: 1,
                grid_y: 2,
                gusset: true,
                gusset_leg: 12.0,
                back_below: 12.0,
                ..Shelf::default()
            },
        ];
        for s in cases {
            let deck_z = s.back_below;
            let boxes = [
                // (y0, y1, z0, z1)
                (
                    "deck",
                    s.back,
                    s.back + s.deck_y(),
                    deck_z,
                    deck_z + spec::plate_h(),
                ),
                ("plate", 0.0, s.back, 0.0, s.size().2),
                (
                    "ribs",
                    s.back,
                    s.back + s.gusset_leg,
                    deck_z - s.gusset_leg,
                    deck_z,
                ),
            ];
            for (i, a) in boxes.iter().enumerate() {
                for b in &boxes[i + 1..] {
                    let apart_y = a.2 <= b.1 || b.2 <= a.1;
                    let apart_z = a.4 <= b.3 || b.4 <= a.3;
                    assert!(
                        apart_y || apart_z,
                        "{} and {} share space in {s:?}",
                        a.0,
                        b.0
                    );
                }
            }
            // And the ribs land on the plate rather than hanging in air below
            // it, which is what `validate` is there to guarantee.
            assert!(s.gusset_leg <= s.back_below);
        }
    }

    #[test]
    fn every_brace_feature_gets_both_rules() {
        // A toggle over a patterned feature needs TWO pairs: suppressing the
        // rib alone would leave the pattern with nothing to copy. And a pair
        // rather than a rule, because `drive_suppression` is never reverted.
        use std::collections::HashMap;
        let r = shelf_built(&Shelf {
            gusset: true,
            ..Shelf::default()
        });
        let mut seen: HashMap<u64, Vec<bool>> = HashMap::new();
        for a in r.args_for("config.rule") {
            for rule in a["rules"].as_array().expect("rules") {
                let e = &rule["effect"];
                assert_eq!(e["type"], "drive_suppression");
                seen.entry(e["feature"].as_u64().unwrap())
                    .or_default()
                    .push(e["value"].as_bool().unwrap());
            }
        }
        // Four features are driven: the rib, its pattern, and the two seat
        // cuts. Every one of them needs a pair.
        assert_eq!(seen.len(), 4, "the rib, its pattern and the two seat cuts");
        for (feature, mut values) in seen {
            values.sort_unstable();
            assert_eq!(values, vec![false, true], "feature {feature}");
        }
        // A rule is refused without a column as well as a row.
        let columns: Vec<&Value> = r
            .args_for("config.column")
            .into_iter()
            .map(|a| &a["feature"])
            .collect();
        assert_eq!(
            columns,
            vec![
                &json!("Shelf Gusset"),
                &json!("Shelf Gusset grid"),
                &json!("Shelf Clip recess cut"),
                &json!("Shelf Clip slot cut")
            ]
        );
        assert_eq!(r.args_for("config.row").len(), 1);
    }

    #[test]
    fn an_unbraced_shelf_starts_with_its_ribs_off() {
        // The rules govern later edits; they do not apply themselves. So the
        // ribs are built — a rule cannot drive a feature that was never
        // created — and then switched off.
        assert!(!Shelf::default().gusset, "the default shelf is unbraced");
        let plain = shelf_built(&Shelf::default());
        let off: Vec<&str> = plain
            .args_for("timeline.suppress")
            .iter()
            .flat_map(|a| a["features"].as_array().expect("features").iter())
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(off, vec!["Shelf Gusset", "Shelf Gusset grid"]);
        // Asked for, it is left live.
        assert!(shelf_built(&Shelf {
            gusset: true,
            ..Shelf::default()
        })
        .args_for("timeline.suppress")
        .is_empty());
    }

    #[test]
    fn the_brace_reaches_the_middle_of_the_last_row() {
        // Stuart's rule, 2026-12-01: one row deep, a short rib; four rows
        // deep, a long one. The middle of the last row is where it stops.
        for (grid_y, want) in [(1, 25.25), (2, 67.25), (3, 109.25), (4, 151.25)] {
            let s = Shelf {
                grid_y,
                gusset: true,
                ..Shelf::default()
            };
            let reach = s.gusset_reach();
            assert!(
                (reach - want).abs() < 1e-9,
                "{grid_y} deep: rib reaches {reach}, wanted {want}"
            );
            // Inside the deck it holds up, landing on plate, ramp fitting
            // inside the reach.
            assert!(
                reach <= s.deck_set() + s.deck_y(),
                "{grid_y}: past the deck"
            );
            assert!(
                s.gusset_leg_at() <= s.back_below_at(),
                "{grid_y}: nothing to land on"
            );
            assert!(
                s.gusset_leg_at() <= reach,
                "{grid_y}: the ramp does not fit"
            );
            // And the plate is NOT dragged down with it: a flat-bottomed rib
            // reaches as far out as it likes at the depth the plate already
            // has. This is the whole point of the trapezoid, and 0.7.0
            // shipped without it — a 6x6 braced shelf stood 269.9 tall.
            assert_eq!(
                s.back_below_at(),
                20.0,
                "{grid_y} deep: the brace must not make the shelf taller"
            );
            assert!(s.validate().is_ok(), "{grid_y}: refused");
        }
    }

    #[test]
    fn an_explicit_rib_is_taken_at_its_word() {
        // Auto grows the plate to meet the rib; an explicit reach must not,
        // or a rib too long for its plate would be silently accommodated
        // instead of refused.
        let s = Shelf {
            grid_y: 4,
            gusset: true,
            gusset_leg: 30.0,
            back_below: 40.0,
            ..Shelf::default()
        };
        assert_eq!(s.gusset_leg_at(), 30.0);
        assert_eq!(s.back_below_at(), 40.0, "an explicit plate must not grow");
        assert!(s.validate().is_ok());
    }

    #[test]
    fn the_brace_adds_material_and_nothing_else_does() {
        // The defect this guards: a term simply absent from `volume()` makes
        // the reply wrong without making anything fail.
        //
        // Bracing adds the ribs and nothing else — the plate is untouched,
        // which is what a flat-bottomed rib buys over a triangular one.
        let braced = Shelf {
            gusset: true,
            ..Shelf::default()
        };
        let plain = Shelf::default();
        assert_eq!(
            plain.back_below_at(),
            braced.back_below_at(),
            "bracing must not change the plate"
        );
        let added = braced.volume() - plain.volume();
        let ribs = plain.ribs() as f64;
        let leg = braced.gusset_leg_at();
        let reach = braced.gusset_reach();
        let trapezoid = reach * leg - leg * leg / 2.0;
        assert!(
            (added - ribs * trapezoid * braced.gusset_t).abs() < 1e-9,
            "the brace adds {added}"
        );
        // A 1-deep shelf: 20 deep because that is all the plate there is,
        // reaching 25.25 to the middle of its only row.
        assert!((leg - 20.0).abs() < 1e-9, "the rib is {leg} deep");
        assert!((braced.gusset_reach() - 25.25).abs() < 1e-9);
        // Four ribs on a 3-wide deck: one per cell boundary, both ends
        // included.
        assert_eq!(plain.ribs(), 4);
    }

    #[test]
    fn a_shelf_refuses_what_it_cannot_build() {
        let bad = |s: Shelf, field: &str| {
            let (got, why) = s.validate().expect_err("should be refused");
            assert_eq!(got, field, "refused the wrong field: {why}");
        };
        bad(
            Shelf {
                grid_x: 0,
                ..Shelf::default()
            },
            "grid_x",
        );
        // A rib longer than the plate reaches below it would hang in air.
        bad(
            Shelf {
                gusset: true,
                gusset_leg: 25.0,
                back_below: 20.0,
                ..Shelf::default()
            },
            "gusset_leg",
        );
        // And one longer than the deck would stick out past its front edge.
        // 50 against a 46.25 deck: 42 of cells and 4.25 of clip ledge, which
        // the rib reaches across too.
        bad(
            Shelf {
                gusset: true,
                grid_y: 1,
                gusset_leg: 50.0,
                back_below: 60.0,
                ..Shelf::default()
            },
            "gusset_leg",
        );
        // Ribs so thick they would run into one another.
        bad(
            Shelf {
                grid_x: 1,
                gusset_t: 21.0,
                ..Shelf::default()
            },
            "gusset_t",
        );
        // Both only bite when the brace is on: with it off the ribs are built
        // and immediately suppressed, so their size means nothing.
        Shelf {
            gusset: false,
            gusset_leg: 25.0,
            back_below: 0.0,
            ..Shelf::default()
        }
        .validate()
        .expect("an unbraced shelf does not care how long its suppressed ribs are");
    }

    #[test]
    fn two_clips_always_sit_a_whole_number_of_holes_apart() {
        // The registration problem, and the whole of the answer to it: a pair
        // of clips that is not a whole multiple of the board's hole pitch
        // apart cannot both reach a hole, and the shelf would not hang.
        for gx in 1..=12u32 {
            let s = Shelf {
                grid_x: gx,
                ..Shelf::default()
            };
            let (span_x, _, _) = s.size();
            let pitch = s.mount_pitch();
            let steps = pitch / spec::mount::HOLE;
            assert!(
                (steps - steps.round()).abs() < 1e-9,
                "{gx} cells: {pitch} is not a multiple of {}",
                spec::mount::HOLE
            );
            // One near each end, or one in the middle when two will not fit.
            let seats = s.seats();
            assert!(seats == 1 || seats == 2, "{gx} cells: {seats} seats");
            // And they fit: the outermost circles stay on the plate.
            let spread = (seats - 1) as f64 * pitch + spec::mount::diameter();
            assert!(
                spread <= span_x + 1e-9,
                "{gx} cells: {seats} seats spread {spread} across {span_x}"
            );
            if seats == 2 {
                // As far apart as a multiple of the hole pitch allows: one
                // more step would not fit.
                let next = pitch + spec::mount::HOLE + spec::mount::diameter();
                assert!(next > span_x, "{gx} cells: {pitch} could have been wider");
            }
        }
        // The reference Stuart built is 1x5 and 210 wide; it takes two seats
        // 160 apart, which is his "80 mm either side of the centre".
        let five = Shelf {
            grid_x: 5,
            grid_y: 1,
            ..Shelf::default()
        };
        assert_eq!(five.seats(), 2);
        assert!((five.mount_pitch() - 160.0).abs() < 1e-9);
    }

    #[test]
    fn the_slot_hides_inside_the_recess() {
        // `volume::shelf_seat` adds the frustum and the slot with no overlap
        // term. That is only right because every point of the slot lies
        // inside the recess's smallest circle — and it is true by 0.1 mm, so
        // it is worth a test rather than a comment.
        //
        // The slot is a stadium, so its furthest point is the end of its long
        // axis: half its length. A rectangle of the same size would reach its
        // corner instead, and would NOT fit.
        let furthest = spec::mount::SLOT_L / 2.0;
        assert!(
            furthest <= spec::mount::R_IN,
            "the slot reaches {furthest} and the recess is {}",
            spec::mount::R_IN
        );
        let as_a_rectangle = (spec::mount::SLOT_L / 2.0).hypot(spec::mount::SLOT_W / 2.0);
        assert!(
            as_a_rectangle > spec::mount::R_IN,
            "the rounded ends are load-bearing for the arithmetic, and this \
             says they are not"
        );
    }

    #[test]
    fn the_seat_is_the_shape_the_reference_shelf_has() {
        // Measured off `reference/t-clip/1x5 shelf with skadis mount.stl`,
        // which is a 1x5 braced shelf with three seats cut by hand. The mesh
        // measures 68186.253 mm3 against a plain braced 1x5's 71246.576, so
        // the three seats took 3060.32 mm3 out of it — 1020.1 each, against
        // this crate's 1022.33. The 0.2% is the tessellation of a cone and
        // two cylinders, which always under-measures.
        let one = volume::shelf_seat(spec::mount::BACK_REF);
        assert!((one - 1_022.326_317_593).abs() < 1e-6, "{one}");
        let mesh_said = 3060.32 / 3.0;
        assert!(
            (one - mesh_said) / one < 3e-3,
            "{one} against the mesh's {mesh_said}"
        );
        // And the seat's own anatomy, as measured on the author's STEP.
        assert!((spec::mount::diameter() - 28.284_271_247_461_9).abs() < 1e-9);
        assert!((spec::mount::cone().to_degrees() - 48.990_913_098).abs() < 1e-6);
        // The recess radii come back at the measured pair on the plate they
        // were measured on.
        assert!((spec::mount::r_out(spec::mount::BACK_REF) - spec::mount::R_OUT).abs() < 1e-9);
    }

    #[test]
    fn a_thicker_plate_keeps_the_clip_s_grip_and_deepens_the_recess() {
        // The ledge is what the clip clamps against, so it must not move when
        // the plate is thickened; the recess takes the difference, at the
        // same cone angle.
        let thick = Shelf {
            back: 8.0,
            ..Shelf::default()
        };
        assert!((spec::mount::recess(thick.back) - 5.6).abs() < 1e-9);
        let steeper = spec::mount::r_out(thick.back);
        assert!(steeper > spec::mount::R_OUT);
        let angle = ((steeper - spec::mount::R_IN) / spec::mount::recess(thick.back)).atan();
        assert!(
            (angle - spec::mount::cone()).abs() < 1e-12,
            "the cone changed"
        );
        // A thicker plate therefore takes more out, not less.
        assert!(volume::shelf_seat(8.0) > volume::shelf_seat(spec::mount::BACK_REF));
    }

    #[test]
    fn the_seats_are_two_cuts_that_never_grow_with_the_count() {
        // The sketch carries the pattern, so one extrude-cut covers every
        // seat — the same arrangement as the bin's holes, and for the same
        // reason: `solid.hole` would not follow the parameters.
        let r = shelf_built(&Shelf::default());
        let wide = shelf_built(&Shelf {
            grid_x: 12,
            ..Shelf::default()
        });
        assert_eq!(r.calls.len(), wide.calls.len());
        assert!(!r.commands().contains(&"solid.hole"));
        let cuts: Vec<&str> = r
            .args_for("solid.extrude")
            .iter()
            .filter(|a| a["operation"] == json!("cut"))
            .map(|a| a["name"].as_str().unwrap())
            .collect();
        assert!(cuts.contains(&"Shelf Clip recess cut"), "{cuts:?}");
        assert!(cuts.contains(&"Shelf Clip slot cut"), "{cuts:?}");
        // The seats are cut sideways, which nothing else in this project is.
        let planes: Vec<&Value> = r
            .args_for("sketch.create")
            .into_iter()
            .map(|a| &a["plane"])
            .collect();
        assert_eq!(
            planes.iter().filter(|p| ***p == json!("XZ")).count(),
            2,
            "the recess and the slot, both on XZ"
        );
    }

    #[test]
    fn a_shelf_with_no_mount_starts_with_its_seats_off() {
        let plain = shelf_built(&Shelf {
            mount: false,
            ..Shelf::default()
        });
        let off: Vec<&str> = plain
            .args_for("timeline.suppress")
            .iter()
            .flat_map(|a| a["features"].as_array().expect("features").iter())
            .filter_map(Value::as_str)
            .collect();
        // The brace is off by default too, so both pairs are here.
        assert_eq!(
            off,
            vec![
                "Shelf Gusset",
                "Shelf Gusset grid",
                "Shelf Clip recess cut",
                "Shelf Clip slot cut"
            ]
        );
        // And the seats cost volume only when they are on.
        let with = Shelf::default().volume();
        let without = Shelf {
            mount: false,
            ..Shelf::default()
        }
        .volume();
        assert!(without > with, "the seats remove material");
        assert!((without - with - 2.0 * volume::shelf_seat(Shelf::default().back)).abs() < 1e-9);
    }

    #[test]
    fn a_shelf_refuses_a_seat_it_cannot_cut() {
        let bad = |s: Shelf, field: &str| {
            let (got, why) = s.validate().expect_err("should be refused");
            assert_eq!(got, field, "refused the wrong field: {why}");
        };
        // A plate thinner than the ledge the clip clamps against.
        bad(
            Shelf {
                back: 2.0,
                ..Shelf::default()
            },
            "back",
        );
        // Not enough plate above the deck to hold a 28.3 mm seat.
        bad(
            Shelf {
                back_above: 20.0,
                ..Shelf::default()
            },
            "back_above",
        );
        // With the mount off, neither matters.
        Shelf {
            mount: false,
            back: 2.0,
            back_above: 20.0,
            ..Shelf::default()
        }
        .validate()
        .expect("a shelf with no seats does not care");
    }

    #[test]
    fn a_shelf_lands_clear_of_what_is_already_there() {
        let mut r = Recorder::default();
        let b = Bin::default();
        bin::build(&mut r, &b).expect("builds");
        r.set_value("bin_span_x", b.size().0);
        shelf::build(&mut r, &Shelf::default()).expect("builds");
        let x0 = r
            .args_for("parameters.add")
            .into_iter()
            .find(|a| a["name"] == "shelf_x0")
            .and_then(|a| a["expression"].as_str())
            .and_then(|e| e.parse::<f64>().ok())
            .expect("the shelf declares a literal origin");
        assert!(
            (x0 - (b.size().0 + spec::LAYOUT_GAP)).abs() < 1e-9,
            "shelf_x0 is {x0}"
        );
    }

    #[test]
    fn every_optional_feature_changes_the_volume() {
        // The defect this replaced: a term that is simply absent makes the
        // reply wrong without making anything fail. Each switch must move the
        // number, in the direction it adds or removes material.
        let bare = Bin {
            base_holes: 0,
            stacking_lip: 0,
            scoop: false,
            label_shelf: false,
            ..Bin::default()
        };
        let base = bare.volume();
        let adds = |b: Bin| b.volume() - base;

        assert!(
            adds(Bin {
                stacking_lip: 1,
                ..bare.clone()
            }) > 0.0,
            "the lip adds material"
        );
        assert!(
            adds(Bin {
                scoop: true,
                ..bare.clone()
            }) > 0.0,
            "the scoop adds material"
        );
        assert!(
            adds(Bin {
                label_shelf: true,
                ..bare.clone()
            }) > 0.0,
            "the label shelf adds material"
        );
        assert!(
            adds(Bin {
                base_holes: 1,
                ..bare.clone()
            }) < 0.0,
            "magnet pockets remove material"
        );
        assert!(
            adds(Bin {
                base_holes: 2,
                ..bare.clone()
            }) < adds(Bin {
                base_holes: 1,
                ..bare.clone()
            }),
            "screw holes remove more still"
        );
    }
}
