//! Units of measure (decision 0078): a quantity is its number, so the only code a unit ever
//! costs is one multiply where a value changes unit.
//!
//! The checker works out every unit and leaves two kinds of step in
//! [`TypedBody::units`](types::TypedBody): a read that is another expression's value, such as
//! `q.value` or `q.to(u.m)`, and a factor to multiply by, where a value in kilometres meets
//! one in metres. Lowering sees a `Quantity[u.km]` as its number type, so everything else
//! about a quantity lowers as plain arithmetic.

use crate::builder::Builder;
use crate::evaluation_order::Evaluated;
use crate::math::float_constant;
use crate::unit_text::written;
use mir::TerminatorKind;
use mir::{
    BinaryOperator, Constant, ConstantValue, Elementwise, MathFunction, Operand, Piece, Place,
    Projection, Rvalue,
};
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Callee, Conversion, Curve, FormatSpec, Type, TypeKind, UnitStep};

/// The most numbers of a list beside a unit that are stored one by one, `[1, 2] * u.deg`.
const WRITTEN_NUMBERS: usize = 32;

/// One operation of a conversion on the value so far.
enum Step {
    /// An operation with a number on its right.
    Binary(BinaryOperator, f64),
    /// The base-10 logarithm.
    Logarithm,
    /// Ten to the value.
    Power,
}

/// The operations that `conversion` is, in order, those that change nothing left out. One is
/// always left, a multiplication by one if need be, which makes a whole number a float.
fn conversion_steps(conversion: Conversion) -> Vec<Step> {
    let changes = |number: f64, nothing: f64| number.to_bits() != nothing.to_bits();
    let mut steps = Vec::new();
    if changes(conversion.before(), 1.0) {
        steps.push(Step::Binary(BinaryOperator::Multiply, conversion.before()));
    }
    match conversion.curve() {
        Curve::Straight => {}
        Curve::Logarithm => steps.push(Step::Logarithm),
        Curve::Power => steps.push(Step::Power),
    }
    let offset = conversion.offset();
    if changes(conversion.factor(), 1.0) || (steps.is_empty() && !changes(offset, 0.0)) {
        steps.push(Step::Binary(BinaryOperator::Multiply, conversion.factor()));
    }
    if changes(offset, 0.0) {
        steps.push(Step::Binary(BinaryOperator::Add, offset));
    }
    steps
}

