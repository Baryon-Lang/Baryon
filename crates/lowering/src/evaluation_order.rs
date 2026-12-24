//! The order the parts of an expression are computed in: left to right, as Python computes
//! them and as the checker follows a move or an error through them (the reference's "Errors":
//! "a call computes its arguments left to right").
//!
//! A user function's call computes its arguments in source order (the `calls` module). The
//! lowering of a built-in, though, reads its arguments in whatever order it needs them:
//! `list.append` computes the value before the list it changes, a slice its step before its
//! start, `print` its `flush=` after the rest. When an argument read early moved a variable and
//! one read later raised, the handler of that error saw the variable alive, as the checker
//! does, and freed it a second time (roadmap 1.9.1135 to 1.9.1145).
//!
//! So before a built-in's call is lowered, every part of its arguments that runs code, a call, a
//! struct's operator or a library's subscript (each of which calls a function), or an element or
//! slice that calls one, is computed first, in source order: an element or field into the place it
//! names, anything else into a temporary. The lowering then reads those parts as it would read any
//! expression, and finds them computed. A part that runs no code, a variable or a constant, moves
//! where the built-in uses it, later than its place in the source, which is safe: the checker takes
//! it as moved from where it is written. A part that runs no code but may panic, an index, a key,
//! an operation or a comparison, is computed in its place too when a call comes after it, so it
//! panics before that call runs, as in Python (roadmap 1.9.478 and 1.9.479). A conditional, an
//! `and`, an `or` or a comprehension is computed whole, so its guards still guard.
//!
//! Displays, arithmetic and element-wise calls are not computed whole: built-ins read into
//! them, `DataFrame({"a": f()})` takes the dictionary's entries one by one and `sqrt(a + g())`
//! fuses the arithmetic, so their own parts are computed in their place instead. A lambda or a
//! generator is not computed at all, since its code runs later, and neither is a chain of
//! comparisons or `and` or `or` inside out, since each may stop before its last part.

use crate::builder::Builder;
use mir::{Local, Place};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Callee, Type, TypeKind};

/// A part of an expression computed before the lowering that reads it.
#[derive(Clone, Debug)]
pub(crate) enum Evaluated {
    /// An element or field, by the place it names, its indices computed and checked.
    Place(Place),
    /// A value, by the temporary that holds it; a read moves or copies it from there.
    Value(Local),
}

impl<'db> Builder<'db> {
    /// Computes the arguments of the built-in call `node` in source order, as the module says,
    /// the assigned value first where `node` is an assignment's target, and gives the nodes
    /// computed, for [`forget_evaluated`](Self::forget_evaluated) once the
    /// call is lowered. A call of a user function, a constructor or a value computes its
    /// arguments in order itself, and gets nothing here, unless it is an assignment's target,
    /// whose assigned value comes first.
    pub(crate) fn evaluate_arguments(&mut self, node: NodeId) -> Vec<NodeId> {
        let Some(call) = self.typed.call(node) else {
            return Vec::new();
        };
        let arguments: Vec<NodeId> = call.arguments.iter().flatten().map(|key| key.0).collect();
        // An assignment the checker records as a call at its target subscript, a built-in's,
        // `f.attrs[name] = values`, or a library function's, `header[key] = value`, has the
        // assigned value outside the target. Python computes that value first, then the
        // target (roadmap 1.9.1143, 1.9.1179): a library function would compute its
        // arguments in source order, the target's first, and the checker follows Python.
        let span = self.tree.span(node);
        let (target, value): (Vec<NodeId>, Vec<NodeId>) =
            arguments.into_iter().partition(|&argument| {
                let inner = self.tree.span(argument);
                span.start() <= inner.start() && inner.end() <= span.end()
            });
        if !matches!(call.callee, Callee::Builtin(_)) && value.is_empty() {
            return Vec::new();
        }
        let mut evaluated = self.evaluate_in_order(&value);
        evaluated.extend(self.evaluate_in_order(&target));
        evaluated
    }

    /// Computes the parts of `nodes` that run code in source order, as the module says, and
    /// gives the nodes computed.
    pub(crate) fn evaluate_in_order(&mut self, nodes: &[NodeId]) -> Vec<NodeId> {
        let mut parts = Vec::new();
        for &node in nodes {
            self.code_parts(node, &mut parts);
        }
        parts.sort_by_key(|&part| self.tree.span(part).start());
        parts.dedup();
        // A part that only may panic matters before a later call alone: after the last one,
        // nothing it could run ahead of is left.
        let last_call = parts.iter().rposition(|&part| self.runs_code(part));
        parts.truncate(last_call.map_or(0, |last| last + 1));
        parts.retain(|part| !self.evaluated.contains_key(part));
        for &part in &parts {
            self.evaluate_early(part);
        }
        parts
    }

