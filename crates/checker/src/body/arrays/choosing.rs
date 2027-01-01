//! `Array.where(condition, x, y)`, `NumPy`'s `where` with three arguments (roadmap 4.2.18.21):
//! an array with `x`'s element where `condition` is true and `y`'s where it is not.
//!
//! Each argument is an array or a single value, at least one is an array, and the three
//! broadcast as the operands of `+` do. The element type is what `+` gives for `x` and `y`, so a
//! number literal takes the other's type, or their own type when the two are equal, which lets
//! two `bool`s through. Lowering makes the call a node of the whole-array expression it stands
//! in, as it does for a `math` function of arrays (decision 0073).

use crate::body::Body;
use crate::body::calls::Arguments;
use syntax::{NodeId, Operator};
use types::{Call, Callee, Key, Primitive, Type, TypeKind};

/// How `Array.where` is written, for its messages. `NumPy`'s `where(mask)` gives a tuple, and a
/// program that keeps the tuple for the positions counts 1 of them, so the note reads the array.
const WHERE: &str = "for example `Array.where(a > 0.0, a, 0.0)`; `np.where(mask)` is \
                     `mask.nonzero()`, a tuple too, so the positions in one dimension are \
                     `mask.nonzero()[0]`";

/// What to write to choose between two texts, which `Array.where` does not do.
const TEXTS: &str =
    "go through the condition: `Array([\"high\" if x > 1.0 else \"low\" for x in a])`";

impl<'db> Body<'db> {
    /// The type of `Array.where(condition, x, y)`, the call `node`.
    pub(super) fn array_where(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let ([condition, x, y], []) = (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) else {
            self.untyped(arguments);
            let message = "`Array.where` takes a condition and two values, by position";
            return self
                .lowerer
                .error(node, message, "wrong arguments", Some(WHERE));
        };
        let test = self.expression(*condition, None);
        let (left, right) = self.operands((*x, *y), None);
        let types = [test, left, right];
        let [test, left, right] = types.map(|ty| self.element_of(ty));
        let unknown = |ty: &Type<'db>| matches!(ty.kind(self.db), TypeKind::Unknown);
        if [test, left, right].iter().any(unknown) {
            return self.lowerer.unknown();
        }
        if !matches!(test.kind(self.db), TypeKind::Primitive(Primitive::Bool)) {
            let message = format!(
                "the condition of `Array.where` is a `bool` or an array of them, found `{}`",
                self.show(types[0])
            );
            let hint = "compare first, such as `a != 0`";
            return self
                .lowerer
                .error(*condition, &message, "not a condition", Some(hint));
        }
        if !types.iter().any(|&ty| self.is_any_array(ty)) {
            return self.lowerer.error(
                node,
                "`Array.where` needs an array among its arguments",
                "three single values",
                Some("between two single values, write `x if condition else y`"),
            );
        }
        let primitive = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Primitive(_));
        if !primitive(left) || !primitive(right) {
            let message = format!(
                "`Array.where` chooses between numbers or `bool`s, found `{}` and `{}`",
                self.show(types[1]),
                self.show(types[2])
            );
            let words = [left, right]
                .iter()
                .any(|ty| matches!(ty.kind(self.db), TypeKind::Str));
            return self
                .lowerer
                .error(node, &message, "not numbers", words.then_some(TEXTS));
        }
        let element = if left == right {
            left
        } else {
            self.combine(node, Operator::Add, left, right)
        };
        if matches!(element.kind(self.db), TypeKind::Unknown) {
            return element;
        }
        self.typed.calls.insert(
            Key(node),
            Call {
                callee: Callee::Builtin("Array.where".to_owned()),
                type_arguments: Vec::new(),
                arguments: [condition, x, y]
                    .map(|&argument| Some(Key(argument)))
                    .to_vec(),
            },
        );
        self.applied(node, "Array.where", element, &types, true)
    }
}
