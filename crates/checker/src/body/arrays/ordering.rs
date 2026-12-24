//! `NumPy`'s functions that put an array in order or look numbers up in an ordered one,
//! `Array.sort`, `Array.flip`, `Array.searchsorted` and `Array.unique`, and the method
//! `a.sort()` (roadmap 1.14.29).
//!
//! Each call is checked as a call of a generic function in `<std>/arrays_order.byn`
//! (decision 0038), so its arguments, keywords and defaults are that function's. This module
//! picks the function, since the library's overloads are concrete: by the rank of the array, by
//! whether `searchsorted` looks up one number or an array of them, and by which of
//! `return_index`, `return_inverse` and `return_counts` `unique` is given, since each adds an
//! array to its result and so changes its type. Those three are written out as `True` or
//! `False`, as `keepdims` is.

use crate::body::calls::Arguments;
use crate::body::{Body, relations};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Primitive, Type, TypeKind};

/// The library file that holds the functions.
const FILE: &str = "arrays_order";

/// The keywords of `unique` that add an array to its result, in the order `NumPy` returns
/// them, each with the word it adds to the library function's name.
const UNIQUE_RETURNS: [(&str, &str); 3] = [
    ("return_index", "_index"),
    ("return_inverse", "_inverse"),
    ("return_counts", "_counts"),
];

