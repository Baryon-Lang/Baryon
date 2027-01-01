//! Text arrays, `Array[str, 1]` (decision 0045): the one array whose elements are not a copy
//! type. It stores every element's bytes end to end in one buffer, so reading an element
//! borrows it from the array, as reading an element of a `list[str]` does.

use super::Body;
use super::calls::Arguments;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Float, Integer, Primitive, Type, TypeKind};

/// What an array of `str` can do, for messages.
const BUILT: &str = "an array of `str` has `len`, `shape`, `size`, `ndim`, indexing, slices, \
                     masks, comparisons, `in`, `for` loops, `print`, `str` and the methods \
                     `copy`, `unique`, `nunique`, `isin`, `between`, `tolist`, `argsort`, `min`, \
                     `max` and `astype`; for any other work, go through the elements: \
                     `Array([name.upper() for name in names])`";

impl<'db> Body<'db> {
    /// `names[i]` on a text array: the element, a `str` borrowed from the array. A slice,
    /// `names[1:3]`, is a new text array holding a copy of the elements it takes. More than
    /// one index is an error: the array has one dimension.
    pub(super) fn text_array_index(
        &mut self,
        node: NodeId,
        sliced: bool,
        indices: &[NodeId],
    ) -> Type<'db> {
        if indices.len() != 1 {
            return self.lowerer.error(
                node,
                "an array of `str` has one dimension, so it takes one index",
                "more than one index",
                Some("for example `names[i]`"),
            );
        }
        let kind = if sliced {
            TypeKind::TextArray
        } else {
            TypeKind::Str
        };
        Type::new(self.db, kind)
    }

    /// Whether `ty` is a text array.
    pub(super) fn is_text_array(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::TextArray)
    }

    /// Reports `what`, such as "`+`" or "the method `sum`", used at `node` on a text array,
    /// which does not have it yet, and gives the unknown type.
    pub(super) fn text_array_unbuilt(&mut self, node: NodeId, what: &str) -> Type<'db> {
        let message = format!("{what} is not built for an array of `str` yet");
        let hint = match what {
            // pandas's `names.str.lower()` (roadmap 1.7.99).
            "`str`" => {
                "`str` stands before a method, as in `names.str.lower()`; for any other work, go \
                 through the elements: `Array([name[:3] for name in names])`"
            }
            // pandas's `dates.dt.month`.
            "`dt`" => {
                "this is text: read the column as dates, with `when: datetime` in the frame's \
                 struct, or make it so, `to_datetime(days)`"
            }
            "the method `apply`" => {
                "call the function for each element, `Array([f(name) for name in names])`; for what a \
                 dict holds for each, write `names.map(codes)`"
            }
            "the method `value_counts`" => "count a frame's column: `df.value_counts(\"name\")`",
            _ => BUILT,
        };
        self.lowerer
            .error(node, &message, "an array of `str`", Some(hint))
    }

    /// A method call on a text array: `copy()` gives a new array with its own bytes,
    /// `unique()` the distinct elements in the order they first appear, and `nunique()` how
    /// many there are, an `i64` (decision 0045); `argsort()` gives the positions that put
    /// the elements in rising order, and `min()` and `max()` a new `str`, the element that
    /// comes first and last by `<`. `between` and `tolist` are a column's
    /// ([`Body::column_walk`]). No other method is built.
    pub(super) fn text_array_method(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        if arguments.positional.is_empty() && arguments.keywords.is_empty() {
            match name {
                "copy" | "unique" => return base,
                "min" | "max" => return Type::new(self.db, TypeKind::Str),
                "nunique" | "argsort" => {
                    let int = Primitive::Integer(Integer::I64);
                    let int = Type::new(self.db, TypeKind::Primitive(int));
                    if name == "nunique" {
                        return int;
                    }
                    let (element, rank) = (int, 1);
                    return Type::new(self.db, TypeKind::Array { element, rank });
                }
                _ => {}
            }
        }
        if let Some(walked) = self.column_walk(node, base, name, arguments) {
            return walked;
        }
        if name == "astype" {
            return self.text_astype(node, base, arguments);
        }
        self.untyped(arguments);
        self.text_array_unbuilt(node, &format!("the method `{name}`"))
    }

    /// `texts.astype(float)` and `texts.astype(int)`, the call `node` on `base`, an array of text
    /// with or without missing values: a call of the library's function that reads each text as
    /// `float(text)` and `int(text)` do, and raises their `ValueError` (roadmap 3.13.91).
    pub(super) fn text_astype(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let dtype = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            (&[dtype], []) => Some(dtype),
            (&[], &[(name, dtype)]) if self.tree.text(name, self.text) == "dtype" => Some(dtype),
            _ => None,
        };
        let column = self
            .tree
            .child(node, Role::Function)
            .and_then(|function| self.tree.child(function, Role::Value));
        let read = dtype.map(|dtype| self.lowerer.lower(dtype));
        let function = match read.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Primitive(Primitive::Float(Float::F64))) => "as_floats",
            Some(TypeKind::Primitive(Primitive::Integer(Integer::I64))) => "as_integers",
            Some(TypeKind::Unknown) => return self.lowerer.unknown(),
            _ => {
                if dtype.is_none() {
                    self.untyped(arguments);
                }
                return self.lowerer.error(
                    node,
                    "`astype` reads text as `float` or as `int`",
                    "another type",
                    Some(
                        "for example `texts.astype(float)`; for dates write \
                         `to_datetime(texts)`, and for a narrower number convert once more, \
                         `texts.astype(float).astype(f32)`",
                    ),
                );
            }
        };
        let Some(column) = column else {
            return self.lowerer.unknown();
        };
        let given = Arguments {
            positional: vec![column],
            keywords: Vec::new(),
        };
        self.checked_early.insert(column, base);
        let read = self.array_library_in(node, ("frame_readings", function), "astype", &given);
        self.forget_early(&[column]);
        read
    }

    /// Reports a value that holds a text array, such as a list of them, shown by `print`
    /// or an f-string at `node`, which cannot write one yet. A text array itself is shown,
    /// as `NumPy` shows an array of strings.
    pub(super) fn shows_no_text_array(&mut self, node: NodeId, ty: Type<'db>) {
        if !self.is_text_array(ty) && super::relations::holds_text_array(self.db, ty) {
            self.lowerer.error(
                node,
                "a value that holds an array of `str` cannot be shown yet",
                "holds an array of `str`",
                Some("show each array on its own: `for names in groups: print(names)`"),
            );
        }
    }

    /// Whether the assignment target `target`, whose type is recorded, is several elements of
    /// an array of text, with missing values or without: `names[mask]`, `names[positions]` or
    /// `names[1:3]`. Setting them makes the array once more, in one pass (roadmap 3.24.3). `xs[1]` of
    /// a list of such arrays is one array, which moves in like any other element (issue #2966).
    pub(super) fn is_chosen_text(&self, target: NodeId) -> bool {
        self.is_text_array_target(target)
            && self
                .typed
                .expression(target)
                .is_some_and(|ty| self.holds_text(ty))
    }

    /// Whether the assignment target `target` is one or several elements of an array of text,
    /// with missing values or without.
    pub(super) fn is_text_array_target(&self, target: NodeId) -> bool {
        self.tree.kind(target) == SyntaxKind::Subscript
            && self
                .tree
                .child(target, Role::Value)
                .and_then(|value| self.typed.expression(value))
                .is_some_and(|ty| self.holds_text(ty))
    }

    /// Whether `ty` is an array of text, with missing values or without.
    fn holds_text(&self, ty: Type<'db>) -> bool {
        self.is_text_array(ty)
            || matches!(ty.kind(self.db), TypeKind::OptionalArray(element)
                if matches!(element.kind(self.db), TypeKind::Str))
    }

    /// Reports the statement whose target is `target` when it changes elements of an array of
    /// text, with missing values or without, by anything but a plain `=` with one target, such
    /// as `names[i] += "x"`, and returns whether it was one. Only the plain form is built.
    pub(super) fn array_element_unassignable(&mut self, target: NodeId) -> bool {
        if !self.is_text_array_target(target) {
            return false;
        }
        self.lowerer.error(
            target,
            "elements of an array of `str` can only be set by a plain `=`",
            "changed here",
            Some(
                "give each its whole text in a statement of its own, \
                 `names[0] = names[0] + \"!\"` or `names[mask] = \"x\"`",
            ),
        );
        true
    }

    /// One comparison, `left operator right` at `node`, with a text array on either side.
    /// `==`, `!=`, `<`, `<=`, `>` and `>=` compare each element with the other side's, a
    /// text array or one `str`, and give an `Array[bool, 1]`; `text in names` and `text not
    /// in names` give one `bool`. Any other pairing is an error.
    pub(super) fn text_array_comparison(
        &mut self,
        node: NodeId,
        operator: Operator,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Type<'db> {
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let text = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Str);
        let unknown = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Unknown);
        if unknown(left) || unknown(right) {
            return self.lowerer.unknown();
        }
        let fits = match operator {
            Operator::In | Operator::NotIn => {
                if text(left) && self.is_text_array(right) {
                    return boolean;
                }
                false
            }
            // `is` with anything but `None` is reported where `is` is checked.
            Operator::Is | Operator::IsNot => return boolean,
            _ => {
                (self.is_text_array(left) || text(left))
                    && (self.is_text_array(right) || text(right))
            }
        };
        if fits {
            return Type::new(
                self.db,
                TypeKind::Array {
                    element: boolean,
                    rank: 1,
                },
            );
        }
        let message = format!(
            "`{}` cannot compare `{}` and `{}`",
            operator.symbol(),
            self.show(left),
            self.show(right)
        );
        self.lowerer.error(
            node,
            &message,
            "an array of `str`",
            Some(
                "an array of `str` is compared with another or with one `str`, such as \
                 `names == \"alpha\"`, and searched with `\"alpha\" in names`",
            ),
        )
    }
}
