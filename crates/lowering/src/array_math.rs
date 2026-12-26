//! The `math` functions and `abs` of arrays, element by element (decision 0073). A call such as
//! `sin(a)` is a node of the whole-array expression it stands in, so `2.0 * sin(a) + 1.0` is one
//! tree that array expansion makes one loop, and no array is built for `sin(a)`.
//!
//! Each function computes as it does on one number (the `math` module): most are one
//! [`MathFunction`] call per element in the float type of the result, an integer element
//! converted first. The rest are written with the nodes a tree already has:
//!
//! - `floor`, `ceil` and `trunc` of floats call the rounding function and convert what it gives
//!   to `int`; integers are whole already and only convert.
//! - `isinf(x)` is `fabs(x) == inf`, `isfinite(x)` is `fabs(x) < inf`, and `isnan(x)` is
//!   `not fabs(x) <= inf`, since only NaN compares false with everything. Each reads its
//!   argument once, so a tree never computes an argument twice.
//! - `degrees` and `radians` multiply by Python's constant, and `log(x, base)` divides two
//!   logarithms, as on numbers.
//! - `abs` of floats is `fabs`, and of `bool`s the elements themselves.
//!
//! A call of a standard-library function marked `@elementwise`, such as `expit(a)`, is the same
//! kind of node, calling the function on each element; the checker has already checked that
//! each argument's element fits its parameter.
//!
//! `abs` of complex numbers arrives as such a call, of the library's `modulus`, and so do
//! `z.real`, `z.imag` and `z.conjugate()` of an array of them.

