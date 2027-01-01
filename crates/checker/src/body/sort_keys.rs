//! `key=` of `sorted` and `list.sort` (roadmap 1.7.56): the function that gives the value each
//! element is sorted by, as in Python, `sorted(words, key=len)`.
//!
//! The key is a function of one element, which it borrows. What it gives must have an order:
//! a number, a `bool`, a `str`, or a tuple of those. The built-ins `len` and `abs` and the
//! methods `str.lower` and `str.upper` have no function a value could hold, so each stands for
//! a function of `<std>/sort_keys.byn` that does the same: the checker gives the key's node that
//! function's type, and lowering calls it as it calls a function of the program.

use super::calls::Arguments;
use super::{Body, relations};
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Complex, Integer, Item, Key, Mode, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The value given as `key=` in a call of the built-in `callee`, if it is `sorted`.
    pub(super) fn key_keyword(&self, callee: &str, arguments: &Arguments) -> Option<NodeId> {
        let keywords = arguments.keywords.iter();
        let mut keys = keywords.filter(|&&(name, _)| self.tree.text(name, self.text) == "key");
        (callee == "sorted").then(|| keys.next().map(|&(_, value)| value))?
    }

    /// The type of `value`, given as `key=`, before [`sorted_by`](Self::sorted_by) checks it.
    /// A built-in, `len` or `str.lower`, has no value of its own, which is an error anywhere
    /// else, so its type here is the unknown one, and so is a lambda's, whose parameter's type is
    /// the element's.
    pub(super) fn sort_key(&mut self, value: NodeId) -> Type<'db> {
        if self.names_built_in(value) || self.tree.kind(value) == SyntaxKind::Lambda {
            return self.lowerer.unknown();
        }
        self.expression(value, None)
    }

    /// Checks `value`, given as `key=` to `callee`, which sorts a list of `element`s, and whose
    /// type is `found`. Returns `result`, the type of the sort, or `Raises[result, E]` when the
    /// key function can fail with `E`; the unknown type after a report.
    pub(super) fn sorted_by(
        &mut self,
        callee: &str,
        (value, found): (NodeId, Type<'db>),
        element: Type<'db>,
        result: Type<'db>,
    ) -> Type<'db> {
        if relations::is_unknown(self.db, element) {
            return result;
        }
        let reported = self.lowerer.diagnostics.len();
        let is_lambda = self.tree.kind(value) == SyntaxKind::Lambda;
        let found = if is_lambda {
            let found = self.lambda_of(value, (&[element], &[Mode::Borrow]), None);
            self.typed.expressions.insert(Key(value), found);
            found
        } else {
            found
        };
        if self.built_in_key(value, element) {
            return result;
        }
        let callable = match found.kind(self.db) {
            TypeKind::Function { callable, .. } => *callable,
            _ => found,
        };
        let TypeKind::Callable { returns, .. } = callable.kind(self.db) else {
            // Any other expression of no known type has had its error.
            if relations::is_unknown(self.db, found) && !self.names_built_in(value) {
                return self.lowerer.unknown();
            }
            let written = self.tree.text(value, self.text);
            let message = format!("`{written}` cannot be the `key=` of `{callee}`");
            return self.lowerer.error(
                value,
                &message,
                "not a function that can be a key",
                Some(
                    "`key=` takes a function you define, `len`, `abs`, `str.lower` or \
                     `str.upper`; write `def` for any other",
                ),
            );
        };
        let returns = *returns;
        let wanted = Type::new(
            self.db,
            TypeKind::Callable {
                parameters: vec![element],
                modes: vec![Mode::Borrow],
                returns,
            },
        );
        if !relations::compatible(self.db, wanted, found) {
            let message = format!(
                "`key=` of `{callee}` takes one `{}`, found `{}`",
                self.show(element),
                self.show(callable)
            );
            let label = format!("not a function of one `{}`", self.show(element));
            return self.lowerer.error(value, &message, &label, None);
        }
        let (key, errors) = match returns.kind(self.db) {
            TypeKind::Fallible { value, errors } => (*value, errors.clone()),
            _ => (returns, Vec::new()),
        };
        if !self.has_order(key) {
            if is_lambda {
                // The lambda's own errors, such as a `list` field that only a copy could give,
                // ask for repairs that lead here.
                self.forget_errors(reported);
            }
            let message = format!(
                "`key=` of `{callee}` gives `{}`, which cannot be sorted by",
                self.show(key)
            );
            return self.lowerer.error(
                value,
                &message,
                "no order to sort by",
                Some("give a number, a `bool`, a `str`, or a tuple of those"),
            );
        }
        if errors.is_empty() {
            return result;
        }
        Type::new(
            self.db,
            TypeKind::Fallible {
                value: result,
                errors,
            },
        )
    }

    /// Whether `value` names a built-in, `int`, or a method of one, `str.strip`.
    fn names_built_in(&self, value: NodeId) -> bool {
        let name = match self.tree.kind(value) {
            SyntaxKind::Attribute => self.tree.child(value, Role::Value),
            _ => Some(value),
        };
        name.is_some_and(|name| {
            matches!(self.lowerer.definition(name), Some(Definition::Builtin(_)))
        })
    }

    /// Whether a sort can compare values of `ty`: a number that is not complex, a `bool`, a
    /// `str`, a type parameter bound by `Number` or `Float`, or a tuple of those.
    pub(super) fn has_order(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Primitive(primitive) => !matches!(primitive, Primitive::Complex(_)),
            TypeKind::Str | TypeKind::Unknown => true,
            TypeKind::Parameter { .. } => self.is_ordered_parameter(ty),
            // The quantities of one list have one unit, so their numbers order them.
            TypeKind::Quantity { value, .. } => self.has_order(*value),
            TypeKind::Tuple(items) => !items.is_empty() && items.iter().all(|&i| self.has_order(i)),
            _ => false,
        }
    }

    /// Reports at `node` a sort without a key, by `callee`, of `list`, a list of `item`s that
    /// have no order.
    pub(super) fn sorts(&mut self, node: NodeId, callee: &str, list: Type<'db>, item: Type<'db>) {
        if self.without_order(callee, node, item).is_some() {
            return;
        }
        if self.complex(item).is_some() {
            let message = format!("`{callee}` is not defined on complex numbers");
            let hint = "complex numbers have no order; sort by their moduli, `key=abs`";
            self.lowerer
                .error(node, &message, "complex numbers", Some(hint));
        } else if !self.has_order(item) && !self.is_path(item) && !relations::is_open(self.db, item)
        {
            let message = format!("`{callee}` of a `{}` is not built yet", self.show(list));
            let hint = "a list of numbers, `bool`s, `str`s or tuples of those can be sorted; give \
                        `key=` for any other"
                .to_owned();
            let hint = self.first_item_key(item).unwrap_or(hint);
            self.lowerer
                .error(node, &message, "not built yet", Some(&hint));
        }
    }

    /// What to write to sort a list of `item`s, tuples that hold a value without an order, by
    /// their first item: `sorted(d.items())` of a `dict` whose values are lists, where Python
    /// never compares the values, since no two keys are equal (roadmap 1.7.137). `None` when the
    /// first item has no order either or is a tuple that owns text, which has no `copy`, or `item`
    /// is no tuple.
    fn first_item_key(&self, item: Type<'db>) -> Option<String> {
        let TypeKind::Tuple(items) = item.kind(self.db) else {
            return None;
        };
        let first = *items.first().filter(|&&first| self.has_order(first))?;
        let copied = match first.kind(self.db) {
            TypeKind::Str => ".copy()",
            _ if self.moves(first) => return None,
            _ => "",
        };
        Some(format!(
            "each item holds a value a sort cannot compare yet; sort by the first of its values: \
             `key=lambda pair: pair[0]{copied}`"
        ))
    }

    /// Gives the built-in written at `value`, `len`, `abs`, `str.lower` or `str.upper`, the type
    /// of the function of `<std>/sort_keys.byn` that does the same for one `element`, and
    /// returns whether it did: not for any other expression, nor for an element the built-in
    /// does not take.
    fn built_in_key(&mut self, value: NodeId, element: Type<'db>) -> bool {
        let Some((function, type_arguments, returns)) = self.library_key(value, element) else {
            return false;
        };
        let Some((file, name)) = self.library_function("sort_keys", function) else {
            return false;
        };
        let callable = Type::new(
            self.db,
            TypeKind::Callable {
                parameters: vec![element],
                modes: vec![Mode::Borrow],
                returns,
            },
        );
        let ty = Type::new(
            self.db,
            TypeKind::Function {
                item: Item::new(self.db, self.lowerer.package, file, name),
                type_arguments,
                callable,
                captures: Vec::new(),
            },
        );
        self.typed.expressions.insert(Key(value), ty);
        true
    }

    /// The library's function for [`Self::built_in_key`]: its name, its type arguments and the
    /// type it returns.
    fn library_key(
        &self,
        value: NodeId,
        element: Type<'db>,
    ) -> Option<(&'static str, Vec<Type<'db>>, Type<'db>)> {
        let kind = element.kind(self.db);
        let primitive = |kind| Type::new(self.db, TypeKind::Primitive(kind));
        let int = primitive(Primitive::Integer(Integer::I64));
        if self.tree.kind(value) == SyntaxKind::Attribute {
            let class = self.tree.child(value, Role::Value)?;
            let method = self.tree.child(value, Role::Attribute)?;
            let of_text = matches!(kind, TypeKind::Str)
                && matches!(
                    self.lowerer.definition(class),
                    Some(Definition::Builtin("str"))
                );
            return match self.tree.text(method, self.text) {
                "lower" if of_text => Some(("text_lower", Vec::new(), element)),
                "upper" if of_text => Some(("text_upper", Vec::new(), element)),
                _ => None,
            };
        }
        if self.tree.kind(value) != SyntaxKind::Name {
            return None;
        }
        let Some(&Definition::Builtin(name)) = self.lowerer.definition(value) else {
            return None;
        };
        match (name, kind) {
            ("len", TypeKind::Str) => Some(("text_length", Vec::new(), int)),
            ("len", &TypeKind::List(item)) => Some(("list_length", vec![item], int)),
            ("abs", &TypeKind::Primitive(Primitive::Complex(complex))) => {
                let function = match complex {
                    Complex::C64 => "complex64_size",
                    Complex::C128 => "complex_size",
                };
                let size = primitive(Primitive::Float(complex.part()));
                Some((function, Vec::new(), size))
            }
            ("abs", TypeKind::Primitive(Primitive::Integer(_) | Primitive::Float(_))) => {
                Some(("number_size", vec![element], element))
            }
            _ => None,
        }
    }
}
