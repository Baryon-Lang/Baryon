//! Stacking frames (decision 0045, roadmap 3.13.9): `concat([first, second])`, the rows of
//! the first frame, then those of the second, and so on.
//!
//! The frames have one schema: the same columns, in the same order, with the same types.
//! The compiler checks that, so no column of the result has a missing value, and the result
//! has the type of the first frame. The frames are written out in a list, since each is
//! read where it stands and none is moved.
//!
//! Two forms take frames with other columns (roadmap 4.2.6.20), and say so in the program, so
//! that a misspelled column is still found without them. `join="outer"` keeps every column, with
//! `None`, or NaN for one with a unit, in the rows of a frame that lacks it, and `join="inner"`
//! the columns all frames have. `axis=1` puts the frames side by side.

use super::calls::Arguments;
use super::{Body, relations};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Column, Type, TypeKind};

/// How `concat` puts its frames together.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stack {
    /// Rows under rows, of frames of one schema.
    Rows,
    /// Rows under rows, with every column that any frame has: `join="outer"`.
    AnyColumn,
    /// Rows under rows, with the columns that every frame has: `join="inner"`.
    CommonColumns,
    /// Column beside column, of frames of one length: `axis=1`.
    Beside,
}

impl<'db> Body<'db> {
    /// The call `node` of the built-in `concat`: the type of the first frame of its list,
    /// after checking that every other frame has the same columns.
    pub(super) fn frame_concat(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let form = self.stack_form(arguments);
        let (list, form) = match (arguments.positional.as_slice(), form) {
            (&[list], Some(form)) if self.tree.kind(list) == SyntaxKind::List => (list, form),
            (&[list], Some(Stack::Rows)) if self.tree.kind(list) != SyntaxKind::Keyword => {
                return self.listed_frames(node, list);
            }
            _ => return self.stack_misused(node, arguments),
        };
        let frames: Vec<NodeId> = self.tree.children_with(list, Role::Item).collect();
        if frames.is_empty() {
            return self.lowerer.error(
                list,
                "`concat` needs at least one frame to stack",
                "no frames",
                None,
            );
        }
        if form != Stack::Rows {
            return self.stacked_columns(node, &frames, form);
        }
        let mut first: Option<Type<'db>> = None;
        let mut complete = true;
        for frame in frames {
            let found = self.expression(frame, first);
            if relations::is_open(self.db, found) {
                complete = false;
                continue;
            }
            let TypeKind::DataFrame { columns, .. } = found.kind(self.db) else {
                let message = format!("`concat` stacks frames, found `{}`", self.show(found));
                self.lowerer
                    .error(frame, &message, "not a `DataFrame`", None);
                complete = false;
                continue;
            };
            let Some(first) = first else {
                first = Some(found);
                continue;
            };
            let TypeKind::DataFrame {
                columns: wanted, ..
            } = first.kind(self.db)
            else {
                continue;
            };
            if columns != wanted {
                let message = format!(
                    "`concat` stacks frames of one schema: this frame is `{}`, the first is `{}`",
                    self.show(found),
                    self.show(first)
                );
                let mut hint = "give the frames the same columns, in one order and of one type, \
                                with `df[[...]]`, `rename` or `assign` first"
                    .to_owned();
                // Another type is no matter for `join=`, which the hint then leaves out.
                let kept = |column: &Column<'db>| {
                    let same = |other: &&Column<'db>| other.name == column.name;
                    let other = wanted.iter().find(same);
                    other.is_none_or(|other| other.element == column.element)
                };
                if columns.iter().all(kept) {
                    hint.push_str(
                        "; or say `join=\"outer\"` to keep every column, with gaps, or \
                         `join=\"inner\"` to keep those all frames have",
                    );
                }
                self.lowerer
                    .error(frame, &message, "other columns", Some(&hint));
                complete = false;
            }
        }
        match first {
            Some(first) if complete => first,
            _ => self.lowerer.unknown(),
        }
    }

    /// The type of the frame that `concat(list)`, the call `node`, makes of `list`, a list the
    /// program has made: that of its elements, which are of one schema. The list is read, not
    /// taken.
    fn listed_frames(&mut self, node: NodeId, list: NodeId) -> Type<'db> {
        let found = self.expression(list, None);
        if relations::is_open(self.db, found) {
            return self.lowerer.unknown();
        }
        if let &TypeKind::List(frame) = found.kind(self.db)
            && let TypeKind::DataFrame { columns, .. } = frame.kind(self.db)
        {
            let held =
                |column: &&Column<'db>| matches!(column.element.kind(self.db), TypeKind::Struct(_));
            let Some(column) = columns.iter().find(held) else {
                return frame;
            };
            let message = format!(
                "`concat` of a list made by the program cannot stack the column `{}`, which holds \
                 `{}`, yet",
                column.name,
                self.show(column.element)
            );
            let hint = "write the frames out, `concat([first, second])`, or drop the column first";
            return self
                .lowerer
                .error(node, &message, "not built yet", Some(hint));
        }
        let message = format!(
            "`concat` takes a list of frames, found `{}`",
            self.show(found)
        );
        let hint = "for example `concat([january, february])`, or `concat(frames)` with \
                    `frames: list[DataFrame[Trade]]`";
        self.lowerer
            .error(list, &message, "not a list of frames", Some(hint))
    }

    /// Reports a call `node` of `concat` whose `arguments` are not the frames written out in a
    /// list and the keywords it takes.
    fn stack_misused(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        // The frames of a list are read here too, so that none is reported as moved.
        let given = arguments.positional.iter().copied();
        let given = given.chain(arguments.keywords.iter().map(|&(_, value)| value));
        for argument in given.collect::<Vec<_>>() {
            if self.tree.kind(argument) == SyntaxKind::List {
                let frames: Vec<NodeId> = self.tree.children_with(argument, Role::Item).collect();
                for frame in frames {
                    self.expression(frame, None);
                }
            } else {
                self.expression(argument, None);
            }
        }
        let labelled =
            |&(keyword, _): &(NodeId, NodeId)| self.tree.text(keyword, self.text) == "keys";
        let hint = if arguments.keywords.iter().any(labelled) {
            "to say which frame a row came from, give each frame a column that says so \
             first, with `assign`"
        } else {
            "for example `concat([january, february])`, with `join=\"outer\"` or \
             `join=\"inner\"` for frames of other columns, or `axis=1` to put them side \
             by side"
        };
        self.lowerer.error(
            node,
            "`concat` takes a list of frames to stack, written out for `join=` or `axis=`",
            "wrong arguments",
            Some(hint),
        )
    }

    /// How the call of `concat` with `arguments` stacks, from its `axis=` and `join=`, written
    /// out since the result's columns depend on them, or `ignore_index=`, which changes nothing.
    /// `None` for any other argument.
    fn stack_form(&self, arguments: &Arguments) -> Option<Stack> {
        let mut form = Stack::Rows;
        for &(keyword, value) in &arguments.keywords {
            let written = self.tree.text(value, self.text);
            form = match (self.tree.text(keyword, self.text), written) {
                // A frame has no labels for its rows, so theirs are always counted afresh.
                ("ignore_index", "True" | "False") | ("axis", "0") => form,
                ("axis", "1") if form == Stack::Rows => Stack::Beside,
                ("join", _) if form == Stack::Rows => match self.literal_text(value)? {
                    "outer" => Stack::AnyColumn,
                    "inner" => Stack::CommonColumns,
                    _ => return None,
                },
                _ => return None,
            };
        }
        Some(form)
    }

    /// The type of the frame that `concat`, the call `node`, makes of `frames` whose columns may
    /// differ, as `form` says. The columns are in the order in which the frames first have
    /// them, as in pandas.
    fn stacked_columns(&mut self, node: NodeId, frames: &[NodeId], form: Stack) -> Type<'db> {
        let mut found: Vec<&'db [Column<'db>]> = Vec::with_capacity(frames.len());
        for &frame in frames {
            let ty = self.expression(frame, None);
            if relations::is_open(self.db, ty) {
                continue;
            }
            if let TypeKind::DataFrame { columns, .. } = ty.kind(self.db) {
                found.push(columns);
            } else {
                let message = format!("`concat` stacks frames, found `{}`", self.show(ty));
                self.lowerer
                    .error(frame, &message, "not a `DataFrame`", None);
            }
        }
        if found.len() < frames.len() {
            return self.lowerer.unknown();
        }
        let mut columns: Vec<Column<'db>> = Vec::new();
        for (&frame, held) in frames.iter().zip(&found) {
            for column in *held {
                let earlier = columns.iter_mut().find(|other| other.name == column.name);
                let Some(earlier) = earlier else {
                    columns.push(column.clone());
                    continue;
                };
                if form == Stack::Beside {
                    let message =
                        format!("two of the frames have a column named `{}`", column.name);
                    let hint = "rename one first, with `rename(columns={...})`, or leave it out \
                                with `drop(columns=...)`";
                    return self.lowerer.error(
                        frame,
                        &message,
                        "one name for two columns",
                        Some(hint),
                    );
                }
                let plain = |ty: Type<'db>| match *ty.kind(self.db) {
                    TypeKind::Optional(element) => element,
                    _ => ty,
                };
                if plain(earlier.element) != plain(column.element) {
                    let message = format!(
                        "the column `{}` is `{}` in this frame and `{}` in one before it",
                        column.name,
                        self.show(column.element),
                        self.show(earlier.element)
                    );
                    let hint = "make the two one type first, with `assign`";
                    return self
                        .lowerer
                        .error(frame, &message, "another type", Some(hint));
                }
                if matches!(column.element.kind(self.db), TypeKind::Optional(_)) {
                    earlier.element = column.element;
                }
            }
        }
        let has = |frame: &[Column<'db>], name: &str| frame.iter().any(|held| held.name == name);
        if form == Stack::CommonColumns {
            columns.retain(|column| found.iter().all(|frame| has(frame, &column.name)));
        }
        if form == Stack::AnyColumn {
            for column in &mut columns {
                if found.iter().all(|frame| has(frame, &column.name)) {
                    continue;
                }
                if let TypeKind::Struct(_) = column.element.kind(self.db) {
                    let message = format!(
                        "the column `{}`, which holds `{}`, is not in every frame",
                        column.name,
                        self.show(column.element)
                    );
                    let hint = "a missing time or position has no value to stand for it: use \
                                `join=\"inner\"`, or leave the column out with `drop(columns=...)`";
                    return self
                        .lowerer
                        .error(node, &message, "would have gaps", Some(hint));
                }
                column.element = self.with_gaps(column.element);
            }
        }
        if columns.is_empty() {
            return self.lowerer.error(
                node,
                "the frames have no column in common",
                "no columns",
                Some("`join=\"outer\"` keeps every column"),
            );
        }
        Type::new(self.db, TypeKind::DataFrame { columns, row: None })
    }
}
