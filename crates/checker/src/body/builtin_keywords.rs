//! Keyword arguments of the built-in conversions and functions whose arguments are positions:
//! `complex(real=1.0, imag=2.0)` and `round(number=x, ndigits=2)`, as Python
//! names their parameters (roadmap 1.9.1156, Neon's issue #1577).
//!
//! Each keyword is put in the position of the parameter it names before the call is checked
//! and recorded, so the stages after the checker see the arguments in parameter order, as for
//! a call that gives them by position. Before, the keywords were appended in the order written,
//! so `complex(imag=2.0, real=1.0)` built `2.0+1.0j`. A keyword the built-in has no parameter
//! for, such as `float(x=1.0)`, whose parameter Python takes only by position, is an error, as
//! Python's `TypeError` says; so is a parameter given twice, or one left out before a given one.
//! Built-ins with keywords of their own, such as `print`'s `sep=` and `sorted`'s `key=`, check
//! them where they are typed.

use super::calls::Arguments;
use super::{Body, relations};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Key, Primitive, Type};

impl<'db> Body<'db> {
    /// The type of the call `node` of the built-in `name` with `arguments` when it gives a
    /// keyword to a built-in whose arguments are positions: the call checked with each keyword
    /// in its parameter's position, and recorded so. `None` for a call with no keyword or of a
    /// built-in that checks its own keywords.
    pub(super) fn keyword_builtin(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        if arguments.keywords.is_empty() {
            return None;
        }
        let parameters = keyword_parameters(name)?;
        let mut slots: Vec<Option<NodeId>> =
            arguments.positional.iter().copied().map(Some).collect();
        for &(keyword, value) in &arguments.keywords {
            let text = self.tree.text(keyword, self.text);
            let Some(index) = parameters.iter().position(|&parameter| parameter == text) else {
                let message = format!("`{name}(...)` has no parameter `{text}`");
                let hint = match parameters {
                    [] if (name, text) == ("Array", "dtype") => {
                        "convert the array it makes, `Array(values).astype(f32)`".to_owned()
                    }
                    [] if name == "dict" => self.settings_note(arguments).unwrap_or_else(|| {
                        format!("write the entries in a display: `{{\"{text}\": value}}`")
                    }),
                    [] => "pass its arguments by position".to_owned(),
                    _ => format!("its parameters are `{}`", parameters.join("`, `")),
                };
                return Some(
                    self.lowerer
                        .error(keyword, &message, "not a parameter", Some(&hint)),
                );
            };
            if slots.len() <= index {
                slots.resize(index + 1, None);
            }
            if slots[index].replace(value).is_some() {
                let message = format!("`{name}(...)` is given `{text}` twice");
                return Some(
                    self.lowerer
                        .error(keyword, &message, "given again here", None),
                );
            }
        }
        if let Some(missing) = slots.iter().position(Option::is_none) {
            let message = format!("`{name}(...)` is missing `{}`", parameters[missing]);
            let hint = format!(
                "give `{}` too, by position or by keyword",
                parameters[missing]
            );
            return Some(
                self.lowerer
                    .error(node, &message, "missing an argument", Some(&hint)),
            );
        }
        // The call computes its arguments in the order they are written, so they are checked
        // in that order, as `builtin` would check each, before it reads them by parameter
        // (roadmap 1.9.1172, Neon's issue #1601).
        let given: Vec<NodeId> = slots.into_iter().flatten().collect();
        let early: Vec<Option<NodeId>> = given.iter().copied().map(Some).collect();
        for position in self.source_order(&early) {
            self.check_early(given[position], None);
        }
        let ordered = Arguments {
            positional: given,
            keywords: Vec::new(),
        };
        let ty = self.builtin(node, name, &ordered);
        self.forget_early(&ordered.positional);
        if let Some(function) = self.tree.child(node, Role::Function)
            && !self.typed.calls.contains_key(&Key(node))
        {
            self.record_builtin(node, function, &ordered, ty);
        }
        Some(ty)
    }

