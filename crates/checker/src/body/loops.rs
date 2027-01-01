//! Loops over collections (language reference, "Values and references", "Loops over
//! collections"). `for v in values:` borrows `values` for the whole loop, so the body cannot
//! change it: no `append`, no assignment to it or its elements. When the elements are not a
//! copy type, `v` borrows each one for one pass, so it cannot be changed or moved either:
//!
//! ```text
//! error: `values` cannot be changed while a loop goes over it
//!  --> stats.byn:3:9
//!   |
//! 3 |         values.append(v * 2.0)
//!   |         ^^^^^^ changed here
//!  ::: stats.byn:2:14
//!   |
//! 2 |     for v in values:
//!   |              ------ the loop goes over `values` here
//!   = note: loop over a copy instead: `for v in values.copy():`
//! ```

use super::Body;
use database::Definition;
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

/// A `for` loop the body being checked is inside.
pub(super) struct Loop {
    /// The collections it goes over that are places, such as `atoms.forces`: the iterator
    /// itself, or each sequence `enumerate`, `zip` and `reversed` wrap, however nested. A loop
    /// over a temporary, such as `range(n)`, borrows no collection.
    collections: Vec<NodeId>,
    /// The expression it goes over, a place or a temporary such as `words(3)`. A borrowed
    /// element belongs to it either way: the loop frees a temporary, elements included, when
    /// it ends.
    iterator: NodeId,
    /// The loop variables that borrow an element, or a part of one, that is not a copy type:
    /// `v` in `for v in names:`, `name` in `for name, mass in species:`, each with its `Name`
    /// node in the target, where its borrow ends.
    pub(super) elements: Vec<(NodeId, NodeId)>,
    /// Those of them that hold a character of a `str`, which keeping copies (the
    /// `loop_characters` module).
    pub(super) characters: Vec<NodeId>,
}

impl<'db> Body<'db> {
    /// `for target in iterator:` and its `else`: the body runs any number of times, with the
    /// collection and, for elements that are not copy types, the element borrowed. A loop
    /// over `prange` or `simd` is also checked as a parallel or vector loop (the `parallel`
    /// module). Returns whether the loop can end and the code after it run.
    pub(super) fn for_statement(&mut self, statement: NodeId) -> bool {
        let iterator = self.tree.child(statement, Role::Iterator);
        self.iterating = Some(statement);
        let element = match iterator {
            Some(iterator) => self.iteration(iterator),
            None => self.lowerer.unknown(),
        };
        self.iterating = None;
        let lines = iterator.is_some_and(|iterator| {
            let numbered = self.numbered_sequence(statement, iterator);
            self.file_loop(statement, numbered.unwrap_or(iterator))
        });
        // A row of a frame is a new struct on each pass, so the loop variable owns it too, as
        // it owns each value a class's `__next__` returns (decision 0053).
        let rows = iterator.and_then(|iterator| self.rows_receiver(iterator));
        let owned = lines
            || rows.is_some()
            || self.user_loops.contains(&statement)
            || iterator.is_some_and(|iterator| self.is_text_literal(iterator));
        let collections = iterator
            .map(|iterator| self.loop_collections(iterator))
            .unwrap_or_default();
        let parallel = iterator.is_some_and(|iterator| {
            self.loop_kind(iterator)
                .is_some_and(|kind| self.enter_parallel(statement, iterator, kind))
        });
        let ends = self.repeated(statement, iterator.unwrap_or(statement), |body| {
            let target = body.tree.child(statement, Role::Target);
            if let Some(target) = target {
                body.bind_loop_target(target, element, &collections, iterator.unwrap_or(statement));
            }
            // A line read from a file is a new `str` the loop variable owns, and a character of
            // a string literal lives as long as the program (decision 0022), so neither
            // borrows anything.
            let borrowed = if owned {
                Vec::new()
            } else {
                body.borrowed_elements(target, element)
            };
            body.loops.push(Loop {
                collections: collections.clone(),
                iterator: iterator.unwrap_or(statement),
                elements: borrowed.clone(),
                characters: body.loop_characters(target, iterator),
            });
            let falls = body.block(statement, Role::Body);
            if falls {
                body.fetch_raises();
            }
            body.loops.pop();
            // The borrow ends with the loop (decision card, 2026-11-10): the variable holds
            // no element after it, so a read before a new assignment is an error, the `else`
            // block included.
            for (binding, name) in borrowed {
                body.state.moved.insert(binding, name);
                body.loop_ends.insert(name);
            }
            falls
        });
        if parallel {
            self.leave_parallel(statement);
            self.parallel_else(statement);
        }
        ends
    }

