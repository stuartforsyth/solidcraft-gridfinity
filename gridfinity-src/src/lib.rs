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
pub mod params;
pub mod spec;

pub use emit::{Recorder, Runner};

/// Why a build stopped.
#[derive(Debug)]
pub enum BuildError {
    /// A command failed; the host's own message is the useful one.
    Host(String),
    /// A valid request this plugin cannot carry out.
    Unsupported(String),
}

impl From<String> for BuildError {
    fn from(s: String) -> Self {
        BuildError::Host(s)
    }
}

/// Refuse a second Gridfinity object in one design.
///
/// Parameters are design-wide, so the second object would collide with the
/// first on `pitch`, `grid_x` and everything else. Supporting it properly means
/// sharing the true constants and giving each object its own prefix for the
/// rest; until then, say so plainly rather than failing part-built.
pub fn refuse_if_occupied(existing: &[String]) -> Result<(), BuildError> {
    if existing.iter().any(|n| n == "pitch") {
        return Err(BuildError::Unsupported(
            "this design already holds a Gridfinity object, and its parameters are \
             design-wide. Make the next one in a new design."
                .into(),
        ));
    }
    Ok(())
}
pub use params::{Baseplate, Bin, Invalid};

use serde_json::Value;

/// Check an entry's parameters without building anything.
pub fn check(entry: &str, params: &Value) -> Result<(), Invalid> {
    match entry {
        "bin" => Bin::from_json(params).validate(),
        "baseplate" => Baseplate::from_json(params).validate(),
        other => Err(("entry".into(), format!("no entry `{other}`"))),
    }
}

#[cfg(target_arch = "wasm32")]
mod guest {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use super::*;
    use craft::plugin::{
        commands, log,
        types::{FieldFailure, PluginError},
    };
    use serde_json::json;

    /// Runs commands on the host, keeping the first failure exactly as the host
    /// reported it so the user sees the real reason rather than our paraphrase.
    struct Host {
        failure: Option<PluginError>,
    }

    impl Runner for Host {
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
                log::log(
                    log::Level::Info,
                    &format!("making a {}x{} baseplate", p.grid_x, p.grid_y),
                );
                baseplate::build(&mut host, &p).map(|(cells, calls)| (cells, calls, p.volume()))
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
                Err(BuildError::Host(text)) => {
                    Err(host.failure.take().unwrap_or(PluginError::Trap(text)))
                }
            }
        }
    }

    export!(Gridfinity);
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
        for wanted in ["grid_x", "body_h", "base_offset", "comp_w", "mag_offset"] {
            assert!(names.contains(&wanted), "missing parameter {wanted}");
        }
    }

    #[test]
    fn the_run_fits_in_the_host_call_budget() {
        // The host allows 256 per run and will not raise it without the user
        // changing a preference, so going past it is a defect here, not a
        // configuration problem. Checked at the largest grid we accept.
        let b = Bin {
            grid_x: 6,
            grid_y: 6,
            grid_z: 12,
            div_x: 4,
            div_y: 4,
            ..Bin::default()
        };
        let mut r = Recorder::default();
        let (_, calls) = bin::build(&mut r, &b).expect("builds");
        assert!(
            calls < 200,
            "{calls} host calls leaves too little headroom under 256"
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
        assert_eq!(patterns[0]["count1"], json!("grid_x"));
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
        let suppressed: Vec<&serde_json::Value> = r.args_for("timeline.suppress");
        assert_eq!(suppressed.len(), 1);
        let names = suppressed[0]["features"].as_array().unwrap();
        for wanted in ["Magnet pocket cut", "Screw hole cut", "Lip slab", "Scoop"] {
            assert!(
                names.iter().any(|n| n == wanted),
                "{wanted} should start suppressed"
            );
        }
    }

    #[test]
    fn everything_on_suppresses_nothing() {
        let full = Bin {
            base_holes: 2,
            stacking_lip: 1,
            scoop: true,
            label_shelf: true,
            ..Bin::default()
        };
        assert!(built(&full).args_for("timeline.suppress").is_empty());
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
    fn a_second_object_in_one_design_is_refused_not_half_built() {
        // Parameters are design-wide, so the second object would collide on
        // `pitch`. Better to say so than to stop part-way through.
        let err = refuse_if_occupied(&["pitch".to_owned()]).expect_err("should refuse");
        match err {
            BuildError::Unsupported(why) => assert!(why.contains("new design"), "{why}"),
            other => panic!("wrong kind: {other:?}"),
        }
        refuse_if_occupied(&["something_else".to_owned()]).expect("an empty design is fine");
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
            json!("grid_x")
        );
        for (_, args) in &r.calls {
            for key in ["edges", "faces", "face", "edge"] {
                assert!(args.get(key).is_none(), "a pick crept into {args}");
            }
        }
    }

    #[test]
    fn the_volume_matches_what_the_model_measured() {
        // Measured on reference/bin-2x1x3.sc, which the Phase 0 sweep checks
        // against this same arithmetic across the whole parameter range.
        let b = Bin {
            grid_x: 2,
            grid_y: 1,
            grid_z: 3,
            div_x: 2,
            div_y: 1,
            ..Bin::default()
        };
        assert!(
            (b.volume() - 26_972.188_753_106_95).abs() < 1e-6,
            "{}",
            b.volume()
        );
    }
}
