//! Quantities given for a type parameter (decision 0078, roadmap 1.9.453).
//!
//! Units leave nothing in the compiled program but the multiply of a conversion: a quantity is
//! its number. Lowering prints a quantity whose type it knows with its unit after it, but in a
//! generic body `print(x)` with `x: T` does not know that `T` will be a quantity. So a call
//! keeps a quantity type argument whole, `Quantity[f64, km]`, and an instance at that type is
//! one of its own. Here, [`unit_texts`] writes the unit after each value of such a `T` that the
//! body prints or formats, and [`erased`] gives the number type every other type of the
//! instance holds.
//!
//! A value is found by its local: a parameter or a variable of type `T`. A field of type `T`
//! read through a struct is printed without its unit, as a list of quantities is. A `T` that is a
//! struct with quantities among its fields needs nothing here: the struct's own declaration names
//! their units, and the backend writes them.

use mir::{Argument, Body, Callee, Constant, ConstantValue, Operand, Piece, Place, Rvalue};
use mir::{StatementKind, TerminatorKind};
use types::{Type, TypeKind};

/// `ty` with a quantity replaced by its number type, which is what it is in the compiled
/// program; any other type as it is.
pub(crate) fn erased<'db>(db: &'db dyn salsa::Database, ty: Type<'db>) -> Type<'db> {
    match ty.kind(db) {
        TypeKind::Quantity { value, .. } => erased(db, *value),
        _ => ty,
    }
}

/// Writes the unit after each value of `body`, and its outlined bodies, that is printed or
/// formatted and whose local's type is one of `parameters` given a quantity in `arguments`:
/// `print(x)` writes `2.0 km`, as it does where the quantity's type is written. Runs before
/// substitution, while the locals still have their parameters' types.
///
/// Cost: one visit of every statement and terminator of a body that has such a local, nothing
/// for one that has none.
pub(crate) fn unit_texts<'db>(
    db: &'db dyn salsa::Database,
    body: &mut Body<'db>,
    parameters: &[Type<'db>],
    arguments: &[Type<'db>],
) {
    for outlined in &mut body.outlined {
        unit_texts(db, outlined, parameters, arguments);
    }
    let suffixes: Vec<Option<String>> = body
        .locals
        .iter()
        .map(|local| {
            let position = parameters
                .iter()
                .position(|&parameter| parameter == local.ty)?;
            match arguments[position].kind(db) {
                TypeKind::Quantity { unit, .. } => {
                    let text = unit.to_string();
                    (!text.is_empty()).then(|| format!(" {text}"))
                }
                _ => None,
            }
        })
        .collect();
    if suffixes.iter().all(Option::is_none) {
        return;
    }
    let suffix = |place: &Place| -> Option<String> {
        if place.projections.is_empty() {
            suffixes[place.local.index()].clone()
        } else {
            None
        }
    };
    let text = Type::new(db, TypeKind::Str);
    for block in &mut body.blocks {
        for statement in &mut block.statements {
            if let StatementKind::Assign(_, Rvalue::Format(pieces)) = &mut statement.kind {
                let mut written = Vec::with_capacity(pieces.len());
                for piece in pieces.drain(..) {
                    let unit = match &piece {
                        Piece::Value(place, _)
                        | Piece::Formatted(place, _)
                        | Piece::Repr(place) => suffix(place),
                        Piece::Text(_) => None,
                    };
                    written.push(piece);
                    written.extend(unit.map(Piece::Text));
                }
                *pieces = written;
            }
        }
        let TerminatorKind::Call {
            callee: Callee::Builtin(mir::Builtin::Print | mir::Builtin::PrintError),
            arguments: passed,
            ..
        } = &mut block.terminator.kind
        else {
            continue;
        };
        let mut written = Vec::with_capacity(passed.len());
        for argument in passed.drain(..) {
            let unit = match &argument {
                Argument::Borrow(place) => suffix(place),
                _ => None,
            };
            written.push(argument);
            written.extend(unit.map(|unit| {
                Argument::Owned(Operand::Constant(Constant {
                    ty: text,
                    value: ConstantValue::Str(unit),
                }))
            }));
        }
        *passed = written;
    }
}
