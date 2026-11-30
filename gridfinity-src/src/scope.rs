//! Which names a single Gridfinity object owns.
//!
//! Every Gridfinity object is made by its own action — a bin, a baseplate, a
//! lid, a shelf — and a design may hold several of them. SolidCraft's
//! namespaces are all **design-wide and flat**: parameters, feature names, body
//! names and configuration rule ids. There is no scoping to borrow (checked
//! against 0.51.1: `parameters.add` takes a name, a unit and a comment, and
//! nothing that would group one object's parameters together). So the scoping
//! has to be in the names, and this module is the only place that knows how.
//!
//! A `Scope` mints four kinds of name:
//!
//! | | the bin's | a second bin's | the baseplate's |
//! |---|---|---|---|
//! | parameter | `bin_grid_x` | `bin2_grid_x` | `plate_grid_x` |
//! | feature, sketch | `Bin Foot chamfer` | `Bin 2 Foot chamfer` | `Baseplate Plate` |
//! | body | `Bin` | `Bin 2` | `Baseplate` |
//! | rule id | `bin-magnet-off` | `bin2-magnet-off` | `plate-…` |
//!
//! The prefix is there from the *first* object rather than appearing on the
//! second. An unprefixed `grid_x` would mean "whichever object you happened to
//! make first", which is worse than a four-character prefix: the parameters
//! table is this project's editing surface, so a row that does not say what it
//! belongs to is a row nobody can safely touch.
//!
//! Expressions are the hard part, because they name parameters inside strings
//! (`"grid_z*unit_h + base_offset"`). They are written here as **templates**
//! with the parameter names in braces, and [`Scope::ex`] substitutes them.
//! Braces delimit the names unambiguously, so `min(`, `deg` and bare numbers
//! cannot be caught by accident — which is the failure a textual search and
//! replace would walk straight into.

use crate::spec;

/// Parameters shared by every Gridfinity object in a design, which keep their
/// bare names and are added only when absent.
///
/// Deliberately short. These two are the Gridfinity grid itself, and objects in
/// one design must agree on them or they will not mate — so sharing them is the
/// point, not a saving. Everything else is per-object, including some that look
/// shared and are not: the bin's outer radius is 3.75 and the baseplate's is
/// 4.0, and the foot profile (0.8/1.8/2.15) and the pocket profile
/// (0.7/1.8/2.15) differ in their first number. Measurement, `DIMENSIONS.md`
/// §7.1 and §7.5 — not an oversight.
pub const SHARED: &[&str] = &["pitch", "unit_h"];

/// What kind of Gridfinity object. Each is its own plugin entry and its own
/// action; nothing here ever builds two of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Bin,
    Baseplate,
    Lid,
    Shelf,
}

impl Kind {
    /// The stem of its parameter prefix.
    pub fn stem(self) -> &'static str {
        match self {
            Kind::Bin => "bin",
            Kind::Baseplate => "plate",
            Kind::Lid => "lid",
            Kind::Shelf => "shelf",
        }
    }

    /// The stem of its feature and body names.
    pub fn title(self) -> &'static str {
        match self {
            Kind::Bin => "Bin",
            Kind::Baseplate => "Baseplate",
            Kind::Lid => "Lid",
            Kind::Shelf => "Shelf",
        }
    }
}

/// The names one object owns.
#[derive(Clone, Debug, PartialEq)]
pub struct Scope {
    slug: String,
    label: String,
}

impl Scope {
    /// The nth object of a kind. The first of each kind carries no number, so a
    /// design with one bin and one baseplate reads `bin_*` and `plate_*` with
    /// no indices to decode.
    pub fn new(kind: Kind, index: u32) -> Self {
        let (slug, label) = if index <= 1 {
            (kind.stem().to_owned(), kind.title().to_owned())
        } else {
            (
                format!("{}{index}", kind.stem()),
                format!("{} {index}", kind.title()),
            )
        };
        Scope { slug, label }
    }

    /// A scope that prefixes nothing, for the one call made before the object's
    /// own scope is known: reading the design's existing parameters.
    pub fn unscoped() -> Self {
        Scope {
            slug: String::new(),
            label: String::new(),
        }
    }

    /// This object's parameter prefix, without the separator (`bin`, `plate`).
    pub fn slug(&self) -> &str {
        &self.slug
    }

    /// One parameter's full name. Shared constants keep their bare name.
    pub fn param(&self, name: &str) -> String {
        if SHARED.contains(&name) || self.slug.is_empty() {
            name.to_owned()
        } else {
            format!("{}_{}", self.slug, name)
        }
    }

    /// One feature's or sketch's full name.
    pub fn feature(&self, name: &str) -> String {
        if self.label.is_empty() {
            name.to_owned()
        } else {
            format!("{} {name}", self.label)
        }
    }

    /// This object's body name.
    pub fn body(&self) -> String {
        self.label.clone()
    }

    /// One configuration rule's id. Rule ids are design-wide too, so a second
    /// bin's `magnet-off` would otherwise collide with the first's.
    pub fn rule_id(&self, id: &str) -> String {
        if self.slug.is_empty() {
            id.to_owned()
        } else {
            format!("{}-{id}", self.slug)
        }
    }

