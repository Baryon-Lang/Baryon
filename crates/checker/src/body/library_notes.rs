//! What a standard library module has in place of a name of the Python library it follows:
//! Pillow's for `images` ([`crate::pillow_names`]), matplotlib's for `byplot`
//! ([`crate::matplotlib_names`]), `AstroPy`'s for `astrobaryon` ([`crate::astropy_names`]),
//! `Photutils`' for `photutils` ([`crate::photutils_names`]) and `SciPy`'s for `optimize` and its
//! like ([`crate::scipy_names`]).

use super::Body;
use super::calls::Arguments;
use crate::embed::{self, Lookup};
use crate::outline::{Kind, outline};
use crate::{astropy_names, matplotlib_names, photutils_names, pillow_names, scipy_names};
use database::{File, library_module};
use syntax::SyntaxKind;
use types::{Callee, Nominal, Parameter, Type, TypeKind};

/// Whether the library file `module` is part of `byplot`.
fn is_byplot(module: &str) -> bool {
    matches!(
        module,
        "byplot"
            | "figure"
            | "annotation"
            | "axis_places"
            | "astrobaryon_axes_wcsaxes"
            | "gridspec"
            | "legend_handles"
            | "patches"
            | "spines"
    ) || module.starts_with("axes_")
        || module.starts_with("figure_")
}

/// Whether the library file `module` is one of the modules with `SciPy`'s names, or a part of one,
/// such as `optimize_minimize`.
fn follows_scipy(module: &str) -> bool {
    let whole = module.split('_').next().unwrap_or(module);
    matches!(whole, "integrate" | "optimize" | "signal" | "stats")
}

