//! `NumPy`'s functions on arrays whose library function depends on the array they are given
//! (roadmap 1.14.47 and 1.14.63): `Array.eye`, `Array.zeros_like`, `Array.diag`, `Array.roll`,
//! `Array.gradient` and the others of [`BY_RANK`] and [`ONE_FORM`].
//!
//! Each call is checked as a call of a function in `<std>/arrays_made.byn`,
//! `<std>/arrays_steps.byn`, `<std>/arrays_close.byn` and their neighbours (decision 0038), so
//! its arguments, keywords and defaults are that function's. The library's overloads are concrete,
//! and a result's type is known when a program is compiled, so this module picks the function: by
//! the rank of the array, `diag` making a matrix of a line and a line of a matrix; by a `dtype`,
//! which names the elements' type; by `axis=`, with which `gradient` gives one array and not two;
//! by `cov=True` and `deg=True`; and by the numbers the arrays hold, as `maximum` does.

use crate::body::Body;
use crate::body::calls::Arguments;
use syntax::{NodeId, SyntaxKind};
use types::{Float, Integer, Primitive, Type, TypeKind};

/// The functions with one library function, or overloads that tell its arguments apart, and the
/// library file of each.
const ONE_FORM: [(&str, &[&str]); 7] = [
    (
        "arrays_made",
        &[
            "eye",
            "tri",
            "vander",
            "rot90",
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
    (
        "arrays_sets",
        &["intersect1d", "union1d", "setdiff1d", "setxor1d"],
    ),
    ("arrays_signals", &["convolve"]),
    ("arrays_steps", &["bincount"]),
    ("arrays_close", &["isclose", "allclose"]),
    (
        "arrays_windows",
        &["hanning", "hamming", "blackman", "bartlett", "kaiser"],
    ),
    (
        "arrays_polynomial",
        &[
            "polyval", "roots", "polyder", "polyint", "polyadd", "polysub", "polymul", "polydiv",
        ],
    ),
];

/// The functions with one library function for each rank, the library file of each, and the
/// highest rank it takes.
const BY_RANK: [(&str, &str, u32); 12] = [
    ("atleast_1d", "arrays_made", 3),
    ("zeros_like", "arrays_made", 3),
    ("ones_like", "arrays_made", 3),
    ("full_like", "arrays_made", 3),
    ("diag", "arrays_made", 2),
    ("kron", "arrays_made", 2),
    ("cross", "arrays_made", 2),
    ("nan_to_num", "arrays_extremes", 2),
    ("roll", "arrays_steps", 3),
    ("ptp", "arrays_steps", 3),
    ("gradient", "arrays_steps", 2),
    ("unwrap", "arrays_differences", 2),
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
        if name == "append"
            && let Some(&array) = arguments.positional.first()
            && let Some(found) = self.trial_type(array)
            && matches!(found.kind(self.db), TypeKind::Array { rank: 2.., .. })
        {
            self.untyped(arguments);
            let message = format!("`{callee}` takes a line, found `{}`", self.show(found));
            let advice =
                "join matrices with `Array.concatenate([a, b])`, or with `axis=1` side by side";
            return Some(self.lowerer.error(
                node,
                &message,
                "more than one dimension",
                Some(advice),
            ));
        }
        let found = self
            .pair_function(name, arguments)
            .or_else(|| self.shaped_function(name, arguments))
            .or_else(|| self.elements_function(name, arguments))
            .or_else(|| self.parts_function(name, arguments));
        if let Some((file, function)) = found {
            return Some(self.array_library_in(node, (file, &function), &callee, arguments));
        }
        if let Some((file, _)) = ONE_FORM.iter().find(|(_, names)| names.contains(&name)) {
            let named = self.keyword_value(arguments, "dtype").is_some()
                || name == "identity" && arguments.positional.len() > 1;
            let typed = matches!(name, "eye" | "identity" | "tri") && named;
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
        let array = found.is_none_or(|ty| matches!(ty.kind(self.db), TypeKind::Array { .. }));
        let form = match name {
            "atleast_1d" if !array => "_number",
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

    /// The library file and function of `name` when what its first two `arguments` are decides it:
    /// `maximum` and its neighbours by the type of the numbers, `isin` and `digitize` by whether
    /// the first is one number, a line or a matrix, and `correlate` by whether it holds complex
    /// numbers.
    fn pair_function(
        &mut self,
        name: &str,
        arguments: &Arguments,
    ) -> Option<(&'static str, String)> {
        if matches!(name, "maximum" | "minimum" | "fmax" | "fmin") {
            let name = match self.widest_number(arguments) {
                Some(Primitive::Float(Float::F32)) => format!("{name}_single"),
                Some(Primitive::Integer(whole)) => {
                    let name = name.replace("fmax", "maximum").replace("fmin", "minimum");
                    format!("{name}{}", integer_ending(whole))
                }
                _ => name.to_owned(),
            };
            return Some(("arrays_extremes", name));
        }
        if !matches!(name, "isin" | "digitize" | "correlate" | "poly") {
            return None;
        }
        let keyword = match name {
            "isin" => "element",
            "digitize" => "x",
            "poly" => "seq_of_zeros",
            _ => "a",
        };
        let first = arguments.positional.first().copied();
        let first = first.or_else(|| self.keyword_value(arguments, keyword));
        let found = first.and_then(|value| self.trial_type(value));
        let ending = match (name, found.map(|ty| ty.kind(self.db))) {
            ("correlate" | "poly", Some(TypeKind::Array { element, .. }))
                if matches!(
                    element.kind(self.db),
                    TypeKind::Primitive(Primitive::Complex(_))
                ) =>
            {
                "_complex"
            }
            ("isin" | "digitize", Some(TypeKind::Primitive(_))) => "_one",
            ("isin", Some(TypeKind::Array { element, rank })) => {
                let whole = TypeKind::Primitive(Primitive::Integer(Integer::I64));
                match (*element.kind(self.db) == whole, rank) {
                    (true, 2) => "_whole_matrix",
                    (true, _) => "_whole",
                    (false, 2) => "_matrix",
                    (false, _) => "",
                }
            }
            _ => "",
        };
        let file = match name {
            "correlate" => "arrays_signals",
            "poly" => "arrays_polynomial",
            _ => "arrays_sets",
        };
        Some((file, format!("{name}{ending}")))
    }

    /// The type of number a function of two arrays works in: that of an array before that of a
    /// single number, whose literal takes the array's type, and a float before a whole number.
    fn widest_number(&mut self, arguments: &Arguments) -> Option<Primitive> {
        let mut best: Option<(bool, bool, Primitive)> = None;
        for &value in arguments.positional.iter().take(2) {
            let Some(found) = self.trial_type(value) else {
                continue;
            };
            let TypeKind::Primitive(number) = *self.element_of(found).kind(self.db) else {
                continue;
            };
            let rank = (
                matches!(number, Primitive::Float(_)),
                self.is_any_array(found),
                number,
            );
            if best.is_none_or(|(float, array, _)| (rank.0, rank.1) > (float, array)) {
                best = Some(rank);
            }
        }
        best.map(|(_, _, number)| number)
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
    pub(super) fn holds_bools(&self, ty: Type<'db>) -> bool {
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
            Some(TypeKind::Primitive(Primitive::Integer(whole))) if name == "sign" => {
                integer_ending(*whole)
            }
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

/// What the name of an elementwise library function ends in for whole numbers of the type `whole`.
fn integer_ending(whole: Integer) -> &'static str {
    match whole {
        Integer::I8 => "_i8",
        Integer::I16 => "_i16",
        Integer::I32 => "_i32",
        Integer::I64 => "_whole",
        Integer::U8 => "_u8",
        Integer::U16 => "_u16",
        Integer::U32 => "_u32",
        Integer::U64 => "_u64",
    }
}