    /// Resolve an expression template: every `{name}` becomes the parameter's
    /// full name, and everything else is left exactly as written.
    ///
    /// A string with no brace comes back untouched, which is what lets the
    /// emitter run every string argument through here: a sketch curve id like
    /// `"l1.end"`, a literal `"45 deg"` and a bare number all pass straight
    /// through, while `"{grid_z}*{unit_h}"` is rewritten.
    ///
    /// Panics on a malformed template. That is a mistake in this crate's source
    /// rather than anything a user can cause, and the tests resolve every
    /// expression the builders emit, so it cannot reach a release.
    pub fn ex(&self, template: &str) -> String {
        if !template.contains('{') {
            return template.to_owned();
        }
        let mut out = String::with_capacity(template.len() + 16);
        let mut rest = template;
        while let Some(open) = rest.find('{') {
            out.push_str(&rest[..open]);
            let tail = &rest[open + 1..];
            let close = tail
                .find('}')
                .unwrap_or_else(|| panic!("unclosed brace in expression template: {template}"));
            let name = &tail[..close];
            assert!(
                is_name(name),
                "`{name}` is not a parameter name, in template: {template}"
            );
            out.push_str(&self.param(name));
            rest = &tail[close + 1..];
        }
        out.push_str(rest);
        out
    }
}

/// Whether `s` could be a parameter name, as `parameters.add` defines one: a
/// letter or `_`, then letters, digits or `_`.
fn is_name(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// A parameter the design already has, as much of it as scoping needs.
#[derive(Clone, Debug, PartialEq)]
pub struct Existing {
    pub name: String,
    /// Its computed value in mm, which `parameters.list` reports; `None` when
    /// the host could not work it out.
    pub value: Option<f64>,
}

/// Where a new object goes, and what it is called.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub scope: Scope,
    /// Its origin, clear of everything already in the design.
    pub x0: f64,
    pub y0: f64,
}

/// The suffix that marks an object's footprint, and so marks the object itself.
const SPAN_X: &str = "_span_x";
/// The suffix of an object's origin.
const X0: &str = "_x0";