    /// Reports the `else` of the `prange` or `simd` loop `statement`: no `break` can end such a
    /// loop, so its `else` would always run and says nothing the next line does not.
    fn parallel_else(&mut self, statement: NodeId) {
        if let Some(first) = self.tree.child(statement, Role::Else) {
            self.lowerer.error(
                first,
                "a `prange` or `simd` loop cannot have an `else`",
                "in the loop's `else`",
                Some(
                    "no `break` can end such a loop early, so its `else` would always run; write \
                     these lines after the loop",
                ),
            );
        }
    }

    /// The list comprehension `node`, `[value for target in iterator if condition ...]`, and
    /// the type of its elements. Each `for` clause is checked as a `for` statement over its
    /// collection: the collection and a borrowed element stay borrowed for the clauses and the
    /// value inside it, and the passes repeat. The value is moved into the new list, so an
    /// element that is borrowed, `[w for w in words]` over a `list[str]`, is an error with the
    /// same fix as the loop's, `w.copy()`; otherwise two lists would own one string. Where a
    /// list is expected, its element type guides the value, as it guides a literal, so
    /// `[None if j == k else 2.5 for j in range(2)]` builds a `list[f64 | None]` (roadmap
    /// 1.9.309); a value of another type is not converted to it.
    pub(super) fn list_comprehension(
        &mut self,
        node: NodeId,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let hint = match expected.map(|ty| ty.kind(self.db)) {
            Some(&TypeKind::List(element)) => Some(element),
            _ => None,
        };
        let clauses: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        self.comprehension_clauses(&clauses, &mut |body| {
            let Some(value) = body.tree.child(node, Role::Value) else {
                return body.lowerer.unknown();
            };
            let ty = body.expression(value, hint);
            body.consume(value, ty);
            ty
        })
    }