    /// The error for a keyword given to `callee`, such as `list.append`, all of whose arguments
    /// are given by position, or `None` when there is no keyword. The arguments are typed with
    /// no expectation when there is one. A `range` dropped its keywords without a word, and the
    /// methods of lists and arrays failed only when they were built (issues #1990 and #1992).
    pub(super) fn no_keywords(&mut self, callee: &str, arguments: &Arguments) -> Option<Type<'db>> {
        let &(keyword, _) = arguments.keywords.first()?;
        self.untyped(arguments);
        let message = format!("`{callee}` takes no keyword arguments");
        Some(
            self.lowerer
                .error(keyword, &message, "a keyword argument", None),
        )
    }

    /// The error for a keyword of the `zip` call `node` other than `strict=`, or for no sequence
    /// at all, or `None` when there is neither. `strict=` is written `True` or `False`, which
    /// says whether the loop compares the lengths, and Python's `zip()` is an empty loop, which a
    /// program has no use for (issue #1991).
    pub(super) fn zip_refused(&mut self, node: NodeId, arguments: &Arguments) -> Option<Type<'db>> {
        if let Some(&(keyword, value)) = arguments.keywords.first() {
            if self.tree.text(keyword, self.text) != "strict" {
                return self.no_keywords("zip", arguments);
            }
            if !matches!(self.tree.kind(value), SyntaxKind::True | SyntaxKind::False) {
                self.untyped(arguments);
                return Some(self.lowerer.error(
                    value,
                    "`strict=` of `zip` is written `True` or `False`",
                    "not `True` or `False`",
                    Some("the loop is compiled with the comparison of the lengths or without it"),
                ));
            }
            self.expression(value, None);
        }
        arguments.positional.is_empty().then(|| {
            self.lowerer.error(
                node,
                "`zip` takes at least one sequence",
                "no sequence",
                Some("for example `zip(names, values)`"),
            )
        })
    }

    /// The error for the call `node` of `function` on the built-in class `class`, such as
    /// `Fixed.zeros(3)` or `list.nonsense()`, which has no such function. The check let each
    /// through, and the build failed (issue #1992).
    pub(super) fn no_class_function(
        &mut self,
        node: NodeId,
        class: &str,
        function: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        self.untyped(arguments);
        let message = format!("`{class}` has no function `{function}`");
        let hint = match class {
            "Fixed" => "name its element type and shape: `Fixed[f64, (3,)].zeros()`",
            "Array" => {
                "with its type written it has `zeros`, `ones` and `fill`; call others on `Array`"
            }
            _ => "call a method on a value: `value.method()`",
        };
        self.lowerer
            .error(node, &message, "not defined", Some(hint))
    }

    /// Reports the call `node` of `name`, `range` or `prange`, unless it has one to three
    /// positional arguments, `given` of them (issue #1990).
    pub(super) fn range_count(&mut self, node: NodeId, name: &str, given: usize) {
        if (1..=3).contains(&given) {
            return;
        }
        let message = format!("`{name}` takes one to three integers, found {given}");
        let hint =
            format!("write `{name}(stop)`, `{name}(start, stop)` or `{name}(start, stop, step)`");
        self.lowerer
            .error(node, &message, "wrong number of arguments", Some(&hint));
    }

    /// The error for an argument of `Array.zeros`, `Array.ones` or `Array.fill`, the function
    /// `name`, that it does not take: one after the `dtype`, a keyword other than `dtype`, or a
    /// `dtype` given twice. `None` when there is none. Each was dropped without a word (issues
    /// #1875 and #1958).
    pub(super) fn creation_keyword(
        &mut self,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let taken = dtype_position(name) + 1;
        // `Array.zeros(20, 30)`: the second length would be read as the `dtype`.
        if name != "fill"
            && let Some(&second) = arguments.positional.get(1)
            && self.tree.kind(second) == SyntaxKind::Integer
        {
            let lengths: Vec<String> = arguments
                .positional
                .iter()
                .map(|&length| self.quoted(length))
                .collect();
            let message = format!("`Array.{name}` takes the shape as one tuple");
            let hint = format!("write `Array.{name}(({}))`", lengths.join(", "));
            self.untyped(arguments);
            return Some(
                self.lowerer
                    .error(second, &message, "a second length", Some(&hint)),
            );
        }
        if let Some(&extra) = arguments.positional.get(taken) {
            let message = format!(
                "`Array.{name}(...)` takes {taken} arguments, found {}",
                arguments.positional.len() + arguments.keywords.len()
            );
            self.untyped(arguments);
            return Some(
                self.lowerer
                    .error(extra, &message, "one argument too many", None),
            );
        }
        let Some(&(keyword, _)) = arguments
            .keywords
            .iter()
            .find(|&&(keyword, _)| self.tree.text(keyword, self.text) != "dtype")
        else {
            let first = usize::from(arguments.positional.len() <= dtype_position(name));
            let &(again, _) = arguments.keywords.get(first)?;
            let message = format!("`Array.{name}(...)` is given `dtype` twice");
            self.untyped(arguments);
            return Some(
                self.lowerer
                    .error(again, &message, "given again here", None),
            );
        };
        let text = self.tree.text(keyword, self.text);
        let message = format!("`Array.{name}(...)` has no parameter `{text}`");
        let hint = match name {
            "fill" => "it takes the shape and the value by position, then `dtype=`",
            _ => "it takes the shape by position, then `dtype=`",
        };
        self.untyped(arguments);
        Some(
            self.lowerer
                .error(keyword, &message, "not a parameter", Some(hint)),
        )
    }

    /// The error for `Array[T, N].zeros`, `ones` or `fill`, the function `name`, given a `dtype`
    /// that is not `element`, the `T` of the class, or `None` when they agree or there is no
    /// `dtype`: the class won without a word (roadmap 1.9.1338, Neon's issue #1900).
    pub(super) fn other_dtype(
        &mut self,
        name: &str,
        arguments: &Arguments,
        element: Type<'db>,
    ) -> Option<Type<'db>> {
        if !matches!(name, "zeros" | "ones" | "fill") {
            return None;
        }
        if let Some(refused) = self.creation_keyword(name, arguments) {
            return Some(refused);
        }
        let dtype = creation_dtype(name, arguments)?;
        let given = self.lowerer.lower(dtype);
        let unknown =
            relations::is_unknown(self.db, given) || relations::is_unknown(self.db, element);
        if given == element || unknown {
            return None;
        }
        let message = format!(
            "`dtype` is `{}`, but the class says `{}`",
            self.show(given),
            self.show(element)
        );
        self.untyped(arguments);
        Some(self.lowerer.error(
            dtype,
            &message,
            "element types differ",
            Some("the class already gives the element type: leave `dtype` out"),
        ))
    }
}

