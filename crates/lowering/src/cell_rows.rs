//! Rows of cells for the library's `csv` writers (language reference, "csv files", roadmap
//! 1.7.110): the text of each item of a list, tuple or dict written in `writerow` or `writerows`,
//! and of each item of a list, tuple or array passed to them.
//!
//! The checker lists the displays that are rows in
//! [`TypedBody::cell_rows`](types::TypedBody::cell_rows). Every item is only read. A cell is the
//! text `str` gives, and `None` is an empty cell, as in Python's module.

use crate::builder::Builder;
use mir::{Argument, Builtin, Local, Operand, Piece, Place, Projection, Rvalue, TerminatorKind};
use syntax::{NodeId, Role, SyntaxKind};
use types::{FormatSpec, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The list or tuple display `node`, a row, as a new `list[str]` in `place`.
    pub(crate) fn row_display(&mut self, place: Place, node: NodeId) {
        let ty = self.ty(node);
        let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        let cells = items
            .into_iter()
            .map(|item| Operand::Move(Place::from(self.cell(item))))
            .collect();
        self.assign(place, Rvalue::Aggregate(ty, cells), node);
    }

    /// The text of the item `node` of a row, in a local the row's builder moves it out of. Text
    /// made for the row, such as `name.upper()`, moves in; any other `str` is copied, so its
    /// variable stays usable.
    pub(crate) fn cell(&mut self, node: NodeId) -> Local {
        let ty = self.ty(node);
        let made = matches!(
            self.tree.kind(node),
            SyntaxKind::Call | SyntaxKind::FormattedString
        );
        let text = Type::new(self.db, TypeKind::Str);
        let cell = self.temporary(text, node);
        if ty == text && (made || self.is_literal(node)) {
            let value = self.operand(node);
            self.assign(Place::from(cell), Rvalue::Use(value), node);
        } else {
            let from = self.borrow(node);
            self.cell_text(&Place::from(cell), from, ty, node);
        }
        self.drop_later(cell);
        cell
    }

    /// The text of the cell at `from`, of type `ty`, as a new `str` in `place`.
    fn cell_text(&mut self, place: &Place, from: Place, ty: Type<'db>, node: NodeId) {
        let value = match ty.kind(self.db) {
            TypeKind::None => {
                return self.assign(place.clone(), Rvalue::Format(Vec::new()), node);
            }
            &TypeKind::Optional(value) => value,
            _ => {
                let piece = Piece::Value(from, FormatSpec::default());
                return self.assign(place.clone(), Rvalue::Format(vec![piece]), node);
            }
        };
        let present = Place::from(self.temporary(self.boolean_type(), node));
        self.assign(present.clone(), Rvalue::IsPresent(from.clone()), node);
        let (then, otherwise, join) = (self.new_block(), self.new_block(), self.new_block());
        let condition = Operand::Copy(present);
        self.terminate(
            TerminatorKind::Branch {
                condition,
                then,
                otherwise,
            },
            node,
        );
        self.start(then);
        self.cell_text(place, from.project(Projection::Value), value, node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(otherwise);
        self.assign(place.clone(), Rvalue::Format(Vec::new()), node);
        self.terminate(TerminatorKind::Goto(join), node);
        self.start(join);
    }

    /// The place of the rows of text a `csv` writer takes, of type `to`, made from `argument`
    /// when that has another type: the cells of a `list[f64]` or a tuple, the rows of a list of
    /// tuples, or what `zip(names, masses)` or `d.items()` gives. `None` when `argument` is
    /// passed as it is. The checker allows a list of another type for no other parameter.
    ///
    /// Cost: one pass over the cells, with a new `str` for each.
    pub(crate) fn rows_of_text(&mut self, argument: NodeId, to: Type<'db>) -> Option<Place> {
        let &TypeKind::List(row) = to.kind(self.db) else {
            return None;
        };
        let holds_rows = match row.kind(self.db) {
            TypeKind::Str | TypeKind::Dict { .. } => true,
            TypeKind::List(cell) => matches!(cell.kind(self.db), TypeKind::Str),
            _ => false,
        };
        if !holds_rows {
            return None;
        }
        let made = if self.is_loop_call(argument) {
            self.walked_rows(argument, to, row)?
        } else {
            let from = self.ty(argument);
            let lists = matches!(
                from.kind(self.db),
                TypeKind::Tuple(_)
                    | TypeKind::List(_)
                    | TypeKind::Array { .. }
                    | TypeKind::Fixed { .. }
            );
            if from == to || !lists {
                return None;
            }
            let place = self.borrow(argument);
            self.written_list(&place, from, (to, row), argument)
        };
        self.drop_later(made);
        Some(Place::from(made))
    }

    /// The rows the loop call `argument` gives, as a new list of type `to` with items `row`.
    fn walked_rows(&mut self, argument: NodeId, to: Type<'db>, row: Type<'db>) -> Option<Local> {
        let made = self.temporary(to, argument);
        let list = Place::from(made);
        self.assign(list.clone(), Rvalue::Aggregate(to, Vec::new()), argument);
        let append = &mut |builder: &mut Self, from: Place, found| {
            builder.append_written(&list, &from, found, row, argument);
        };
        let pass = &mut |builder: &mut Self, next, _| {
            builder.terminate(TerminatorKind::Goto(next), argument);
        };
        if self.is_dict_loop(argument) {
            self.dict_entries(argument, argument, append, pass);
        } else {
            let walk = self.walk(argument, false)?;
            self.walk_loop((argument, argument, argument), &walk, append, pass);
        }
        Some(made)
    }

    /// A new list of type `to` with items of type `item`, each written from an item of the list,
    /// tuple or array of one dimension at `from`, of type `ty`.
    fn written_list(
        &mut self,
        from: &Place,
        ty: Type<'db>,
        (to, item): (Type<'db>, Type<'db>),
        node: NodeId,
    ) -> Local {
        let made = self.temporary(to, node);
        let list = Place::from(made);
        self.assign(list.clone(), Rvalue::Aggregate(to, Vec::new()), node);
        let element = match ty.kind(self.db) {
            TypeKind::Tuple(items) => {
                for (field, &found) in (0u32..).zip(items) {
                    let at = from.clone().project(Projection::Field(field));
                    self.append_written(&list, &at, found, item, node);
                }
                return made;
            }
            TypeKind::List(element)
            | TypeKind::Array { element, .. }
            | TypeKind::Fixed { element, .. } => *element,
            _ => {
                self.unsupported(node, "a row of this type");
                return made;
            }
        };
        let limit = self.temporary(self.int_type(), node);
        let length = self.length(from, ty, 0, node);
        self.assign(Place::from(limit), Rvalue::Use(length), node);
        self.counted_loop(
            node,
            (node, limit),
            &mut |builder, counter| {
                let at = from.clone().project(Projection::Index(vec![counter]));
                builder.append_written(&list, &at, element, item, node);
            },
            &mut |builder, next, _| builder.terminate(TerminatorKind::Goto(next), node),
        );
        made
    }

    /// Appends the value at `from`, of type `ty`, to `list` as an `item`: a cell's text, or a row.
    fn append_written(
        &mut self,
        list: &Place,
        from: &Place,
        ty: Type<'db>,
        item: Type<'db>,
        node: NodeId,
    ) {
        let value = match item.kind(self.db) {
            TypeKind::Str => {
                let cell = Place::from(self.temporary(item, node));
                self.cell_text(&cell, from.clone(), ty, node);
                Operand::Move(cell)
            }
            &TypeKind::List(cell) if ty != item => {
                Operand::Move(Place::from(self.written_list(from, ty, (item, cell), node)))
            }
            _ => self.copied_part(from.clone(), ty, node),
        };
        let nothing = Type::new(self.db, TypeKind::None);
        let done = Place::from(self.temporary(nothing, node));
        let arguments = vec![Argument::InOut(list.clone()), Argument::Owned(value)];
        self.builtin_call(Builtin::Append, arguments, done, node);
    }
}
