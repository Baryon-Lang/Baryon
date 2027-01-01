//! `df.take(rows)`, `df.round(decimals)`, `df.equals(other)` and `df.to_string()`, the short
//! methods of a frame that pandas has, and that `AstroPy` has under names of its own
//! (roadmap 4.2.6.21), and `df.isna()` and `df.notna()` (roadmap 3.13.92).

use super::calls::Arguments;
use super::{Body, relations};
use syntax::{NodeId, SyntaxKind};
use types::{Column, Integer, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The call `node` of `callee` on a frame of type `base`: the frame of the rows taken, the
    /// frame of rounded numbers, a frame of masks, a `bool` or a `str`. `None`, with nothing checked, for any other
    /// method.
    pub(super) fn everyday_method(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        callee: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let (keyword, hint) = takes(callee)?;
        let given = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            ([], []) => None,
            (&[value], []) if !matches!(callee, "to_string" | "isna" | "notna") => Some(value),
            ([], &[(name, value)]) if self.tree.text(name, self.text) == keyword => Some(value),
            _ => return Some(self.everyday_misused(node, callee, hint, arguments)),
        };
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        match (callee, given) {
            ("to_string", None) => Some(Type::new(self.db, TypeKind::Str)),
            ("to_string", Some(index)) if self.is_flag(index) => {
                self.expression(index, None);
                Some(Type::new(self.db, TypeKind::Str))
            }
            ("isna" | "notna", None) => self.masks_of(base),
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

    /// Whether `node` is `True` or `False`, written out.
    fn is_flag(&self, node: NodeId) -> bool {
        matches!(self.tree.kind(node), SyntaxKind::True | SyntaxKind::False)
    }

    /// The type of `df.isna()` of a frame of type `base`: a frame with its columns, each of
    /// `bool`s.
    fn masks_of(&self, base: Type<'db>) -> Option<Type<'db>> {
        let TypeKind::DataFrame { columns, .. } = base.kind(self.db) else {
            return None;
        };
        let element = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let masks = columns.iter().map(|column| Column {
            name: column.name.clone(),
            element,
        });
        Some(self.frame_of_columns(masks.collect()))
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

/// The keyword that the method `callee` takes, empty for none, and what to write when it is called
/// another way. `None` for a method that is not one of this module's.
fn takes(callee: &str) -> Option<(&'static str, &'static str)> {
    Some(match callee {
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
            "index",
            "write `df.to_string()`, the text of every row, or `df.to_string(index=False)`, \
                 without the row numbers; `df.head(10).to_string()` is that of the first ten",
        ),
        "isna" | "notna" => (
            "",
            "write `df.isna()`, which columns hold what is missing: a `bool` for each value",
        ),
        _ => return None,
    })
}