impl<'db> Body<'db> {
    /// The library module or internal file `file` is; `None` for a file of the program.
    fn module_of(&self, file: File) -> Option<&'db str> {
        library_module(file.source(self.db).name())
    }

    /// Whether `file` is part of `byplot`.
    pub(super) fn is_plotting(&self, file: File) -> bool {
        self.module_of(file).is_some_and(is_byplot)
    }

    /// What to write for `wanted`, a parameter that `callee` of `file` has in Python and not in
    /// Baryon. `has` says whether it has a parameter of a name.
    pub(super) fn library_parameter_note(
        &self,
        file: File,
        callee: &str,
        wanted: &str,
        has: impl Fn(&str) -> bool,
    ) -> Option<String> {
        let module = self.module_of(file)?;
        let callee = callee.rsplit('.').next().unwrap_or(callee);
        if module == "images" {
            return pillow_names::parameter_note(callee, wanted).map(str::to_owned);
        }
        if is_byplot(module) {
            return matplotlib_names::parameter_note(callee, wanted, has);
        }
        if module.starts_with("photutils") {
            return photutils_names::parameter_note(wanted, has);
        }
        let note = if module.starts_with("astrobaryon") {
            astropy_names::parameter_note(callee, wanted)
        } else if follows_scipy(module) {
            scipy_names::parameter_note(callee, wanted)
        } else {
            None
        };
        note.map(str::to_owned)
    }

    /// [`library_parameter_note`](Self::library_parameter_note) for a call of `target`, whose
    /// parameters are `parameters`.
    pub(super) fn unknown_parameter_note(
        &self,
        target: &Callee<'db>,
        callee: &str,
        wanted: &str,
        parameters: &[Parameter<'db>],
    ) -> Option<String> {
        let file = match target {
            Callee::Constructor(item) => item.file(self.db),
            _ => self.callee_file(target)?,
        };
        self.library_parameter_note(file, callee, wanted, |name| {
            parameters.iter().any(|parameter| parameter.name == name)
        })
    }

    /// What the library has in place of `wanted`, a member that the class `class` of `file` has
    /// in Python.
    pub(super) fn library_member_note(
        &self,
        file: File,
        class: &str,
        wanted: &str,
    ) -> Option<&'static str> {
        match self.module_of(file)? {
            "images" => pillow_names::member_note(class, wanted),
            module if is_byplot(module) => matplotlib_names::member_note(class, wanted),
            module if module.starts_with("photutils") => photutils_names::member_note(wanted),
            module if module.starts_with("astrobaryon_models") => {
                astropy_names::model_note(class, wanted)
            }
            _ => None,
        }
    }

    /// What to write for `image`, if it is a `CCDData`, and a quantity.
    pub(super) fn image_and_quantity_note(&self, image: Type<'db>) -> Option<&'static str> {
        let TypeKind::Struct(nominal) = image.kind(self.db) else {
            return None;
        };
        (self.module_of(nominal.file) == Some("astrobaryon_nddata_ccd")
            && self.class_name(nominal) == "CCDData")
            .then_some(astropy_names::IMAGE_AND_QUANTITY)
    }

    /// What to write for several values at once of a dict that holds `value`s, when matplotlib's
    /// object in its place takes that: `ax.spines[["top", "right"]]`.
    pub(super) fn library_dict_note(&self, value: Type<'db>) -> Option<&'static str> {
        let TypeKind::Struct(nominal) = value.kind(self.db) else {
            return None;
        };
        (self.is_plotting(nominal.file) && self.class_name(nominal) == "Spine")
            .then_some(matplotlib_names::SPINES_NOTE)
    }

    /// [`library_member_note`](Self::library_member_note) for a value of the type `nominal`.
    pub(super) fn library_value_note(
        &self,
        nominal: &Nominal<'db>,
        wanted: &str,
    ) -> Option<String> {
        let has = |name: &str| {
            let found = embed::lookup(self.db, self.lowerer.package, nominal, name);
            matches!(found, Lookup::Found { .. })
        };
        if self.module_of(nominal.file)?.starts_with("photutils")
            && let Some(note) = photutils_names::renamed_value_note(wanted, has)
        {
            return Some(note);
        }
        let class = self.class_name(nominal);
        let note = self.library_member_note(nominal.file, class, wanted);
        note.map(str::to_owned).or_else(|| {
            has(&format!("_{wanted}")).then(|| {
                format!(
                    "`{wanted}` is private to the library; the reference lists what a \
                     `{class}` has"
                )
            })
        })
    }

    /// How the value written `value`, of the library class `found`, is written as a `wanted`, or
    /// `None` when no one conversion does it: one `SkyCoord` of many positions where a list of
    /// them is needed, a `datetime` where text is, and text where a `timezone` is.
    pub(super) fn library_conversion_note(
        &self,
        value: &str,
        wanted: Type<'db>,
        found: Type<'db>,
    ) -> Option<String> {
        let (held, gap) = match found.kind(self.db) {
            TypeKind::Optional(held) => (*held, true),
            _ => (found, false),
        };
        match (wanted.kind(self.db), held.kind(self.db)) {
            (TypeKind::List(item), TypeKind::Struct(many)) => {
                let TypeKind::Struct(one) = item.kind(self.db) else {
                    return None;
                };
                self.module_of(many.file)?;
                let same = (one.file, one.name) == (many.file, many.name);
                let each = embed::lookup(self.db, self.lowerer.package, many, "each");
                let when = if gap { ", where it is not `None`" } else { "" };
                (same && matches!(each, Lookup::Found { .. })).then(|| {
                    format!(
                        "one `{}` holds them all: `{value}.each()` gives them as a list{when}",
                        self.class_name(many)
                    )
                })
            }
            (TypeKind::Str, TypeKind::Struct(class)) if !gap => self
                .module_of(class.file)?
                .starts_with("datetime")
                .then(|| format!("`str({value})` is its text")),
            (TypeKind::Struct(class), TypeKind::Str) if !gap => {
                let zone = self.module_of(class.file)? == "datetime"
                    && self.class_name(class) == "timezone";
                // The first argument of `t.to_datetime` was this choice in 0.5.0.
                let leap = ["\"silent\"", "\"warn\"", "\"raise\""].contains(&value);
                zone.then(|| {
                    if leap {
                        return format!("give it by name: `leap_second_strict={value}`");
                    }
                    "a time zone is `timezone.utc`, or `timezone(timedelta(hours=2))` for one two \
                     hours east of it"
                        .to_owned()
                })
            }
            _ => None,
        }
    }

    /// The name `nominal`'s class is declared with.
    fn class_name(&self, nominal: &Nominal<'db>) -> &'db str {
        let text = nominal.file.source(self.db).text();
        self.db.parse(nominal.file).tree().text(nominal.name, text)
    }

    /// Reports each keyword of `arguments` that Python's `callee` has and none of the overloads
    /// in `file`, whose parameters are `overloads`, takes, with what to write instead. The list
    /// of overloads would not say. `None` when there is no such keyword.
    pub(super) fn refused_library_parameters(
        &mut self,
        file: File,
        callee: &str,
        overloads: &[&[Parameter<'db>]],
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let has = |name: &str| {
            let mut parameters = overloads.iter().copied().flatten();
            parameters.any(|parameter| parameter.name == name)
        };
        let mut refused = None;
        for &(name, _) in &arguments.keywords {
            let written = self.tree.text(name, self.text);
            if has(written) {
                continue;
            }
            if let Some(note) = self.library_parameter_note(file, callee, written, has) {
                let message = format!("`{callee}` has no parameter `{written}`");
                refused =
                    Some(
                        self.lowerer
                            .error(name, &message, "unknown parameter", Some(&note)),
                    );
            }
        }
        refused
    }

    /// What to write instead of a call of the method `callee` of `file` with `count` arguments by
    /// position, when Python's library takes them another way.
    pub(super) fn library_position_note(
        &self,
        file: File,
        callee: &str,
        count: usize,
    ) -> Option<String> {
        let note = is_byplot(self.module_of(file)?)
            .then(|| matplotlib_names::position_note(callee, count))?;
        note.map(str::to_owned)
    }

    /// Whether a call of the method `callee` of `file`, which has several forms, is an error before
    /// one of them is chosen: for a dict of settings among `arguments`, for `[]` or for a `lambda`.
    pub(super) fn refused_unchosen(
        &mut self,
        file: File,
        callee: &str,
        arguments: &Arguments,
    ) -> bool {
        self.refused_settings(file, arguments).is_some()
            || self.refused_empty_list(file, callee, arguments)
            || self.refused_lambda(file, callee, arguments)
    }

    /// Whether a `lambda` is the first of `arguments` of the method `callee` of `file`, where only
    /// Python's library takes a function: reports it.
    fn refused_lambda(&mut self, file: File, callee: &str, arguments: &Arguments) -> bool {
        let note = self
            .module_of(file)
            .is_some_and(is_byplot)
            .then(|| matplotlib_names::function_note(callee))
            .flatten();
        let (Some(note), Some(&first)) = (note, arguments.positional.first()) else {
            return false;
        };
        if self.tree.kind(first) != SyntaxKind::Lambda {
            return false;
        }
        let message = format!("`{callee}` takes no function");
        self.lowerer
            .error(first, &message, "a function", Some(note));
        true
    }

    /// Whether `[]` is the first of `arguments` of the method `callee` of `file`, whose forms take
    /// lists of different types, when the library has another way to say nothing: reports it.
    fn refused_empty_list(&mut self, file: File, callee: &str, arguments: &Arguments) -> bool {
        let note = self
            .module_of(file)
            .is_some_and(is_byplot)
            .then(|| matplotlib_names::empty_note(callee))
            .flatten();
        let (Some(note), Some(&first)) = (note, arguments.positional.first()) else {
            return false;
        };
        let written = self.tree.text(first, self.text);
        if !written.split_whitespace().eq(["[]"]) {
            return false;
        }
        let message = format!("`{callee}` cannot tell what type of ticks `[]` holds");
        self.lowerer
            .error(first, &message, "the item type is unknown", Some(&note));
        true
    }

    /// The unit `wanted` was probably meant to name, when `module` is `astrobaryon.units`: the one
    /// spelled alike but for its capitals or a plural's `s`, as `parsec` for `parsecs` and `keV`
    /// for `kev`. `None` when there is none, or for another module.
    pub(super) fn near_unit(&self, module: &str, wanted: &str) -> Option<String> {
        if module != "astrobaryon.units" {
            return None;
        }
        let file = database::modules(self.db, self.lowerer.package).library(module)?;
        let wanted = wanted.to_lowercase();
        let single = wanted.strip_suffix('s').unwrap_or(&wanted);
        let alike = |name: &&str| [single, &wanted].contains(&name.to_lowercase().as_str());
        let outline = outline(self.db, file);
        let (tree, text) = (self.db.parse(file).tree(), file.source(self.db).text());
        let near: Vec<String> = outline
            .entries()
            .iter()
            .filter(|entry| matches!(entry.kind, Kind::Constant))
            .map(|entry| tree.text(entry.name, text))
            .filter(alike)
            .map(|name| format!("`u.{name}`"))
            .collect();
        (!near.is_empty()).then(|| format!("the unit is {}", near.join(" or ")))
    }

    /// What to write when an operator joins an angle or a time of `AstroBaryon`'s and a value of
    /// no unit or of the wrong one, `separation < 5.0` or `start + 5.0`, which `AstroPy` refuses
    /// too. `compares` says that the operator is a comparison, where a time wants another time.
    /// `None` for any other pair.
    pub(super) fn unitless_note(
        &self,
        left: Type<'db>,
        right: Type<'db>,
        compares: bool,
    ) -> Option<&'static str> {
        let (class, other) = match (self.astronomy_class(left), self.astronomy_class(right)) {
            (Some(class), None) => (class, right),
            (None, Some(class)) => (class, left),
            _ => return None,
        };
        let number = matches!(other.kind(self.db), TypeKind::Primitive(_));
        match class {
            "Angle" | "Latitude" | "Longitude" if number => Some(
                "give the number its unit, `5.0 * u.arcsec`, or take the angle's, `.arcsec` or \
                 `.deg`",
            ),
            "Time" if compares && (number || self.quantity_parts(other).is_some()) => Some(
                "a time compares with another time, such as `Time(\"2026-01-01\")` or \
                 `Time(2461041.5, format=\"jd\")`",
            ),
            "Time" | "TimeDelta" if number || self.quantity_parts(other).is_some() => {
                Some("a time takes a length of time, such as `5.0 * u.day` or `30.0 * u.min`")
            }
            _ => None,
        }
    }

    /// The name of the class of `AstroBaryon`'s angles or times that `ty` is; `None` for any other
    /// type.
    fn astronomy_class(&self, ty: Type<'db>) -> Option<&'db str> {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return None;
        };
        let module = self.module_of(nominal.file)?;
        let class = self.class_name(nominal);
        (module.starts_with("astrobaryon") || module.starts_with("coordinates_")).then_some(class)
    }

    /// The note for `None` given to `byplot`'s `colorbar`, the method of `file` with the
    /// parameter `parameter`: matplotlib's `imshow` gives the picture its colour bar needs, and
    /// `byplot`'s gives nothing.
    pub(super) fn colorbar_note(
        &self,
        file: Option<File>,
        parameter: &Parameter<'db>,
        found: Type<'db>,
    ) -> Option<&'static str> {
        let drawing = file.is_some_and(|file| self.is_plotting(file));
        (drawing && parameter.name == "label" && matches!(found.kind(self.db), TypeKind::None))
            .then_some(
                "`colorbar(label=\"counts\")` shows the last image drawn on the axes, or on those \
                 of the figure, so it needs no picture",
            )
    }

    /// The note for a `date` or a `datetime`, alone, in a pair or in a list, given to a method of
    /// `byplot` in `file` that takes numbers: how to write the day as the number the axis counts.
    pub(super) fn day_note(&self, file: Option<File>, found: Type<'db>) -> Option<&'static str> {
        if !file.is_some_and(|file| self.is_plotting(file)) {
            return None;
        }
        let (moment, several) = match found.kind(self.db) {
            TypeKind::Tuple(elements) => (*elements.first()?, false),
            TypeKind::List(element) | TypeKind::Array { element, .. } => (*element, true),
            _ => (found, false),
        };
        let class = self.show(moment);
        match class.as_str() {
            "date" | "datetime" if several => Some(
                "`plot`, `scatter`, `bar`, `errorbar` and `fill_between` take dates; for steps write \
                 `ax.plot(days, y, drawstyle=\"steps-pre\")`",
            ),
            "date" => Some(
                "a day is a number here, the days since 1970: \
                 `float((day - date(1970, 1, 1)).days)`",
            ),
            "datetime" => Some(
                "a moment is a number here, the days since 1970: \
                 `(moment - datetime(1970, 1, 1)).total_seconds() / 86400.0`",
            ),
            _ => None,
        }
    }

    /// The note for a set of axes taken out of its figure, `ax = fig.axes[0]`, written `value`: a
    /// copy would be drawn on and never saved. `None` for a value of any other type.
    pub(super) fn axes_note(&self, ty: Type<'db>, value: &str) -> Option<String> {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return None;
        };
        (self.module_of(nominal.file) == Some("byplot"))
            .then(|| format!("the figure keeps its axes: draw on them there, `{value}.plot(x, y)`"))
    }
}