/// The `dtype` given to `Array.zeros`, `Array.ones` or `Array.fill`, the function `name`: the
/// argument after the shape, and after the value for `fill`, or else the keyword, of which
/// `creation_keyword` leaves only `dtype`.
pub(super) fn creation_dtype(name: &str, arguments: &Arguments) -> Option<NodeId> {
    let positional = arguments.positional.get(dtype_position(name)).copied();
    positional.or_else(|| arguments.keywords.first().map(|&(_, value)| value))
}

/// Where the `dtype` of `Array.zeros`, `Array.ones` or `Array.fill`, the function `name`, stands
/// among its positions: after the shape, and after the value for `fill`.
fn dtype_position(name: &str) -> usize {
    if name == "fill" { 2 } else { 1 }
}

/// Python's names of the parameters of the built-in `name`, in order, that a call may give by
/// keyword: none for a conversion such as `float(x)` or for `len`, `abs`, `chr`, `ord`, `hex`, `bin` and `oct`, whose
/// argument Python takes only by position; none too for `Array`, `Fixed`, `list`, `dict`, `tuple`,
/// `str`, `repr` and `Exception`, which build from their positions alone. `None` for a built-in that
/// checks its own keywords.
fn keyword_parameters(name: &str) -> Option<&'static [&'static str]> {
    match name {
        "complex" | "complex64" | "complex128" => Some(&["real", "imag"]),
        "round" => Some(&["number", "ndigits"]),
        "len" | "abs" | "chr" | "ord" | "Array" | "Fixed" | "list" | "dict" | "tuple" | "str"
        | "repr" | "hex" | "bin" | "oct" | "Exception" => Some(&[]),
        _ if Primitive::from_name(name).is_some() => Some(&[]),
        _ => None,
    }
}
