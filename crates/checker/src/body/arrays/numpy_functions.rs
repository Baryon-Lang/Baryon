//! `NumPy`'s functions on arrays whose library function depends on the array they are given
//! (roadmap 1.14.47): `Array.eye`, `Array.zeros_like`, `Array.diag`, `Array.roll`,
//! `Array.gradient` and the others of [`BY_RANK`] and [`ONE_FORM`].
//!
//! Each call is checked as a call of a function in `<std>/arrays_made.byn`,
//! `<std>/arrays_steps.byn`, `<std>/arrays_close.byn` and their neighbours (decision 0038), so
//! its arguments, keywords and defaults are that function's. The library's overloads are concrete,
//! and a result's type is known when a program is compiled, so this module picks the function: by
//! the rank of the array, `diag` making a matrix of a line and a line of a matrix; by a `dtype`,
//! which names the elements' type; by `axis=`, with which `gradient` gives one array and not two;
//! and by `cov=True` and `deg=True`.

use crate::body::Body;
use crate::body::calls::Arguments;
use syntax::{NodeId, SyntaxKind};
use types::{Float, Integer, Primitive, Type, TypeKind};

/// The functions with one library function, or overloads that tell its arguments apart, and the
/// library file of each.
const ONE_FORM: [(&str, &[&str]); 4] = [
    (
        "arrays_made",
        &[
            "eye",
            "identity",
            "fill_diagonal",
            "trace",
            "triu",
            "tril",
            "outer",
            "tile",
            "repeat",
        ],
    ),
    ("arrays_steps", &["bincount"]),
    ("arrays_close", &["isclose", "allclose"]),
    ("arrays_polynomial", &["polyval", "roots"]),
];

/// The functions with one library function for each rank, the library file of each, and the
/// highest rank it takes.
const BY_RANK: [(&str, &str, u32); 8] = [
    ("zeros_like", "arrays_made", 3),
    ("ones_like", "arrays_made", 3),
    ("full_like", "arrays_made", 3),
    ("diag", "arrays_made", 2),
    ("kron", "arrays_made", 2),
    ("roll", "arrays_steps", 3),
    ("ptp", "arrays_steps", 3),
    ("gradient", "arrays_steps", 2),
];

/// What the name of a library function ends in for each rank, from 1.
const RANKS: [&str; 3] = ["", "_matrix", "_stack"];