    /// The `for` clauses `clauses` of a comprehension, the first outermost, then `inner`, which
    /// checks what the comprehension builds from each pass: a list's value, or a dict's key and
    /// value. Returns what `inner` returns.
    ///
    /// A comprehension may stand inside a `for` statement's iterator, `for x in [y for y in ys]`.
    /// Its clauses are not that statement's, so the statement is put aside while each clause's own
    /// iterator is checked: with it, an iterator class in a clause passed the check and stopped
    /// the build (roadmap 1.9.2083).
    pub(super) fn comprehension_clauses(
        &mut self,
        clauses: &[NodeId],
        inner: &mut dyn FnMut(&mut Self) -> Type<'db>,
    ) -> Type<'db> {
        let Some((&clause, rest)) = clauses.split_first() else {
            return inner(self);
        };
        let iterator = self.tree.child(clause, Role::Iterator);
        let statement = self.iterating.replace(clause);
        let element = match iterator {
            Some(iterator) => self.iteration(iterator),
            None => self.lowerer.unknown(),
        };
        self.iterating = statement;
        if let Some(iterator) = iterator.filter(|&iterator| self.is_prange(iterator)) {
            self.prange_in_comprehension(iterator);
        }
        let lines = iterator.is_some_and(|iterator| {
            let numbered = self.numbered_sequence(clause, iterator);
            self.file_loop(clause, numbered.unwrap_or(iterator))
        });
        // A row of a frame is a new struct on each pass, so the loop variable owns it too.
        let rows = iterator.and_then(|iterator| self.rows_receiver(iterator));
        let owned = lines
            || rows.is_some()
            || self.user_loops.contains(&clause)
            || iterator.is_some_and(|iterator| self.is_text_literal(iterator));
        let collections = iterator
            .map(|iterator| self.loop_collections(iterator))
            .unwrap_or_default();
        let mut item = self.lowerer.unknown();
        self.repeated(clause, iterator.unwrap_or(clause), |body| {
            let target = body.tree.child(clause, Role::Target);
            if let Some(target) = target {
                body.bind_loop_target(target, element, &collections, iterator.unwrap_or(clause));
            }
            let borrowed = if owned {
                Vec::new()
            } else {
                body.borrowed_elements(target, element)
            };
            body.loops.push(Loop {
                collections: collections.clone(),
                iterator: iterator.unwrap_or(clause),
                elements: borrowed,
                characters: body.loop_characters(target, iterator),
            });
            let conditions: Vec<NodeId> =
                body.tree.children_with(clause, Role::Condition).collect();
            // A filter narrows what follows it, as an `if` around the value would, so
            // `[v + 1.0 for v in xs if v is not None]` reads each `v` as an `f64` (roadmap
            // 1.9.312).
            for condition in conditions {
                body.condition(Some(condition));
                let (yes, _) = body.facts(condition);
                body.assume(&yes);
            }
            item = body.comprehension_clauses(rest, inner);
            body.fetch_raises();
            body.loops.pop();
            true
        });
        item
    }

    /// The places a loop over `iterator` borrows: the receiver of a dict view, of `rows` or of
    /// a grouping, or the iterator itself, when it is a place; otherwise, when it is a call of
    /// the built-in `enumerate`, `zip` or `reversed`, the same for each of its sequences,
    /// looking through nested calls, since each pass reads those sequences as the bare loop
    /// would.
    fn loop_collections(&self, iterator: NodeId) -> Vec<NodeId> {
        let mut found = Vec::new();
        self.wrapped_places(iterator, &mut found);
        found
    }

    /// Adds to `found` the place a loop over `node` borrows, or the places among its sequences
    /// when it is a call of `enumerate`, `zip` or `reversed`.
    fn wrapped_places(&self, node: NodeId, found: &mut Vec<NodeId>) {
        let base = self
            .dict_view_receiver(node)
            .or_else(|| self.rows_receiver(node))
            .or_else(|| self.grouping_receiver(node))
            .unwrap_or(node);
        if self.tree.kind(base) == SyntaxKind::Conditional {
            // The loop goes over whichever branch runs, so it borrows either.
            for branch in self.branches(base) {
                self.wrapped_places(branch, found);
            }
        } else if self.place_root(base).is_some() || self.lending_conditional(base).is_some() {
            found.push(base);
        } else if ["enumerate", "zip", "reversed"]
            .iter()
            .any(|name| self.calls_builtin(base, name))
        {
            for sequence in self.arguments(base).positional {
                self.wrapped_places(sequence, found);
            }
        }
    }

    /// Reports `prange` as the iterator of a comprehension clause (chief designer, 2026-11-10): a
    /// parallel loop is a `for` statement, where the checker's sharing rules apply, so the error
    /// shows that form. A parallel map that fills the list in order could be added later without
    /// breaking code (roadmap idea I.41).
    fn prange_in_comprehension(&mut self, iterator: NodeId) {
        self.lowerer.error(
            iterator,
            "`prange` cannot be used in a comprehension",
            "a parallel loop must be a `for` statement",
            Some(
                "make the result first, then fill it in parallel: `for i in prange(n): out[i] = f(i)`",
            ),
        );
    }

    /// The variables `target` binds that borrow their part of an element of type `element`,
    /// rather than copy it, as lowering binds them: a name whose type is not a copy type, and,
    /// in a tuple target such as `name, mass`, each part the same way. Each comes with the
    /// `Name` node in the target that binds it.
    fn borrowed_elements(
        &self,
        target: Option<NodeId>,
        element: Type<'db>,
    ) -> Vec<(NodeId, NodeId)> {
        let mut borrowed = Vec::new();
        if let Some(target) = target {
            self.borrowed_parts(target, element, &mut borrowed);
        }
        borrowed
    }

    /// Appends to `borrowed` the variables the target `target` binds that borrow their part, of
    /// type `ty`, each with its `Name` node in the target.
    fn borrowed_parts(&self, target: NodeId, ty: Type<'db>, borrowed: &mut Vec<(NodeId, NodeId)>) {
        if !self.moves(ty) {
            return;
        }
        match (self.tree.kind(target), ty.kind(self.db)) {
            (SyntaxKind::Name, _) => {
                if let Some(&Definition::Local(binding)) = self.lowerer.definition(target) {
                    borrowed.push((binding, target));
                }
            }
            (SyntaxKind::Tuple | SyntaxKind::List, TypeKind::Tuple(items)) => {
                let parts: Vec<NodeId> = self.tree.children_with(target, Role::Item).collect();
                for (part, &item) in parts.into_iter().zip(items) {
                    self.borrowed_parts(part, item, borrowed);
                }
            }
            (SyntaxKind::Tuple | SyntaxKind::List, &TypeKind::List(element)) => {
                for part in self.tree.children_with(target, Role::Item) {
                    self.borrowed_parts(part, element, borrowed);
                }
            }
            _ => {}
        }
    }

    /// Reports the place `node` being changed or moved, as `verb` says, when an enclosing
    /// loop borrows it, and returns whether it did.
    pub(super) fn borrowed_by_loop(&mut self, node: NodeId, verb: &str) -> bool {
        let Some(root) = self.place_root(node) else {
            return false;
        };
        let binding = match self.lowerer.definition(root) {
            Some(&Definition::Local(binding)) => Some(binding),
            _ => None,
        };
        let found = self.loops.iter().rev().find_map(|found| {
            if binding.is_some_and(|binding| {
                found
                    .elements
                    .iter()
                    .any(|&(element, _)| element == binding)
            }) {
                return Some((found.iterator, true));
            }
            found
                .collections
                .iter()
                // A narrowed field moved takes its whole variable, so it frees a collection
                // in another field of it (roadmap 1.9.1167, Neon's issue #1596).
                .find(|&&collection| {
                    self.overlaps(node, collection)
                        || verb == "moved" && self.takes_whole(node, collection)
                })
                .map(|&collection| (collection, false))
        });
        let Some((collection, element)) = found else {
            return false;
        };
        let name = self.tree.text(root, self.text);
        let collection_name = self.tree.text(collection, self.text);
        let mut copied = (verb == "moved").then_some(node);
        let diagnostic = if !element && !self.overlaps(node, collection) {
            let moved = self.tree.text(node, self.text);
            Diagnostic::error(format!(
                "`{moved}` cannot be moved while a loop goes over `{collection_name}`"
            ))
            .with_primary(self.tree.span(node), "moved here")
            .with_secondary(
                self.tree.span(collection),
                format!("the loop goes over `{collection_name}` here"),
            )
            .with_note(format!(
                "`{name}` was narrowed from `None`, so moving a field of it takes all of `{name}`; \
                 move a copy instead: `{moved}.copy()`"
            ))
        } else if element {
            Diagnostic::error(format!(
                "`{name}` borrows an element of `{collection_name}`, so it cannot be {verb}"
            ))
            .with_primary(self.tree.span(node), format!("{verb} here"))
            .with_note(if verb == "moved" {
                let moved = self.tree.text(node, self.text);
                let part = if node == root { "element" } else { "value" };
                let copy = self.line_with(node, &format!("{moved}.copy()"));
                format!("to keep the {part}, keep a copy: `{copy}`")
            } else if self.place_root(collection).is_none() {
                format!("work on a copy: `{name}.copy()`")
            } else {
                format!(
                    "work on a copy, `{name}.copy()`, or, to change the element, loop over the indices, `for i in range(len({collection_name})):`, and use `{collection_name}[i]`"
                )
            })
        } else {
            Diagnostic::error(format!(
                "`{collection_name}` cannot be {verb} while a loop goes over it"
            ))
            .with_primary(self.tree.span(node), format!("{verb} here"))
            .with_secondary(
                self.tree.span(collection),
                format!("the loop goes over `{collection_name}` here"),
            )
            .with_note(if self
                .typed
                .expression(collection)
                .is_some_and(|ty| self.dunder_method(ty, "__next__").is_some())
            {
                format!(
                    "the loop calls `__next__` on `{collection_name}` on each pass; change it before or after the loop (decision 0053)"
                )
            } else if self.is_file(collection) {
                format!(
                    "read the lines first, then loop over them: `for line in {collection_name}.readlines():`"
                )
            } else if self.tree.kind(node) == SyntaxKind::Subscript && self.has_indices(collection) {
                format!("loop over the indices instead: `for i in range(len({collection_name})):`")
            } else {
                // `xs.remove(x)` or `xs.append(x)`: indices would run past the end of a list
                // that shrinks, and a dict has none.
                let copy = format!("{collection_name}.copy()");
                copied = Some(collection);
                format!(
                    "loop over a copy instead: `{}`",
                    self.line_with(collection, &copy)
                )
            })
        };
        self.lowerer.diagnostics.push(diagnostic);
        if let Some(copied) = copied {
            self.offer_copy(copied);
        }
        true
    }

    /// Binds a `for` statement's or a comprehension clause's `target` to `element`. A target
    /// that stores into a place, `for k, d[k + 1] in d.items()` or `[k for k, d[k + 1] in
    /// d.items()]`, is checked against the loop's own `collections` too, as the same store in
    /// the body is: it would change what the loop goes over (issues #972 and #1011).
    fn bind_loop_target(
        &mut self,
        target: NodeId,
        element: Type<'db>,
        collections: &[NodeId],
        iterator: NodeId,
    ) {
        let stores = self.stores_into_place(target);
        if stores {
            self.loops.push(Loop {
                collections: collections.to_vec(),
                iterator,
                elements: Vec::new(),
                characters: Vec::new(),
            });
        }
        self.bind(target, element, None);
        if stores {
            self.loops.pop();
        }
    }

    /// Whether the loop target `target` stores into a place, as `d[k]` or `p.x` does, rather
    /// than only binding names, `k` or `(k, v)`.
    pub(super) fn stores_into_place(&self, target: NodeId) -> bool {
        match self.tree.kind(target) {
            SyntaxKind::Name => false,
            SyntaxKind::Tuple | SyntaxKind::List => self
                .tree
                .children_with(target, Role::Item)
                .any(|item| self.stores_into_place(item)),
            _ => true,
        }
    }

    /// Whether `node` is a string literal, `"aeiou"`, whose characters are never freed
    /// (decision 0022), so a loop over it lends nothing that can dangle.
    fn is_text_literal(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::StringLiteral
    }

    /// Whether the expression `node` was typed as a `File`, whose loop reads it line by line.
    fn is_file(&self, node: NodeId) -> bool {
        matches!(
            self.typed.expression(node).map(|ty| ty.kind(self.db)),
            Some(TypeKind::Standard(types::StandardType::File))
        )
    }

    /// Whether the expression `node` was typed as a list or an array, whose elements a loop can
    /// also reach by index; a `dict` has keys instead.
    fn has_indices(&self, node: NodeId) -> bool {
        matches!(
            self.typed.expression(node).map(|ty| ty.kind(self.db)),
            Some(TypeKind::List(_) | TypeKind::Array { .. } | TypeKind::Fixed { .. })
        )
    }

    /// Records `node`, a place a library function writes through, `hdr[key]` or `f["g"]`, as a
    /// write of every parallel loop around it. Its root is changed by the call, but the
    /// parallel-loop rule reads writes off the places it visits, which are these (roadmap
    /// 1.9.1190, Neon's issue #1640): before, `hdr[f"K{i}"] = v` in a `prange` loop read as a
    /// read, and every iteration wrote one header at once.
    pub(super) fn written_through(&mut self, node: NodeId) {
        for parallel in &mut self.parallel {
            parallel.writes.insert(node);
        }
    }

    /// The checks every change of the place `node` gets, whoever owns it: the statement's
    /// claim, a parallel loop's write, and a loop or capture that borrows it. `true` when one
    /// was reported or `node` is no place, so nothing more is checked. A field store on
    /// `self` inside `__init__` gets these alone (roadmap 1.9.1161), since `self` is being
    /// built there and is no read-only parameter.
    pub(super) fn change_unlent(&mut self, node: NodeId) -> bool {
        self.claimed.push((node, true));
        self.reached_through(node);
        // Changing a conditional is reported by lowering as not built yet (roadmap 1.9.24),
        // which says more than the lending error of the `conditionals` module would.
        if self.tree.kind(node) == SyntaxKind::Conditional {
            self.kept.insert(node);
        }
        if self.environ_changed(node)
            || self.class_item_changed(node)
            || self.loop_variable_changed(node)
        {
            return true;
        }
        // A `simd` loop inside a `prange` loop: the write counts for both.
        for parallel in &mut self.parallel {
            parallel.writes.insert(node);
        }
        if self.place_root(node).is_none() {
            return true;
        }
        self.borrowed_by_loop(node, "changed")
            || self.borrowed_by_capture(node, "changed")
            || self.lent_to_capture(node, "changed")
    }
}
