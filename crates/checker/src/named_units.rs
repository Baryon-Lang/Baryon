//! `u.Unit("km / s")`, a unit written as text in the program, as the unit the same names written
//! with `u.` make (decision 0078 as amended by card 299, roadmap 3.35.9).
//!
//! The text is read while the program is compiled (the `unit_text` module), and each name in it is
//! looked up among the constants of `astrobaryon.units`, so `u.Unit("km / s")` has the type of
//! `u.km / u.s`. The text is a string literal: a name that is only known when the program runs has
//! no unit to put in a type, which is roadmap row 4.2.3's work.

use crate::body::string_literal;
use crate::lower::Lowerer;
use crate::outline::{Kind, outline};
use crate::unit_text::{TextError, number_and_unit, unit_of_text};
use database::{Definition, File};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Item, TypeKind, Unit, Value};

/// The library module whose constants are the units a text may name.
const UNITS: &str = "astrobaryon.units";

/// Names that `AstroPy` reads in a unit's text and that are not names of its module, or cannot be
/// written after `u.`, with the module's name for the same unit.
const OTHER_NAMES: [(&str, &str); 3] = [("%", "percent"), ("Å", "Angstrom"), ("as", "attosecond")];

/// Names of the module that `AstroPy` does not read in a unit's text.
const NOT_IN_TEXT: [&str; 2] = ["dimensionless_unscaled", "one"];

impl<'db> Lowerer<'db> {
    /// The unit of the call `node`, `Unit("km / s")`, or that many ones for a number the compiler
    /// knows, `Unit(1)` (roadmap 3.35.14). `None` when it calls something else, or
    /// after reporting that its argument is not a unit's text.
    pub(crate) fn unit_from_text(&mut self, node: NodeId) -> Option<Unit> {
        let function = self.tree.child(node, Role::Function)?;
        if !matches!(self.definition(function), Some(Definition::Builtin("Unit"))) {
            return None;
        }
        let arguments: Vec<NodeId> = self
            .tree
            .child(node, Role::Arguments)
            .map(|arguments| self.tree.children(arguments).collect())
            .unwrap_or_default();
        match *arguments.as_slice() {
            [text] if self.tree.kind(text) == SyntaxKind::StringLiteral => self.text_unit(text),
            [number] if self.tree.kind(number) != SyntaxKind::Keyword => {
                let scale = match self.evaluate_quietly(number) {
                    Some(Value::Integer(whole)) => whole.to_string().parse().ok(),
                    Some(Value::Float(bits)) => Some(f64::from_bits(bits)),
                    None => None,
                };
                let unit = scale.and_then(|scale| Unit::number().scaled(scale));
                if unit.is_none() {
                    self.unit_text_unknown(number);
                }
                unit
            }
            _ => {
                self.error(
                    node,
                    "`Unit` takes a unit's text",
                    "wrong arguments",
                    Some("for example `u.Unit(\"km / s\")`, which is `u.km / u.s`"),
                );
                None
            }
        }
    }

    /// Reports the unit argument `node`, text that is not written out in the program.
    pub(crate) fn unit_text_unknown(&mut self, node: NodeId) {
        self.error(
            node,
            "a unit's text is written out in the program",
            "not a plain string",
            Some(
                "a unit is part of a value's type, so it is known when the program is compiled: \
                 write `\"km / s\"` here, or `u.km / u.s`",
            ),
        );
    }

    /// The unit that the string literal `node` writes, or `None` after reporting why it is none.
    pub(crate) fn text_unit(&mut self, node: NodeId) -> Option<Unit> {
        let Some(text) = string_literal(self.tree, self.text, node) else {
            self.unit_text_unknown(node);
            return None;
        };
        self.unit_in_text(node, &text)
    }

    /// The number and the unit of the string literal `node`, `"3 km / s"`, or `None` after
    /// reporting a text that is not a number and a unit.
    pub(crate) fn quantity_in_text(&mut self, node: NodeId) -> Option<(f64, Unit)> {
        let Some(text) = string_literal(self.tree, self.text, node) else {
            self.unit_text_unknown(node);
            return None;
        };
        let Some((number, unit)) = number_and_unit(&text) else {
            let message = format!("`{text}` is not a number and a unit");
            let hint = "for example `u.Quantity(\"15 m / s\")`, which is `15.0 * u.m / u.s`";
            self.error(node, &message, "no number at its start", Some(hint));
            return None;
        };
        if unit.is_empty() {
            return Some((number, Unit::number()));
        }
        let unit = self.unit_in_text(node, unit)?;
        Some((number, unit))
    }