impl<'db> Body<'db> {
    /// The type of the call `node` of `Array.name(...)`, or `None` when `name` is none of this
    /// module's functions.
    pub(super) fn numpy_function(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let callee = format!("Array.{name}");
        let written = match name {
            "polyfit" => Some(("arrays_polynomial", "cov", "polyfit_cov")),
            "angle" => Some(("arrays_complex", "deg", "angle_degrees")),
            _ => None,
        };
        if let Some((file, keyword, other)) = written {
            let (chosen, rest) = match self.written_choice(keyword, arguments) {
                Ok(found) => found,
                Err(error) => return Some(error),
            };
            let function = if chosen { other } else { name };
            return Some(self.array_library_in(node, (file, function), &callee, &rest));
        }
        if matches!(name, "sign" | "sinc") {
            let function = format!("{name}{}", self.number_form(name, arguments));
            let found = ("arrays_close", function.as_str());
            return Some(self.array_library_in(node, found, &callee, arguments));
        }
        if let Some((file, _)) = ONE_FORM.iter().find(|(_, names)| names.contains(&name)) {
            let named = self.keyword_value(arguments, "dtype").is_some()
                || name == "identity" && arguments.positional.len() > 1;
            let typed = matches!(name, "eye" | "identity") && named;
            if let Some(rest) = typed.then(|| self.without_bool(arguments, 1)).flatten() {
                let function = format!("{name}_mask");
                return Some(self.array_library_in(node, (file, &function), &callee, &rest));
            }
            let function = format!("{name}{}", if typed { "_typed" } else { "" });
            return Some(self.array_library_in(node, (file, &function), &callee, arguments));
        }
        let &(_, file, most) = BY_RANK.iter().find(|(known, _, _)| *known == name)?;
        let found = arguments
            .positional
            .first()
            .and_then(|&array| self.trial_type(array));
        let rank = match found.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Array { rank, .. }) => *rank,
            _ => 1,
        };
        if let Some(found) = found.filter(|_| rank > most) {
            self.untyped(arguments);
            let most = if most == 2 { "or 2" } else { "to 3" };
            let message = format!(
                "`{callee}` takes an array of rank 1 {most}, found `{}`",
                self.show(found)
            );
            let label = "a rank not built yet";
            return Some(self.lowerer.error(node, &message, label, None));
        }
        let along = self.keyword_value(arguments, "axis").is_some();
        let typed = matches!(name, "zeros_like" | "ones_like")
            && (self.keyword_value(arguments, "dtype").is_some() || arguments.positional.len() > 1);
        let form = match name {
            "ptp" | "gradient" if along && rank == 2 => "_axis",
            _ => RANKS[rank as usize - 1],
        };
        if let Some(rest) = typed.then(|| self.without_bool(arguments, 1)).flatten() {
            let function = format!("{name}{form}_mask");
            return Some(self.array_library_in(node, (file, &function), &callee, &rest));
        }
        let mask = found.is_some_and(|ty| self.holds_bools(ty));
        let ending = match name {
            _ if typed => "_typed",
            "zeros_like" | "ones_like" if mask => "_mask",
            _ => "",
        };
        let function = format!("{name}{form}{ending}");
        Some(self.array_library_in(node, (file, &function), &callee, arguments))
    }

    /// `arguments` without their `dtype`, the keyword or the positional argument at `place`, when it
    /// is `bool`: the library makes masks with functions of their own, since `bool` is no `Number`.
    fn without_bool(&self, arguments: &Arguments, place: usize) -> Option<Arguments> {
        let named = self.keyword_value(arguments, "dtype");
        let given = named.or_else(|| arguments.positional.get(place).copied())?;
        if self.tree.text(given, self.text) != "bool" {
            return None;
        }
        let mut positional = arguments.positional.clone();
        positional.retain(|&value| value != given);
        let mut keywords = arguments.keywords.clone();
        keywords.retain(|&(_, value)| value != given);
        Some(Arguments {
            positional,
            keywords,
        })
    }

    /// Whether `ty` is an array of `bool`s.
    fn holds_bools(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Array { element, .. } => {
                matches!(element.kind(self.db), TypeKind::Primitive(Primitive::Bool))
            }
            _ => false,
        }
    }

    /// What the name of `sign` or `sinc`, `name`, ends in for the number or the array's numbers
    /// that `arguments` give: the library's elementwise functions have no overloads.
    fn number_form(&mut self, name: &str, arguments: &Arguments) -> &'static str {
        let given = arguments.positional.first().copied();
        let found = given.and_then(|value| self.trial_type(value));
        let number = found.map(|ty| match ty.kind(self.db) {
            TypeKind::Array { element, .. } | TypeKind::Fixed { element, .. } => *element,
            _ => ty,
        });
        match number.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Primitive(Primitive::Integer(whole))) if name == "sign" => match whole {
                Integer::I8 => "_i8",
                Integer::I16 => "_i16",
                Integer::I32 => "_i32",
                Integer::I64 => "_whole",
                Integer::U8 => "_u8",
                Integer::U16 => "_u16",
                Integer::U32 => "_u32",
                Integer::U64 => "_u64",
            },
            Some(TypeKind::Primitive(Primitive::Float(Float::F32))) => "_single",
            _ => "",
        }
    }

    /// Whether `arguments` give `keyword=True`, and the arguments without it: it decides what the
    /// call gives, so it is written out as `True` or `False`.
    ///
    /// # Errors
    ///
    /// The call's type, unknown, after reporting another value.
    fn written_choice(
        &mut self,
        keyword: &str,
        arguments: &Arguments,
    ) -> Result<(bool, Arguments), Type<'db>> {
        let Some(value) = self.keyword_value(arguments, keyword) else {
            return Ok((
                false,
                Arguments {
                    positional: arguments.positional.clone(),
                    keywords: arguments.keywords.clone(),
                },
            ));
        };
        let chosen = match self.tree.kind(value) {
            SyntaxKind::True => true,
            SyntaxKind::False => false,
            _ => {
                self.untyped(arguments);
                let message = format!("`{keyword}` is written out as `True` or `False`");
                return Err(self.lowerer.error(
                    value,
                    &message,
                    "not `True` or `False`",
                    Some("it decides what the call gives, so the compiler reads it"),
                ));
            }
        };
        self.expression(value, None);
        let keywords = arguments
            .keywords
            .iter()
            .copied()
            .filter(|&(_, given)| given != value)
            .collect();
        let positional = arguments.positional.clone();
        Ok((
            chosen,
            Arguments {
                positional,
                keywords,
            },
        ))
    }
}