    /// Computes the indices in the place `target`, `next()` in `items[next()].x`, from the
    /// outermost value inwards, so the place can be read and then written without computing
    /// them twice, and gives the nodes computed, for [`forget_evaluated`](Self::forget_evaluated).
    /// A variable or a constant is read where it is.
    pub(crate) fn compute_indices(&mut self, target: NodeId) -> Vec<NodeId> {
        let mut indices = Vec::new();
        let mut place = target;
        while let Some(value) = self.tree.child(place, Role::Value) {
            if let Some(index) = self.tree.child(place, Role::Index) {
                let parts: Vec<NodeId> = match self.tree.kind(index) {
                    SyntaxKind::Tuple => self.tree.children(index).collect(),
                    _ => vec![index],
                };
                indices.extend(parts.into_iter().rev());
            }
            place = value;
        }
        indices.reverse();
        indices.retain(|&index| self.runs_code(index) && !self.evaluated.contains_key(&index));
        for &index in &indices {
            self.evaluate_early(index);
        }
        indices
    }

    /// Computes the value the place `target` starts from, `load()` in `load().speeds[next()]`,
    /// when it is no variable, then its [indices](Self::compute_indices), so the place can be
    /// read and then written with each call run once (roadmap 1.9.2237). Gives the nodes computed.
    pub(crate) fn compute_target(&mut self, target: NodeId) -> Vec<NodeId> {
        let mut root = target;
        while let Some(value) = self.tree.child(root, Role::Value) {
            root = value;
        }
        let mut computed = Vec::new();
        if !matches!(
            self.tree.kind(root),
            SyntaxKind::Name | SyntaxKind::Conditional
        ) && !self.evaluated.contains_key(&root)
        {
            self.evaluate_early(root);
            computed.push(root);
        }
        computed.extend(self.compute_indices(target));
        computed
    }

    /// Forgets the parts [`evaluate_in_order`](Self::evaluate_in_order) computed, once the
    /// expression that reads them is lowered: lowering may build the same node again on
    /// another path.
    pub(crate) fn forget_evaluated(&mut self, parts: &[NodeId]) {
        for part in parts {
            self.evaluated.remove(part);
        }
    }

    /// The place a computed part `node` is read from: the element it names, or its temporary.
    /// A part read through a substitution, the value inside `x` in `x in xs` where `x` may be
    /// `None`, is read from that substitute instead.
    pub(crate) fn evaluated_place(&self, node: NodeId) -> Option<Place> {
        if self.substitutes(node) {
            return None;
        }
        match self.evaluated.get(&node)? {
            Evaluated::Place(place) => Some(place.clone()),
            &Evaluated::Value(local) => Some(Place::from(local)),
        }
    }

    /// Writes `node` into `place`, converted to `to`, where it was or must be computed in
    /// order first, and gives `false` where [`write`](Self::write) is to lower it as usual. A
    /// part computed early is moved or copied from its temporary. A comparison, `key in table`
    /// or `name == texts`, an element-wise call and arithmetic on arrays have their operands
    /// computed left to right first (roadmap 1.9.1136, 1.9.1139, 1.9.1141).
    pub(crate) fn write_early(&mut self, place: &Place, to: Type<'db>, node: NodeId) -> bool {
        if let Some(&Evaluated::Value(local)) = self.evaluated.get(&node)
            && !self.substitutes(node)
        {
            let ty = self.local_type(local);
            if !self.is_copy(ty) && self.body.lent.contains(&local) {
                self.unsupported(node, "lending a conditional expression here");
            }
            let operand = self.take(Place::from(local), ty);
            let (operand, ty) = self.through_union(operand, ty, to, node);
            let rvalue = self.coerce(operand, ty, to);
            self.assign(place.clone(), rvalue, node);
            return true;
        }
        if !self.reads_operands_out_of_order(node) {
            return false;
        }
        let operands: Vec<NodeId> = self.tree.children(node).collect();
        let evaluated = self.evaluate_in_order(&operands);
        if evaluated.is_empty() {
            return false;
        }
        self.write(place.clone(), to, node);
        self.forget_evaluated(&evaluated);
        true
    }

    /// Whether reads of `node` are substituted for now: `optional_containment` reads the value
    /// inside a `T | None` operand, which may have been computed early, after checking it is
    /// present.
    fn substitutes(&self, node: NodeId) -> bool {
        self.substituted
            .as_ref()
            .is_some_and(|(substituted, _)| *substituted == node)
    }