    /// The unit that `text`, written at `node`, stands for, or `None` after reporting why it
    /// stands for none.
    ///
    /// Cost: a search of the module's 4,300 constants for each name in the text.
    pub(crate) fn unit_in_text(&mut self, node: NodeId, text: &str) -> Option<Unit> {
        // AstroPy's text for the unit of a plain number.
        if text.trim().is_empty() {
            return Some(Unit::number());
        }
        let read = unit_of_text(text, &mut |name| self.named_unit(name));
        let error = match read {
            Ok(unit) => return Some(unit),
            Err(error) => error,
        };
        let (message, label, hint) = match error {
            TextError::Name(name) => (
                format!("`{name}` is not a unit"),
                "no unit has this name",
                self.other_case(&name),
            ),
            TextError::Function(name) => (
                format!("`{name}(...)` is not a function of units"),
                "no such function",
                Some("they are `mag`, `dex`, `dB` and `sqrt`, as in `\"mag(AB)\"`".to_owned()),
            ),
            TextError::Logarithm => (
                "a logarithm with its reference is not a part of another unit".to_owned(),
                "not a unit",
                Some(
                    "`\"mag(ct / s)\"` is a whole unit, counted from one that is no logarithm"
                        .to_owned(),
                ),
            ),
            TextError::Character(letter) => (
                format!("`{letter}` is not part of a unit's text"),
                "not a unit",
                Some("for example `\"km / s\"` or `\"erg / (s cm2)\"`".to_owned()),
            ),
            TextError::Syntax => (
                format!("`{text}` is not a unit"),
                "not a unit",
                Some("for example `\"km / s\"` or `\"erg / (s cm2)\"`".to_owned()),
            ),
            TextError::Range => (
                "this unit cannot be computed".to_owned(),
                "out of range",
                Some(
                    "a unit's scale is a finite number other than zero, and its powers are whole \
                     numbers or simple fractions below 128"
                        .to_owned(),
                ),
            ),
        };
        self.error(node, &message, label, hint.as_deref());
        None
    }

    /// The unit `AstroPy` reads `name` as in a text: a constant of the units module, found by the
    /// name or by the one `AstroPy` spells with `µ`, `Ω` or `ℓ`.
    fn named_unit(&self, name: &str) -> Option<Unit> {
        let other = OTHER_NAMES.iter().find(|&&(written, _)| written == name);
        let name = match other {
            Some(&(_, name)) => name.to_owned(),
            None => name
                .replace('µ', "u")
                .replace('Ω', "Ohm")
                .replace('ℓ', "l")
                .replace('Å', "Angstrom"),
        };
        if name.starts_with('_') || NOT_IN_TEXT.contains(&name.as_str()) {
            return None;
        }
        let file = self.units_file()?;
        let constant = self.constants_of(file).find(|(_, found)| *found == name)?;
        let item = Item::new(self.db, self.package, file, constant.0);
        match &self.db.declaration(item).declaration {
            Declaration::Constant { ty, .. } => match ty.kind(self.db) {
                TypeKind::Unit(unit) => Some(unit.clone()),
                _ => None,
            },
            _ => None,
        }
    }

    /// The unit of `AstroPy`'s class of logarithms `class`: `mag` for `Magnitude`, and `dex` for
    /// `LogQuantity`, which stands for them all.
    pub(crate) fn logarithm_of_class(&self, class: &str) -> Option<Unit> {
        self.named_unit(match class {
            "Magnitude" => "mag",
            "Decibel" => "dB",
            _ => "dex",
        })
    }

    /// A hint naming the units that `name` is but for its capital letters, `km` for `KM`.
    fn other_case(&self, name: &str) -> Option<String> {
        let names: Vec<String> = self
            .constants_of(self.units_file()?)
            .filter(|(_, found)| found.eq_ignore_ascii_case(name))
            .map(|(_, found)| format!("`{found}`"))
            .collect();
        (!names.is_empty()).then(|| format!("did you mean {}?", names.join(" or ")))
    }

    /// The file of the units module, which every program with a unit in it holds.
    fn units_file(&self) -> Option<File> {
        database::modules(self.db, self.package).library(UNITS)
    }

    /// The constants of `file`, each its `Name` node and its name.
    fn constants_of(&self, file: File) -> impl Iterator<Item = (NodeId, &'db str)> + use<'db> {
        let tree = self.db.parse(file).tree();
        let text = file.source(self.db).text();
        outline(self.db, file)
            .entries()
            .iter()
            .filter(|entry| entry.kind == Kind::Constant)
            .map(move |entry| (entry.name, tree.text(entry.name, text)))
    }
}
