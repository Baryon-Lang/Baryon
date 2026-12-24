//! `df.take(rows)`, `df.round(decimals)`, `df.equals(other)` and `df.to_string()`, the short
//! methods of a frame that pandas has, and that `AstroPy` has under names of its own
//! (roadmap 4.2.6.21).

use super::calls::Arguments;
use super::{Body, relations};
use syntax::NodeId;
use types::{Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The call `node` of `callee` on a frame of type `base`: the frame of the rows taken, the
    /// frame of rounded numbers, a `bool` or a `str`. `None`, with nothing checked, for any other
    /// method.
    pub(super) fn everyday_method(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        callee: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let (keyword, hint) = match callee {
            "take" => (
                "indices",
                "write `df.take([0, 2])`, or `df.take(order)` with an array of row numbers",
            ),
            "round" => (
                "decimals",
                "write `df.round(2)` for two decimals, or `df.round()` for none",
            ),
            "equals" => ("other", "write `df.equals(other)`"),
            "to_string" => (
                "",
                "write `df.to_string()`, the text of every row; `df.head(10).to_string()` is that of \
                 the first ten",
            ),
            _ => return None,
        };
        let given = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            ([], []) => None,
            (&[value], []) if callee != "to_string" => Some(value),
            ([], &[(name, value)]) if self.tree.text(name, self.text) == keyword => Some(value),
            _ => return Some(self.everyday_misused(node, callee, hint, arguments)),
        };
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        match (callee, given) {
            ("to_string", _) => Some(Type::new(self.db, TypeKind::Str)),
            ("round", None) => Some(base),
            ("round", Some(decimals)) => {
                let found = self.expression(decimals, Some(int));
                Some(self.everyday_given(
                    decimals,
                    (found, found == int),
                    "a whole number of decimals",
                    base,
                ))
            }
            ("take", Some(rows)) => {
                let list = Type::new(self.db, TypeKind::List(int));
                let array = Type::new(
                    self.db,
                    TypeKind::Array {
                        element: int,
                        rank: 1,
                    },
                );
                let found = self.expression(rows, Some(list));
                let fits = found == list || found == array;
                Some(self.everyday_given(
                    rows,
                    (found, fits),
                    "row numbers, a `list[int]` or an `Array[int, 1]`",
                    base,
                ))
            }
            ("equals", Some(other)) => {
                let found = self.expression(other, None);
                let same = match (base.kind(self.db), found.kind(self.db)) {
                    (
                        TypeKind::DataFrame { columns, .. },
                        TypeKind::DataFrame {
                            columns: others, ..
                        },
                    ) => {
                        if let Some(column) = columns.iter().find(|column| {
                            matches!(column.element.kind(self.db), TypeKind::Struct(_))
                        }) {
                            let message = format!(
                                "`equals` cannot compare the column `{}`, which holds `{}`, yet",
                                column.name,
                                self.show(column.element)
                            );
                            let hint = "leave it out of both with `drop(columns=...)`";
                            return Some(self.lowerer.error(
                                node,
                                &message,
                                "not built yet",
                                Some(hint),
                            ));
                        }
                        columns == others
                    }
                    _ => false,
                };
                let wanted = format!("a frame of the same columns, `{}`", self.show(base));
                let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
                Some(self.everyday_given(other, (found, same), &wanted, boolean))
            }
            _ => Some(self.everyday_misused(node, callee, hint, arguments)),
        }
    }

    /// `result` when the argument `node`, whose type and whether it fits are `found`, is what the
    /// method takes, `wanted`; a report otherwise.
    fn everyday_given(
        &mut self,
        node: NodeId,
        (found, fits): (Type<'db>, bool),
        wanted: &str,
        result: Type<'db>,
    ) -> Type<'db> {
        if fits {
            return result;
        }
        if relations::is_open(self.db, found) {
            return self.lowerer.unknown();
        }
        let message = format!("expected {wanted}, found `{}`", self.show(found));
        self.lowerer.error(node, &message, "of another type", None)
    }

    /// Reports the call `node` of `callee` with `arguments` it does not take.
    fn everyday_misused(
        &mut self,
        node: NodeId,
        callee: &str,
        hint: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        self.untyped(arguments);
        let message = format!("`{callee}` of a `DataFrame` takes other arguments");
        self.lowerer
            .error(node, &message, "wrong arguments", Some(hint))
    }
}