    /// Whether the lowering of `node` may read its operands in another order than the source's,
    /// so they are computed first: a comparison, whose lowering may read the right operand
    /// first, and an element-wise call or arithmetic on arrays, which is built as one tree and
    /// reads its arguments in the order of the parameters (roadmap 1.9.1141). A chain, `a < b <
    /// c`, stops at its first false link, so its operands are not all computed first.
    fn reads_operands_out_of_order(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Compare => self.tree.children(node).count() == 2,
            SyntaxKind::Call => self.is_element_call(node),
            SyntaxKind::BinaryOperation | SyntaxKind::UnaryOperation => {
                self.is_array(self.ty(node))
            }
            _ => false,
        }
    }

    /// Adds to `parts` the parts of `node` to compute early: `node` itself when it runs code
    /// and is read whole, or else its own parts, as the module says.
    fn code_parts(&self, node: NodeId, parts: &mut Vec<NodeId>) {
        match self.tree.kind(node) {
            SyntaxKind::Lambda | SyntaxKind::Generator => {}
            // An index, a key or an operation that may panic is computed in its place too,
            // so it panics before a later call runs, as in Python (roadmap 1.9.478 and
            // 1.9.479, the hunt's issues #1632 and #1641).
            _ if !self.runs_code(node) => self.panic_parts(node, parts),
            _ if self.is_hidden_call(node) => parts.push(node),
            // A field of a library's subscript, `f["x"].attrs`, is read where it is used, as
            // a library's handle has no value of its own: only the subscript runs early. So is
            // a unit, `q.to(u.m).unit`, which is known from its type.
            SyntaxKind::Attribute if self.reads_hidden_call(node) || self.is_unit(node) => {
                for child in self.tree.children(node) {
                    self.code_parts(child, parts);
                }
            }
            SyntaxKind::Compare if self.tree.children(node).count() > 2 => parts.push(node),
            SyntaxKind::List
            | SyntaxKind::Tuple
            | SyntaxKind::Set
            | SyntaxKind::Dictionary
            | SyntaxKind::DictionaryEntry
            | SyntaxKind::Keyword
            | SyntaxKind::Starred
            | SyntaxKind::DoubleStarred
            | SyntaxKind::Arguments
            | SyntaxKind::Comparator
            | SyntaxKind::Compare
            | SyntaxKind::BinaryOperation
            | SyntaxKind::UnaryOperation => {
                for child in self.tree.children(node) {
                    self.code_parts(child, parts);
                }
            }
            SyntaxKind::Call if self.is_element_call(node) => {
                for child in self.tree.children(node) {
                    self.code_parts(child, parts);
                }
            }
            // `d.items()`, `range(n)` and `zip(a, b)` have no value of their own: the loop that
            // `list` or `sorted` runs over one reads its parts (roadmap 1.7.66).
            SyntaxKind::Call if self.is_loop_call(node) => {
                for part in self.loop_call_parts(node) {
                    self.code_parts(part, parts);
                }
            }
            _ => parts.push(node),
        }
    }

    /// Whether `node` holds a call anywhere inside it, one that finds an element of a struct,
    /// `x[i]` (decision 0101), included.
    pub(crate) fn calls_within(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Call
            || self.is_class_element(node)
            || self
                .tree
                .children(node)
                .any(|child| self.calls_within(child))
    }

    /// Whether `target = value` computes the value before the target's place, as Python does:
    /// when the target holds a written call, or a [hidden call](Self::is_hidden_call), such as
    /// a property read, and the value any call, so the order shows when both print or panic
    /// (roadmap 1.9.2102). With no call in the value the target goes first: after a check for
    /// `None`, moving `n` frees its box, and `d[n.label] = n` would read the key from freed
    /// memory. The checker's `key_after_narrowed_move` refuses such a read by the same rule, so
    /// the two change together.
    pub(crate) fn value_before_target(&self, target: NodeId, value: NodeId) -> bool {
        self.calls_within(target)
            || self.hidden_call_within(target)
                && (self.calls_within(value) || self.hidden_call_within(value))
    }

    /// Whether `node` is or holds a [hidden call](Self::is_hidden_call).
    fn hidden_call_within(&self, node: NodeId) -> bool {
        self.is_hidden_call(node)
            || self
                .tree
                .children(node)
                .any(|child| self.hidden_call_within(child))
    }

    /// Whether computing `node` runs code: it holds a call, outside a lambda or a generator,
    /// whose code runs later, or a [hidden call](Self::is_hidden_call).
    fn runs_code(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Lambda | SyntaxKind::Generator => false,
            SyntaxKind::Call => true,
            _ if self.is_hidden_call(node) || self.is_class_element(node) => true,
            _ => self.tree.children(node).any(|child| self.runs_code(child)),
        }
    }

    /// Adds to `parts` the parts of `node`, which runs no code, that may panic, outside a
    /// lambda or a generator: each subscript, whose index or key may be missing, each
    /// operation and comparison, which may divide by zero, overflow or meet arrays of
    /// different lengths, and each conditional, `and`, `or` and comprehension, whose guards
    /// must run with what they guard (roadmap 1.9.478 and 1.9.479, issues #1632 and #1641).
    /// Only those parts are computed, not a display or a tuple that holds them, such as a
    /// shape's tuple.
    fn panic_parts(&self, node: NodeId, parts: &mut Vec<NodeId>) {
        match self.tree.kind(node) {
            SyntaxKind::Lambda | SyntaxKind::Generator => {}
            SyntaxKind::Subscript
            | SyntaxKind::BinaryOperation
            | SyntaxKind::UnaryOperation
            | SyntaxKind::Compare
            | SyntaxKind::Conditional
            | SyntaxKind::BooleanOperation
            | SyntaxKind::ListComprehension
            | SyntaxKind::SetComprehension
            | SyntaxKind::DictionaryComprehension => parts.push(node),
            _ => {
                for child in self.tree.children(node) {
                    self.panic_parts(child, parts);
                }
            }
        }
    }

    /// Whether `node` calls a function though it is not written as a call, so it is computed
    /// whole, in its place: a struct's operator or property read, which calls the struct's
    /// method (roadmap 1.9.1177, Neon's issue #1610), and a read through a library's subscript,
    /// `f["name"]` on an HDF5 file, `hdr["KEY"]` on a FITS header or `ds.variables["v"]`, which
    /// calls the library and may raise (roadmap 1.9.1178, Neon's issue #1612). So does a
    /// comparison of lists or tuples that calls the `__eq__` of their items (issue #2525).
    fn is_hidden_call(&self, node: NodeId) -> bool {
        self.is_struct_operator(node)
            || self.is_library_access(node)
            || self.tree.kind(node) == SyntaxKind::Compare
                && self
                    .tree
                    .children(node)
                    .next()
                    .is_some_and(|left| self.holds_equality(self.ty(left)))
    }

    /// Whether `node` is a unit, such as `u.km` or `speed.unit`.
    fn is_unit(&self, node: NodeId) -> bool {
        self.typed
            .expression(node)
            .is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::Unit(_)))
    }

    /// Whether the field read `node` reads a field of a [hidden call](Self::is_hidden_call)'s
    /// result, such as `f["x"].attrs`.
    fn reads_hidden_call(&self, node: NodeId) -> bool {
        self.tree
            .children(node)
            .next()
            .is_some_and(|object| self.is_hidden_call(object))
    }

    /// Computes the part `node` now and records where it is: an element, field or view by its
    /// place, anything else into a temporary that the statement drops unless a read moves it.
    fn evaluate_early(&mut self, node: NodeId) {
        let ty = self.ty(node);
        // A view, `a.T` or `a.reshape(...)`, is a place too, never a value of its own.
        if self.is_array_view(node) || self.names_place(node) {
            let before = self.reported();
            if let Some(place) = self.place(node) {
                self.evaluated.insert(node, Evaluated::Place(place));
                return;
            }
            // A place lowering cannot reach yet, `V(1.0).x`, is reported once: an empty
            // temporary stands for it, so no later read computes it and reports it again.
            if self.reported() > before {
                let temporary = self.temporary(ty, node);
                self.evaluated.insert(node, Evaluated::Value(temporary));
                return;
            }
        }
        let temporary = self.temporary(ty, node);
        self.lend_temporary(temporary, ty, node);
        self.evaluated.insert(node, Evaluated::Value(temporary));
    }

    /// Whether `node` is an element or field that [`write`](Self::write) reads from the place
    /// it names, rather than one it computes in a way of its own, such as a list slice or a
    /// frame's row.
    fn names_place(&mut self, node: NodeId) -> bool {
        matches!(
            self.tree.kind(node),
            SyntaxKind::Attribute | SyntaxKind::Subscript
        ) && self.named_constant(node).is_none()
            && self.unit_step(node).is_none()
            && !self.is_struct_operator(node)
            && !self.is_library_access(node)
            && !self.is_array_attribute(node)
            && !self.is_list_slice(node)
            && !self.is_selection(node)
            && !self.is_argv(node)
            && self.standard_stream(node).is_none()
            && !self.is_path_part(node)
            && !self.is_frame_attribute(node)
            && !self.is_frame_row(node)
            && !self.is_environ_item(node)
            && !self.is_optional_text_item(node)
            && !self.is_text_subscript(node)
            && !self.is_computed(node)
    }
}