impl<'db> Builder<'db> {
    /// The number a unit read as a value is in the compiled program, when `node` is one: the
    /// constant one, whatever the expression, `u.km`, `u.km / u.s` or `distance.unit`. The
    /// unit is known from the type alone, so only the [calls](Self::unit_calls) in the
    /// expression are computed.
    pub(crate) fn unit_constant(&mut self, node: NodeId) -> Option<Operand<'db>> {
        match self.typed.expression(node)?.kind(self.db) {
            TypeKind::Unit(_) => {
                self.unit_calls(node);
                Some(Operand::Constant(float_constant(self.ty(node), 1.0)))
            }
            _ => None,
        }
    }

    /// Runs the calls in `node`, a unit whose type already tells what it is, where they have not
    /// run yet: `items.pop().unit` still takes the last item, and `read(path).unit` may raise
    /// (issue #3184). Their values are dropped at the end of the statement. A unit with no call
    /// in it, such as `u.km` or `distance.unit`, costs nothing.
    ///
    /// A call that gives the unit itself, `units.pop()`, runs whole (issue #3190). A conditional,
    /// `a().unit if near else b().unit`, is computed whole, so only the branch taken runs, and a
    /// unit computed early already is not computed again.
    pub(crate) fn unit_calls(&mut self, node: NodeId) {
        if self.is_evaluated(node) {
            return;
        }
        if self.tree.kind(node) == SyntaxKind::Conditional {
            let ty = self.ty(node);
            let whole = self.temporary(ty, node);
            return self.conditional(&Place::from(whole), ty, node);
        }
        if self.gives_unit(node) {
            let whole = self.temporary(self.ty(node), node);
            return self.call(Place::from(whole), node);
        }
        // Of a method's name, `u.Unit("km").decompose`, only what is before the dot is computed.
        let parts: Vec<NodeId> = (self.tree.children(node))
            .map(|part| {
                let named = self.tree.kind(node) == SyntaxKind::Call
                    && self.tree.kind(part) == SyntaxKind::Attribute;
                let object = named.then(|| self.tree.children(part).next());
                object.flatten().unwrap_or(part)
            })
            .collect();
        let evaluated = self.evaluate_in_order(&parts);
        self.forget_evaluated(&evaluated);
    }

    /// The operator that the operation `node` runs: the one written, but for a number beside a
    /// unit, `2.5 << u.m`, which is `2.5 * u.m`, a multiplication by the number one (roadmap
    /// 3.35.19).
    pub(crate) fn run_operator(&self, node: NodeId) -> Operator {
        let written = self.tree.node(node).operator();
        let beside = (self.tree.child(node, Role::Right))
            .and_then(|right| self.typed.expression(right))
            .is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::Unit(_)));
        if beside && written == Operator::LeftShift {
            return Operator::Multiply;
        }
        written
    }

    /// Whether the unit `node` is a call of a function or of a method of a list or a dict, which
    /// may do more than give its result. `Unit("km")` does no more.
    fn gives_unit(&self, node: NodeId) -> bool {
        self.typed
            .call(node)
            .is_some_and(|call| match &call.callee {
                Callee::Function(_) | Callee::Method(_) | Callee::Value => true,
                Callee::Builtin(name) => name.starts_with("list.") || name.starts_with("dict."),
                _ => false,
            })
    }

    /// The list of `node` when it is a list times or divided by a unit, `[1, 2] * u.deg`, which
    /// gives an array (decision 0112).
    pub(crate) fn listed_quantity(&self, node: NodeId) -> Option<NodeId> {
        if self.tree.kind(node) != SyntaxKind::BinaryOperation {
            return None;
        }
        let of = |role| {
            let side = self.tree.child(node, role)?;
            Some((side, self.typed.expression(side)?.kind(self.db)))
        };
        match (of(Role::Left)?, of(Role::Right)?) {
            ((list, TypeKind::List(_)), (_, TypeKind::Unit(_)))
            | ((_, TypeKind::Unit(_)), (list, TypeKind::List(_))) => Some(list),
            _ => None,
        }
    }

    /// The array of `node`, the numbers of `list` with a unit, into `place`. A unit is the number
    /// one, so nothing is multiplied: the numbers are written into the array as `Array(list)`
    /// would hold them, those of a short list written out with no list in between. A long one,
    /// past [`WRITTEN_NUMBERS`], is kept as data and copied, which is quicker to compile.
    ///
    /// Cost: one allocation and one store for each number, and the list when it is a long one.
    pub(crate) fn quantity_from_list(&mut self, place: &Place, list: NodeId, node: NodeId) {
        let rank = self.rank(self.ty(node));
        // A list computed early, to keep the source's order, is read from there.
        let written = self.written_out(list, rank) && !self.is_evaluated(list);
        if written && self.numbers_written(list) <= WRITTEN_NUMBERS {
            self.array_from_nested_lists(place, list, node);
        } else {
            self.array_from_held_lists(place, list, node);
        }
    }

    /// How many numbers the list display `list` holds, in the lists inside it too.
    fn numbers_written(&self, list: NodeId) -> usize {
        self.tree
            .children_with(list, Role::Item)
            .map(|item| match self.tree.kind(item) {
                SyntaxKind::List => self.numbers_written(item),
                _ => 1,
            })
            .sum()
    }

    /// The name of the unit `node`, or the names of the units of a tuple with commas between,
    /// when `node` is given where the text type `ty`, `str` or `str | None`, is named: `"deg"`
    /// and `"hourangle,deg"`, which a library's `unit: str` takes (the checker's `unit_names`
    /// module). `None` for any other expression.
    pub(crate) fn unit_name(&self, node: NodeId, ty: Type<'db>) -> Option<String> {
        let text = match ty.kind(self.db) {
            TypeKind::Optional(inner) => matches!(inner.kind(self.db), TypeKind::Str),
            kind => matches!(kind, TypeKind::Str),
        };
        if !text {
            return None;
        }
        let name = |ty: Type<'db>| match ty.kind(self.db) {
            TypeKind::Unit(unit) => Some(unit.to_string()),
            _ => None,
        };
        let given = self.typed.expression(node)?;
        match given.kind(self.db) {
            TypeKind::Tuple(items) if !items.is_empty() => items
                .iter()
                .map(|&item| name(item))
                .collect::<Option<Vec<_>>>()
                .map(|names| names.join(",")),
            _ => name(given),
        }
    }

    /// The text `name` in a temporary of type `ty`, `str` or `str | None`, that the end of the
    /// statement drops.
    pub(crate) fn borrowed_unit_name(
        &mut self,
        name: String,
        ty: Type<'db>,
        node: NodeId,
    ) -> Place {
        let str = Type::new(self.db, TypeKind::Str);
        let constant = Operand::Constant(Constant {
            ty: str,
            value: ConstantValue::Str(name),
        });
        let temporary = self.temporary(ty, node);
        let value = self.coerce(constant, str, ty);
        self.assign(Place::from(temporary), value, node);
        self.drop_later(temporary);
        Place::from(temporary)
    }

    /// What `print` and an f-string write for `node` when it is a unit or a quantity, as
    /// `AstroPy` does: a unit is its name, `km / s`, and a quantity is followed by a space
    /// and its unit, `220.0 km / s`. The flag says the text stands in place of the value.
    /// `None` for any other expression and for a quantity whose unit is the plain number one.
    pub(crate) fn unit_text(&self, node: NodeId) -> Option<(String, bool)> {
        let (unit, alone) = match self.typed.expression(node)?.kind(self.db) {
            TypeKind::Unit(unit) => (unit, true),
            TypeKind::Quantity { unit, .. } => (unit, false),
            _ => return None,
        };
        let text = written(unit, "", "")?;
        match (alone, text.is_empty()) {
            (true, _) => Some((text, true)),
            (false, true) => None,
            (false, false) => Some((format!(" {text}"), false)),
        }
    }

    /// The text of `node`, a `Quantity[unit] | None` borrowed at `place`, as `print` and an
    /// f-string write it (1.9.484): `None`, or the number followed by a space and its unit,
    /// `1.5 pc`, as [`Builder::unit_text`] writes a quantity that cannot be missing. A new
    /// `str` dropped with the statement's temporaries. `None` for any other expression, and
    /// for a quantity whose unit is the plain number one, which is written as it is.
    ///
    /// Cost: one test and one new `str`.
    pub(crate) fn optional_quantity_text(&mut self, node: NodeId, place: &Place) -> Option<Place> {
        let TypeKind::Optional(inner) = self.typed.expression(node)?.kind(self.db) else {
            return None;
        };
        let TypeKind::Quantity { unit, .. } = inner.kind(self.db) else {
            return None;
        };
        let name = written(unit, "", "")?;
        if name.is_empty() {
            return None;
        }
        let text = self.temporary(Type::new(self.db, TypeKind::Str), node);
        let present = self.temporary(self.boolean_type(), node);
        self.assign(Place::from(present), Rvalue::IsPresent(place.clone()), node);
        let (there, gone, end) = (self.new_block(), self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(present)), (there, gone), node);
        self.start(there);
        let value = place.clone().project(Projection::Value);
        let shown = vec![
            Piece::Value(value, FormatSpec::default()),
            Piece::Text(format!(" {name}")),
        ];
        self.assign(Place::from(text), Rvalue::Format(shown), node);
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(gone);
        let missing = Rvalue::Format(vec![Piece::Text("None".to_owned())]);
        self.assign(Place::from(text), missing, node);
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(end);
        self.drop_later(text);
        Some(Place::from(text))
    }

    /// The unit step the checker recorded at `node`, unless it is the one being built now or
    /// is already taken: a value computed early, into a temporary, was converted when it was
    /// written there, so converting it again on reading it would apply its factor twice.
    pub(crate) fn unit_step(&self, node: NodeId) -> Option<UnitStep> {
        let converted = matches!(self.evaluated.get(&node), Some(Evaluated::Value(_)));
        if converted || self.converting == Some(node) {
            return None;
        }
        self.typed.unit_step(node)
    }

    /// The value of `node`, which has the unit step `step`, into `place` of type `to`.
    ///
    /// A single number is read and multiplied by the factor: one multiply. An array becomes
    /// one [`Elementwise`] tree, so array fusion folds the multiply into the loop that uses
    /// it, and a read with no factor, `positions.value`, is a new array with the same
    /// elements. Cost for an array: one pass and one allocation, or neither when it fuses.
    pub(crate) fn unit_write(&mut self, place: Place, to: Type<'db>, node: NodeId, step: UnitStep) {
        // A quantity given where `Quantity[unit] | None` is named is converted as a number or
        // an array, then moved into the optional, which owns it from there (1.9.463).
        if let TypeKind::Optional(inner) = to.kind(self.db) {
            let inner = *inner;
            let converted = self.temporary(inner, node);
            self.unit_write(Place::from(converted), inner, node, step);
            let value = self.take(Place::from(converted), inner);
            let rvalue = self.coerce(value, inner, to);
            return self.assign(place, rvalue, node);
        }
        let ty = self.ty(node);
        if self.is_array(ty) {
            if let (Some(list), None) = (self.read_list(step), step.conversion) {
                let evaluated = self.unit_argument_calls(node, list);
                self.quantity_from_list(&place, list, node);
                return self.forget_evaluated(&evaluated);
            }
            let element = self.element(ty);
            if let Some(tree) = self.unit_tree(node, element, step) {
                self.assign(place, Rvalue::Elementwise(Box::new(tree)), node);
            }
            return;
        }
        let source = step.inner.map_or(node, |key| key.0);
        let evaluated = self.unit_argument_calls(node, source);
        let Some(conversion) = step.conversion else {
            self.unit_source(source, node, |builder| builder.write(place, to, source));
            return self.forget_evaluated(&evaluated);
        };
        let value = self.unit_source(source, node, |builder| builder.operand_as(source, to));
        self.forget_evaluated(&evaluated);
        self.change_unit(&place, value, conversion, to, node);
    }

    /// The [`Elementwise`] tree of the array `node`, which has the unit step `step`: the tree
    /// of what it reads, times the factor when there is one.
    pub(crate) fn unit_tree(
        &mut self,
        node: NodeId,
        element: Type<'db>,
        step: UnitStep,
    ) -> Option<Elementwise<'db>> {
        let source = step.inner.map_or(node, |key| key.0);
        let evaluated = self.unit_argument_calls(node, source);
        let tree = if let Some(list) = self.read_list(step) {
            let array = self.temporary(self.ty(node), node);
            // Marked first when an item can raise, so the error drops what was built, as
            // `build_temporary` does.
            let raises = self.raises_while_built(list);
            if raises {
                self.drop_later(array);
            }
            self.quantity_from_list(&Place::from(array), list, node);
            if !raises {
                self.drop_later(array);
            }
            Some(Elementwise::Leaf(Operand::Copy(Place::from(array))))
        } else {
            self.unit_source(source, node, |builder| builder.tree_of(source, element))
        };
        self.forget_evaluated(&evaluated);
        let tree = tree?;
        let Some(conversion) = step.conversion else {
            return Some(tree);
        };
        Some(Self::tree_in_unit(tree, conversion, element))
    }

    /// The elements of `tree`, numbers of type `element`, through `conversion`, as
    /// [`change_unit`](Self::change_unit) takes one number through it.
    pub(crate) fn tree_in_unit(
        tree: Elementwise<'db>,
        conversion: Conversion,
        element: Type<'db>,
    ) -> Elementwise<'db> {
        conversion_steps(conversion)
            .into_iter()
            .fold(tree, |tree, step| {
                let leaf = |number| {
                    let constant = Operand::Constant(float_constant(element, number));
                    Box::new(Elementwise::Leaf(constant))
                };
                match step {
                    Step::Binary(operator, number) => {
                        Elementwise::Binary(operator, Box::new(tree), leaf(number))
                    }
                    Step::Logarithm => {
                        crate::array_math::call(MathFunction::Log10, vec![tree], element, element)
                    }
                    Step::Power => crate::array_math::call(
                        MathFunction::Power,
                        vec![*leaf(10.0), tree],
                        element,
                        element,
                    ),
                }
            })
    }

    /// `value`, a number of type `ty`, through `conversion` into `place`: one multiplication
    /// between units of one kind, one addition more between two magnitudes, and one logarithm or
    /// power more between a flux and a magnitude (decision 0119).
    pub(crate) fn change_unit(
        &mut self,
        place: &Place,
        mut value: Operand<'db>,
        conversion: Conversion,
        ty: Type<'db>,
        node: NodeId,
    ) {
        let steps = conversion_steps(conversion);
        let last = steps.len() - 1;
        for (at, step) in steps.into_iter().enumerate() {
            let target = if at == last {
                place.clone()
            } else {
                Place::from(self.temporary(ty, node))
            };
            let constant = |number| Operand::Constant(float_constant(ty, number));
            match step {
                Step::Binary(operator, number) => {
                    let result = Rvalue::Binary(operator, value, constant(number));
                    self.assign(target.clone(), result, node);
                }
                Step::Logarithm => {
                    self.math_call(target.clone(), MathFunction::Log10, vec![value], node);
                }
                Step::Power => {
                    let operands = vec![constant(10.0), value];
                    self.math_call(target.clone(), MathFunction::Power, operands, node);
                }
            }
            value = Operand::Copy(target);
        }
    }

    /// The list that the unit step `step` reads, as those of `Quantity([1, 2], u.m)` and
    /// `u.h.to(u.s, [1, 2])` do: its numbers are written into a new array (roadmap 3.35.14).
    fn read_list(&self, step: UnitStep) -> Option<NodeId> {
        let source = step.inner?.0;
        let ty = self.typed.expression(source)?;
        matches!(ty.kind(self.db), TypeKind::List(_)).then_some(source)
    }

    /// Computes the parts of the conversion `node`, `q.to(unit)`, `Quantity(value, unit)` or
    /// `unit.to(other, value)`, in source order when a part besides `source`, the number the
    /// step reads, calls something: `q.to(items.pop().unit)` still takes the last item, though
    /// the type alone tells the unit (issue #3194). Gives the nodes computed, for
    /// [`forget_evaluated`](Self::forget_evaluated). A conversion to a unit with no call in it
    /// computes nothing here, so arrays still fuse.
    fn unit_argument_calls(&mut self, node: NodeId, source: NodeId) -> Vec<NodeId> {
        let Some(arguments) = self.tree.child(node, Role::Arguments) else {
            return Vec::new();
        };
        let receiver = self.tree.child(node, Role::Function).map(|function| {
            // The property `x.quantity` that `x.to(unit)` reads on a library's class is recorded
            // at `x.to`, which is then the source itself.
            let value = self.tree.child(function, Role::Value);
            value.filter(|_| function != source).unwrap_or(function)
        });
        let parts: Vec<NodeId> = receiver
            .into_iter()
            .chain(self.tree.children(arguments))
            .collect();
        let read = self.tree.span(source);
        let unread = |&part: &NodeId| {
            let span = self.tree.span(part);
            span.start() > read.start() || read.end() > span.end()
        };
        if parts
            .iter()
            .filter(|part| unread(part))
            .any(|&part| self.runs_code(part))
        {
            return self.evaluate_in_order(&parts);
        }
        Vec::new()
    }

    /// Runs `build` on `source`, the expression the step at `node` reads. When the step reads
    /// `node` itself, its step is set aside while it is built, so it is applied once.
    fn unit_source<T>(
        &mut self,
        source: NodeId,
        node: NodeId,
        build: impl FnOnce(&mut Self) -> T,
    ) -> T {
        if source != node {
            return build(self);
        }
        let outer = self.converting.replace(node);
        let value = build(self);
        self.converting = outer;
        value
    }

    /// The type arguments of a call, first as every use inside the caller sees them, each
    /// erased so that a quantity is its number, then as the callee receives them: erased the
    /// same way except a quantity, which is kept whole so that the callee's instance can print
    /// its unit (`monomorphize`, roadmap 1.9.453).
    pub(crate) fn erased_and_kept(
        &self,
        arguments: Vec<Type<'db>>,
    ) -> (Vec<Type<'db>>, Vec<Type<'db>>) {
        let kept = arguments
            .iter()
            .map(|&argument| match argument.kind(self.db) {
                TypeKind::Quantity { .. } => argument,
                _ => crate::frames::erase(self.db, argument),
            });
        let kept = kept.collect();
        let erased = arguments
            .into_iter()
            .map(|argument| crate::frames::erase(self.db, argument));
        (erased.collect(), kept)
    }
}