use crate::builder::Builder;
use crate::math::{float_constant, function};
use mir::{
    BinaryOperator, Builtin, Callee, Constant, ElementCall, Elementwise, MathFunction, Operand,
    UnaryOperator,
};
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Declaration, Integer, Item, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether the unary operation `node` on an array works element by element: `-a`, `~a` and
    /// `+a`.
    pub(crate) fn is_array_unary(&self, node: NodeId) -> bool {
        matches!(
            self.tree.node(node).operator(),
            Operator::Negate | Operator::Invert | Operator::Plus
        )
    }

    /// The element-by-element tree of the unary operation `node` on an array of `element`s.
    /// `-a` negates each element; `~mask` is `not` of each `bool`, and of integers it flips every
    /// bit; `+a` is `a` itself, as in `NumPy`. Before, `+a` had no tree of its own and lowering
    /// recursed on it until the compiler's stack overflowed (roadmap 1.9.447).
    pub(crate) fn unary_tree(
        &mut self,
        node: NodeId,
        element: Type<'db>,
    ) -> Option<Elementwise<'db>> {
        let value = self.tree_of(self.tree.child(node, Role::Value)?, element)?;
        let operator = match self.tree.node(node).operator() {
            Operator::Plus => return Some(value),
            Operator::Invert if element == self.boolean_type() => UnaryOperator::Not,
            Operator::Invert => UnaryOperator::BitNot,
            _ => UnaryOperator::Negate,
        };
        Some(Elementwise::Unary(operator, Box::new(value)))
    }

    /// Whether `node` is a call applied to arrays element by element: a `math` function, `abs`
    /// or an `@elementwise` library function, which `z.real` calls too.
    pub(crate) fn is_element_call(&self, node: NodeId) -> bool {
        self.array_math_call(node).is_some() || self.array_function_call(node).is_some()
    }

    /// The [`Elementwise`] tree of a call [`is_element_call`](Self::is_element_call) accepts.
    pub(crate) fn element_call_tree(&mut self, node: NodeId) -> Option<Elementwise<'db>> {
        if self.array_math_call(node).is_some() {
            self.array_math_tree(node)
        } else {
            self.array_function_tree(node)
        }
    }

    /// The member of `math`, `"abs"`, or `"where"` for `Array.where`, that the call `node`
    /// applies to arrays element by element, with its arguments in order; `None` for any other
    /// node.
    fn array_math_call(&self, node: NodeId) -> Option<(String, Vec<NodeId>)> {
        if self.tree.kind(node) != SyntaxKind::Call || !self.is_array(self.ty(node)) {
            return None;
        }
        let call = self.typed.call(node)?;
        let types::Callee::Builtin(name) = &call.callee else {
            return None;
        };
        let member = match name.split_once('.') {
            Some(("math", member) | ("Array", member @ "where")) => member,
            None if name == "abs" => name.as_str(),
            _ => return None,
        };
        let arguments = call
            .arguments
            .iter()
            .map(|argument| argument.map(|key| key.0))
            .collect::<Option<Vec<NodeId>>>()?;
        Some((member.to_owned(), arguments))
    }

    /// The [`Elementwise`] tree of the call `node` of a `math` function or `abs` on arrays, or
    /// `None`, with the problem reported, when it is not built yet.
    fn array_math_tree(&mut self, node: NodeId) -> Option<Elementwise<'db>> {
        let (member, arguments) = self.array_math_call(node)?;
        let result = self.element(self.ty(node));
        let mut trees = Vec::with_capacity(arguments.len());
        for &argument in &arguments {
            trees.push(self.argument_tree(argument)?);
        }
        let element = self.element(self.ty(*arguments.first()?));
        let count = trees.len();
        if member == "where" {
            return self.array_where_tree(trees, result, node);
        }
        let mut trees = trees.into_iter();
        match (member.as_str(), count) {
            ("floor" | "ceil" | "trunc", 1) => {
                let tree = trees.next()?;
                if self.is_float(element) || self.is_float_parameter(element) {
                    let rounding = match member.as_str() {
                        "floor" => MathFunction::Floor,
                        "ceil" => MathFunction::Ceil,
                        _ => MathFunction::Truncate,
                    };
                    return Some(call(rounding, vec![tree], element, result));
                }
                if element == result {
                    return Some(tree);
                }
                // An integer is already whole and only converts to `int`: `0 | x` with an
                // `int` zero does that, and panics for a `u64` an `int` cannot hold, as
                // `int(x)` does.
                let zero = Operand::Constant(self.number_constant(result, 0));
                Some(Elementwise::Binary(
                    BinaryOperator::BitOr,
                    Box::new(Elementwise::Leaf(zero)),
                    Box::new(tree),
                ))
            }
            ("isnan" | "isinf" | "isfinite", 1) => {
                let float = self.computed_in(element);
                let size = call(MathFunction::Fabs, vec![trees.next()?], float, float);
                let infinity =
                    Elementwise::Leaf(Operand::Constant(float_constant(float, f64::INFINITY)));
                let compare =
                    |operator| Elementwise::Binary(operator, Box::new(size), Box::new(infinity));
                Some(match member.as_str() {
                    "isinf" => compare(BinaryOperator::Equal),
                    "isfinite" => compare(BinaryOperator::Less),
                    _ => Elementwise::Unary(
                        UnaryOperator::Not,
                        Box::new(compare(BinaryOperator::LessEqual)),
                    ),
                })
            }
            ("degrees" | "radians", 1) => {
                let factor = if member == "degrees" {
                    180.0 / std::f64::consts::PI
                } else {
                    std::f64::consts::PI / 180.0
                };
                let factor = Elementwise::Leaf(Operand::Constant(float_constant(result, factor)));
                Some(Elementwise::Binary(
                    BinaryOperator::Multiply,
                    Box::new(trees.next()?),
                    Box::new(factor),
                ))
            }
            ("log", 2) => {
                let (value, base) = (trees.next()?, trees.next()?);
                Some(Elementwise::Binary(
                    BinaryOperator::Divide,
                    Box::new(call(MathFunction::Log, vec![value], result, result)),
                    Box::new(call(MathFunction::Log, vec![base], result, result)),
                ))
            }
            ("abs", 1) if self.is_float(element) || self.is_float_parameter(element) => Some(call(
                MathFunction::Fabs,
                vec![trees.next()?],
                element,
                element,
            )),
            ("abs", 1) => {
                if let TypeKind::Primitive(Primitive::Integer(integer)) = *element.kind(self.db) {
                    return Some(integer_absolute(trees.next()?, element, integer));
                }
                // As in `NumPy`, the absolute values of `bool`s are themselves.
                if element == self.boolean_type() {
                    return trees.next();
                }
                self.unsupported(node, "`abs` of an array of this type");
                None
            }
            _ => match function(&member) {
                Some(function) if function.arity() == count => {
                    Some(call(function, trees.collect(), result, result))
                }
                _ => {
                    self.unsupported(node, &format!("`math.{member}` of arrays"));
                    None
                }
            },
        }
    }

    /// The [`Elementwise`] tree of `Array.where(condition, x, y)`, the call `node` with the trees
    /// `arguments`: `chosen` of `<std>/arrays_positions.byn` at each element, whose type is
    /// `element`.
    fn array_where_tree(
        &mut self,
        arguments: Vec<Elementwise<'db>>,
        element: Type<'db>,
        node: NodeId,
    ) -> Option<Elementwise<'db>> {
        let Some(item) = self.library_function("arrays_positions", "chosen") else {
            self.unsupported(node, "`Array.where` without the standard library");
            return None;
        };
        Some(Elementwise::Call(Box::new(ElementCall {
            callee: Callee::Function {
                item,
                type_arguments: vec![element],
            },
            arguments,
            parameters: vec![self.boolean_type(), element, element],
            returns: element,
            result: element,
        })))
    }

    /// The `@elementwise` library function the call `node` applies to arrays, with its
    /// arguments in order; `None` for any other node. `z.real` of an array of complex numbers
    /// is such a call, recorded at an attribute. The checker gives such a call an array
    /// type although the function returns a number, which is how it is told apart.
    fn array_function_call(&self, node: NodeId) -> Option<(Item<'db>, Vec<NodeId>)> {
        if !matches!(
            self.tree.kind(node),
            SyntaxKind::Call | SyntaxKind::Attribute
        ) || !self.is_array(self.ty(node))
        {
            return None;
        }
        let call = self.typed.call(node)?;
        let types::Callee::Function(item) = call.callee else {
            return None;
        };
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return None;
        };
        // Only an `@elementwise` function gives an array where its signature returns a number:
        // the checker allows the mark only on a function that is not generic and returns a
        // number or a `bool`, never one that raises.
        if !signature.type_parameters.is_empty()
            || !matches!(signature.returns.kind(self.db), TypeKind::Primitive(_))
        {
            return None;
        }
        let arguments = call
            .arguments
            .iter()
            .map(|argument| argument.map(|key| key.0))
            .collect::<Option<Vec<NodeId>>>()?;
        Some((item, arguments))
    }

    /// The [`Elementwise`] tree of the call `node` of an `@elementwise` function on arrays: a
    /// call of the function on each element, each argument converted to its parameter's type.
    fn array_function_tree(&mut self, node: NodeId) -> Option<Elementwise<'db>> {
        let (item, arguments) = self.array_function_call(node)?;
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return None;
        };
        let parameters: Vec<Type<'db>> = signature
            .parameters
            .iter()
            .map(|parameter| parameter.ty)
            .collect();
        let returns = signature.returns;
        let mut trees = Vec::with_capacity(arguments.len());
        for &argument in &arguments {
            trees.push(self.argument_tree(argument)?);
        }
        Some(Elementwise::Call(Box::new(ElementCall {
            callee: Callee::Function {
                item,
                type_arguments: Vec::new(),
            },
            arguments: trees,
            parameters,
            returns,
            result: self.element(self.ty(node)),
        })))
    }

    /// The tree of one argument: an array's own tree at its element type, or a single number
    /// as it is, which the call converts to its parameter type.
    fn argument_tree(&mut self, argument: NodeId) -> Option<Elementwise<'db>> {
        let ty = self.ty(argument);
        if self.is_array(ty) {
            self.tree_of(argument, self.element(ty))
        } else {
            Some(Elementwise::Leaf(self.operand(argument)))
        }
    }

    /// The float type a test of `element`s computes in: their own float type, or `f64` for
    /// integers, as `isnan(2)` converts its argument.
    fn computed_in(&self, element: Type<'db>) -> Type<'db> {
        if self.is_float(element) || self.is_float_parameter(element) {
            element
        } else {
            self.float_type()
        }
    }
}