impl<'db> Body<'db> {
    /// The call `node` of `Array.sort`, `Array.flip`, `Array.searchsorted` or `Array.unique`,
    /// the function `name`, with `arguments`: the type the library function for these
    /// arguments gives.
    pub(super) fn array_ordered(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let callee = format!("Array.{name}");
        let Some(&array) = arguments.positional.first() else {
            self.untyped(arguments);
            let message = format!("`{callee}` takes the array first");
            let hint = format!("for example `{callee}(a)`");
            return self.lowerer.error(node, &message, "no array", Some(&hint));
        };
        let Some(found) = self.argument_type(array) else {
            let rest = Arguments {
                positional: arguments.positional[1..].to_vec(),
                keywords: arguments.keywords.clone(),
            };
            return self.untyped(&rest);
        };
        let rank = match self.ordered_rank(array, name, found) {
            Ok(rank) => rank,
            Err(error) => {
                self.untyped(arguments);
                return error;
            }
        };
        let chosen;
        let (function, arguments) = match name {
            "searchsorted" => {
                let many = arguments.positional.get(1).copied();
                let many = many.or_else(|| self.keyword_value(arguments, "v"));
                let many = many
                    .and_then(|value| self.argument_type(value))
                    .is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::Array { .. }));
                let function = if many { "searchsorted_many" } else { name };
                (function.to_owned(), arguments)
            }
            "unique" => {
                chosen = match self.unique_function(arguments) {
                    Ok(chosen) => chosen,
                    Err(error) => return error,
                };
                (chosen.0, &chosen.1)
            }
            "flip" if rank == 3 => ("flip_stack".to_owned(), arguments),
            _ if rank == 2 => (format!("{name}_axis"), arguments),
            _ => (name.to_owned(), arguments),
        };
        self.array_library_in(node, (FILE, &function), &callee, arguments)
    }

    /// `a.sort()`, the call `node` on the array `base` of `element`s: the library's
    /// `sort_in_place`, which takes the array by `InOut`, so the array must be one the function
    /// may change.
    pub(super) fn sorted_in_place(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let given = !arguments.positional.is_empty() || !arguments.keywords.is_empty();
        let rank_one = matches!(base.kind(self.db), TypeKind::Array { rank: 1, .. });
        let receiver = self
            .tree
            .child(node, Role::Function)
            .and_then(|function| self.tree.child(function, Role::Value));
        let Some(receiver) = receiver.filter(|_| rank_one && !given) else {
            self.untyped(arguments);
            let message = format!(
                "`sort` sorts an array of rank 1 and takes no arguments, found `{}`",
                self.show(base)
            );
            return self.lowerer.error(
                node,
                &message,
                "not sorted in place",
                Some(
                    "`Array.sort(m, axis=0)` gives a new matrix with its columns sorted, and \
                     `Array.sort(m)` one with its rows sorted",
                ),
            );
        };
        if let Err(error) = self.ordered_rank(receiver, "sort", base) {
            return error;
        }
        let arguments = Arguments {
            positional: vec![receiver],
            keywords: Vec::new(),
        };
        self.array_library_in(node, (FILE, "sort_in_place"), "sort", &arguments)
    }

    /// The rank of the array `argument`, of type `found`, that the function `name` is given, 1
    /// or 2, and 3 for `flip`, once its elements are known to be ones `name` takes: numbers with
    /// an order, or for `flip` any copy type.
    ///
    /// # Errors
    ///
    /// The call's type, unknown, after reporting what `argument` is instead.
    fn ordered_rank(
        &mut self,
        argument: NodeId,
        name: &str,
        found: Type<'db>,
    ) -> Result<u32, Type<'db>> {
        if relations::is_unknown(self.db, found) {
            return Err(self.lowerer.unknown());
        }
        // Only a name is repeated in the advice; a longer expression would be built twice.
        let text = match self.tree.kind(argument) {
            SyntaxKind::Name => self.tree.text(argument, self.text).to_owned(),
            _ => "a".to_owned(),
        };
        let numbers = "it takes arrays of whole numbers or floats".to_owned();
        let (label, hint) = match (found.kind(self.db), name) {
            (TypeKind::Array { element, rank }, _) => {
                let ordered = match element.kind(self.db) {
                    TypeKind::Primitive(primitive) => {
                        !matches!(primitive, Primitive::Bool | Primitive::Complex(_))
                    }
                    TypeKind::Parameter { .. } => true,
                    _ => false,
                };
                if ordered || name == "flip" {
                    return self.rank_taken(argument, name, (found, *rank), &text);
                }
                ("its elements have no order", numbers)
            }
            (TypeKind::TextArray | TypeKind::OptionalArray(_), "sort") => (
                "not an array of numbers",
                format!("sort it by its positions: `{text}[{text}.argsort()]`"),
            ),
            (TypeKind::TextArray | TypeKind::OptionalArray(_), "flip") => (
                "not an array of numbers",
                format!("take it from the end: `{text}[::-1]`"),
            ),
            (TypeKind::TextArray | TypeKind::OptionalArray(_), "unique") => (
                "not an array of numbers",
                format!(
                    "`{text}.unique()` gives each distinct element once, in the order they first \
                         appear"
                ),
            ),
            (TypeKind::TextArray | TypeKind::OptionalArray(_), _) => {
                ("not an array of numbers", numbers)
            }
            (TypeKind::List(_), "sort") => (
                "a list",
                "`sorted(values)` sorts a list, and `Array(values)` makes an array of one"
                    .to_owned(),
            ),
            (TypeKind::List(_), _) => ("a list", "make an array of it: `Array(values)`".to_owned()),
            _ => ("not an array", format!("for example `Array.{name}(a)`")),
        };
        let message = format!(
            "`{name}` needs an `Array` of numbers, found `{}`",
            self.show(found)
        );
        Err(self.lowerer.error(argument, &message, label, Some(&hint)))
    }

    /// The `rank` of the array `argument`, of type `found`, when the function `name` takes arrays
    /// of that rank. `text` stands for the array in the advice.
    ///
    /// # Errors
    ///
    /// The call's type, unknown, after reporting a rank that `name` does not take.
    fn rank_taken(
        &mut self,
        argument: NodeId,
        name: &str,
        (found, rank): (Type<'db>, u32),
        text: &str,
    ) -> Result<u32, Type<'db>> {
        let (most, taken) = match name {
            "flip" => (3, "1 to 3"),
            "sort" => (2, "1 or 2"),
            _ => (1, "1"),
        };
        if rank <= most {
            return Ok(rank);
        }
        let message = format!(
            "`{name}` takes an array of rank {taken}, found `{}`",
            self.show(found)
        );
        let hint = (name == "unique").then(|| {
            format!(
                "for the distinct elements of the whole array, read it as one row: \
                 `Array.unique({text}.reshape({text}.size))`"
            )
        });
        let label = "a rank not built yet";
        Err(self
            .lowerer
            .error(argument, &message, label, hint.as_deref()))
    }

    /// The library function for a call of `Array.unique` with `arguments`, and its arguments
    /// without the three keywords that choose it.
    ///
    /// # Errors
    ///
    /// The call's type, unknown, after reporting one of the three that is not written out as
    /// `True` or `False`, or `axis=`.
    fn unique_function(&mut self, arguments: &Arguments) -> Result<(String, Arguments), Type<'db>> {
        let mut wanted = [false; UNIQUE_RETURNS.len()];
        let mut rest = Vec::new();
        for &(keyword, value) in &arguments.keywords {
            let written = self.tree.text(keyword, self.text);
            if written == "axis" {
                self.untyped(arguments);
                return Err(self.lowerer.error(
                    keyword,
                    "`Array.unique` takes no `axis` yet",
                    "not built yet",
                    Some("it gives the distinct elements of an array of rank 1"),
                ));
            }
            let Some(at) = UNIQUE_RETURNS.iter().position(|&(name, _)| name == written) else {
                rest.push((keyword, value));
                continue;
            };
            wanted[at] = match self.tree.kind(value) {
                SyntaxKind::True => true,
                SyntaxKind::False => false,
                _ => {
                    self.untyped(arguments);
                    let message = format!("`{written}` is written out as `True` or `False`");
                    return Err(self.lowerer.error(
                        value,
                        &message,
                        "not `True` or `False`",
                        Some("it decides how many arrays the call gives, so the compiler reads it"),
                    ));
                }
            };
            self.expression(value, None);
        }
        let mut function = "unique".to_owned();
        for (&(_, word), _) in UNIQUE_RETURNS
            .iter()
            .zip(wanted)
            .filter(|(_, wanted)| *wanted)
        {
            function.push_str(word);
        }
        let arguments = Arguments {
            positional: arguments.positional.clone(),
            keywords: rest,
        };
        Ok((function, arguments))
    }

    /// The type of the argument `node`, checked as a trial that leaves nothing changed, since
    /// the chosen function's call checks it again; or `None` when it has an error of its own,
    /// which is reported here.
    fn argument_type(&mut self, node: NodeId) -> Option<Type<'db>> {
        let found = self.trial_type(node);
        if found.is_none() {
            self.expression(node, None);
        }
        found
    }

    /// The type of the expression `node`, checked as a trial that leaves nothing changed, or
    /// `None` when it has an error, which the caller's own check of it reports.
    pub(super) fn trial_type(&mut self, node: NodeId) -> Option<Type<'db>> {
        let alone = Arguments {
            positional: vec![node],
            keywords: Vec::new(),
        };
        let (given, failed) = self.given(&alone);
        if failed {
            return None;
        }
        given.first().map(|(_, given)| given.ty)
    }
}