/// Decide what a new object of `kind` is called and where it goes.
///
/// Both answers come from the parameters already in the design, because that is
/// the only record of what is there: every Gridfinity object declares
/// `<slug>_span_x` and `<slug>_x0`, so the set of slugs *is* the set of
/// objects, and their origins and footprints say where the free space starts.
///
/// Objects line up along X in the order they were made, which is predictable
/// and keeps `y0` at 0 for everything. The origin is seeded as a plain number,
/// not an expression over the previous object's parameters: a cross-object
/// reference would break the moment someone deleted the object it pointed at,
/// and it is the same reasoning that keeps edge picks out of this project.
pub fn plan(existing: &[Existing], kind: Kind) -> Plan {
    let value = |name: &str| -> Option<f64> {
        existing
            .iter()
            .find(|p| p.name == name)
            .and_then(|p| p.value)
    };

    // Every object's right-hand edge, so the new one can start clear of them.
    let mut right = f64::NEG_INFINITY;
    for p in existing {
        let Some(stem) = p.name.strip_suffix(X0) else {
            continue;
        };
        let Some(span) = value(&format!("{stem}{SPAN_X}")) else {
            continue;
        };
        if let Some(x0) = p.value {
            right = right.max(x0 + span);
        }
    }

    // The lowest free index for this kind. Index 1 carries no number, so the
    // slug it looks for is the bare stem.
    let mut index = 1;
    while existing
        .iter()
        .any(|p| p.name == format!("{}{SPAN_X}", Scope::new(kind, index).slug()))
    {
        index += 1;
    }

    Plan {
        scope: Scope::new(kind, index),
        x0: if right.is_finite() {
            right + spec::LAYOUT_GAP
        } else {
            0.0
        },
        y0: 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(name: &str, value: f64) -> Existing {
        Existing {
            name: name.to_owned(),
            value: Some(value),
        }
    }

    #[test]
    fn the_first_object_of_a_kind_carries_no_index() {
        let s = Scope::new(Kind::Bin, 1);
        assert_eq!(s.param("grid_x"), "bin_grid_x");
        assert_eq!(s.feature("Foot chamfer"), "Bin Foot chamfer");
        assert_eq!(s.body(), "Bin");
        assert_eq!(s.rule_id("magnet-off"), "bin-magnet-off");
    }

    #[test]
    fn a_repeated_kind_is_numbered() {
        let s = Scope::new(Kind::Bin, 2);
        assert_eq!(s.param("grid_x"), "bin2_grid_x");
        assert_eq!(s.feature("Foot chamfer"), "Bin 2 Foot chamfer");
        assert_eq!(s.body(), "Bin 2");
        assert_eq!(s.rule_id("magnet-off"), "bin2-magnet-off");
    }

    #[test]
    fn shared_constants_keep_their_bare_names() {
        // Objects in one design must agree on the grid or they will not mate.
        let bin = Scope::new(Kind::Bin, 1);
        let plate = Scope::new(Kind::Baseplate, 1);
        for name in SHARED {
            assert_eq!(bin.param(name), *name);
            assert_eq!(plate.param(name), *name);
        }
        assert_eq!(bin.ex("{grid_x}*{pitch}"), "bin_grid_x*pitch");
        assert_eq!(plate.ex("{grid_x}*{pitch}"), "plate_grid_x*pitch");
    }

    #[test]
    fn a_profile_that_looks_shared_is_not() {
        // The bin's outer radius is 3.75 and the baseplate's is 4.0; the foot
        // and pocket profiles differ in their first chamfer. Measured.
        assert!(!SHARED.contains(&"corner_r"));
        assert!(!SHARED.contains(&"foot_c1"));
        assert_ne!(spec::CORNER_R, spec::PLATE_R);
        assert_ne!(spec::FOOT_C1, spec::PLATE_C1);
    }

    #[test]
    fn resolving_leaves_everything_that_is_not_a_name_alone() {
        let s = Scope::new(Kind::Bin, 1);
        // The trap a textual substitution falls into: a function call, a bare
        // number and a unit all survive untouched.
        assert_eq!(
            s.ex("min({scoop_r}, {inner_top} - {floor_h})"),
            "min(bin_scoop_r, bin_inner_top - bin_floor_h)"
        );
        assert_eq!(s.ex("0 deg - 45 deg"), "0 deg - 45 deg");
        assert_eq!(s.ex("6.5"), "6.5");
        assert_eq!(s.ex("l1.end"), "l1.end");
        assert_eq!(
            s.ex("(({inner_x} - ({div_x} - 1)*{div_t})/{div_x})"),
            "((bin_inner_x - (bin_div_x - 1)*bin_div_t)/bin_div_x)"
        );
    }

    #[test]
    #[should_panic(expected = "not a parameter name")]
    fn a_malformed_template_is_loud() {
        Scope::new(Kind::Bin, 1).ex("{grid x}");
    }

    #[test]
    #[should_panic(expected = "unclosed brace")]
    fn an_unclosed_brace_is_loud() {
        Scope::new(Kind::Bin, 1).ex("{grid_x");
    }

    #[test]
    fn an_empty_design_puts_the_object_at_the_origin() {
        let p = plan(&[], Kind::Bin);
        assert_eq!(p.scope, Scope::new(Kind::Bin, 1));
        assert_eq!((p.x0, p.y0), (0.0, 0.0));
    }

    #[test]
    fn a_second_object_lands_clear_of_the_first() {
        // A 2x1 bin: 83.5 wide at the origin.
        let existing = [at("bin_x0", 0.0), at("bin_span_x", 83.5)];
        let p = plan(&existing, Kind::Baseplate);
        assert_eq!(p.scope, Scope::new(Kind::Baseplate, 1));
        assert!((p.x0 - (83.5 + spec::LAYOUT_GAP)).abs() < 1e-9);
    }

    #[test]
    fn a_third_object_clears_them_both() {
        let existing = [
            at("bin_x0", 0.0),
            at("bin_span_x", 83.5),
            at("plate_x0", 93.5),
            at("plate_span_x", 126.0),
        ];
        let p = plan(&existing, Kind::Bin);
        // Second bin of its kind, so it is numbered.
        assert_eq!(p.scope, Scope::new(Kind::Bin, 2));
        assert_eq!(p.scope.slug(), "bin2");
        assert!((p.x0 - (93.5 + 126.0 + spec::LAYOUT_GAP)).abs() < 1e-9);
    }

    #[test]
    fn indices_fill_the_lowest_gap_per_kind() {
        // A design holding bin and bin2 gets bin3; its baseplate is still the
        // first of its own kind.
        let existing = [
            at("bin_x0", 0.0),
            at("bin_span_x", 42.0),
            at("bin2_x0", 52.0),
            at("bin2_span_x", 42.0),
        ];
        assert_eq!(plan(&existing, Kind::Bin).scope.slug(), "bin3");
        assert_eq!(plan(&existing, Kind::Baseplate).scope.slug(), "plate");
    }

    #[test]
    fn a_parameter_the_host_could_not_work_out_does_not_move_anything() {
        // `value` is null when the host cannot evaluate it. Placing the new
        // object at the origin is wrong-looking but harmless; placing it at NaN
        // would poison every expression that follows.
        let existing = [
            Existing {
                name: "bin_x0".into(),
                value: None,
            },
            at("bin_span_x", 83.5),
        ];
        let p = plan(&existing, Kind::Baseplate);
        assert!(p.x0.is_finite());
        assert_eq!(p.x0, 0.0);
    }

    #[test]
    fn the_unscoped_scope_changes_nothing() {
        // Used for the single call made before the object's scope is known.
        let s = Scope::unscoped();
        assert_eq!(s.param("grid_x"), "grid_x");
        assert_eq!(s.feature("Body"), "Body");
        assert_eq!(s.rule_id("magnet-off"), "magnet-off");
    }
}