/// `function` called on each element of `arguments`, each converted to `float`, its value
/// converted to `result`.
pub(crate) fn call<'db>(
    function: MathFunction,
    arguments: Vec<Elementwise<'db>>,
    float: Type<'db>,
    result: Type<'db>,
) -> Elementwise<'db> {
    Elementwise::Call(Box::new(ElementCall {
        callee: Callee::Builtin(Builtin::Math(function)),
        parameters: vec![float; arguments.len()],
        arguments,
        returns: float,
        result,
    }))
}

/// `abs` of each element of `tree`, whole numbers of type `element`, `integer`, as the tree
/// `(x ^ s) - s` with `s = x >> (bits - 1)`: `s` is 0 for an element of 0 or more and -1 for
/// a negative one, so the tree keeps the first and negates the second, with no branch per
/// element. An unsigned element is its own absolute value. The subtraction is checked as `-`
/// on arrays is, so the most negative value, whose absolute value does not fit, panics with
/// "integer overflow in `-`", as `abs` of that one number does (roadmap 1.14.17). `tree` is
/// read three times, so a subtree, such as the `a - b` of `abs(a - b)`, is computed three
/// times per element; it is never stored.
fn integer_absolute<'db>(
    tree: Elementwise<'db>,
    element: Type<'db>,
    integer: Integer,
) -> Elementwise<'db> {
    if !integer.is_signed() {
        return tree;
    }
    let width = Constant::integer(element, i128::from(integer.bits() - 1));
    let sign = Elementwise::Binary(
        BinaryOperator::ShiftRight,
        Box::new(tree.clone()),
        Box::new(Elementwise::Leaf(Operand::Constant(width))),
    );
    let flipped = Elementwise::Binary(
        BinaryOperator::BitXor,
        Box::new(tree),
        Box::new(sign.clone()),
    );
    Elementwise::Binary(BinaryOperator::Subtract, Box::new(flipped), Box::new(sign))
}
