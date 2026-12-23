//! `assert condition, message`: a check that, when it fails, prints the value of its message as
//! Python does (roadmap 1.7.44).
//!
//! Python computes the message only when the condition is false, and so does this: a message
//! that is a string literal is a constant of the check, and any other is computed in blocks of
//! their own that only the false condition reaches:
//!
//! ```text
//! bb0: found = condition
//!      branch found -> [true: bb2, false: bb1]
//! bb1: text = format("assertion failed: ", message)
//!      assert found (assertion: move text) -> bb3
//! bb2: the statement after
//! bb3: unreachable
//! ```
//!
//! `bb1` never comes back, so a loop around the statement holds one branch more than the
//! condition itself, and the passes that move checks out of a loop see none of the message.

use crate::builder::Builder;
use crate::escapes::string;
use mir::{Check, Constant, ConstantValue, Operand, Piece, Place, Rvalue, TerminatorKind};
use syntax::{NodeId, Role, SyntaxKind};
use types::{FormatSpec, Type, TypeKind};

/// What the panic of a failed assertion with a message starts with.
const FAILED: &str = "assertion failed: ";

impl<'db> Builder<'db> {
    /// `assert condition` or `assert condition, message`, the statement `statement`.
    pub(crate) fn assertion(&mut self, statement: NodeId) {
        let Some(condition) = self.tree.child(statement, Role::Condition) else {
            return;
        };
        let condition = self.condition(condition);
        let message = self.tree.child(statement, Role::Message);
        let literal = message
            .filter(|&message| self.tree.kind(message) == SyntaxKind::StringLiteral)
            .and_then(|message| string(self.text_of(message)));
        let str = Type::new(self.db, TypeKind::Str);
        let message = match (message, literal) {
            (Some(message), None) => return self.built_message(condition, message, statement),
            (_, literal) => literal.map(|text| {
                Operand::Constant(Constant {
                    ty: str,
                    value: ConstantValue::Str(format!("{FAILED}{text}")),
                })
            }),
        };
        self.then(statement, |target| TerminatorKind::Assert {
            condition,
            check: Check::Assertion { message },
            target,
        });
    }

    /// The assertion `statement` that `condition` holds, whose `message` is computed when it
    /// does not. The message's temporaries are never dropped: the program ends there.
    fn built_message(&mut self, condition: Operand<'db>, message: NodeId, statement: NodeId) {
        let holds = self.temporary(self.boolean_type(), statement);
        self.assign(Place::from(holds), Rvalue::Use(condition), statement);
        let holds = Operand::Copy(Place::from(holds));
        let (after, failed) = (self.new_block(), self.new_block());
        self.branch(holds.clone(), (after, failed), statement);
        self.start(failed);
        self.enter();
        let mut pieces = vec![Piece::Text(FAILED.to_owned())];
        let shown = if self.tree.kind(message) == SyntaxKind::FormattedString {
            self.formatted_pieces(&mut pieces, message)
        } else {
            self.shown_pieces(&mut pieces, message, FormatSpec::default());
            true
        };
        if shown {
            let str = Type::new(self.db, TypeKind::Str);
            let text = self.temporary(str, message);
            self.assign(Place::from(text), Rvalue::Format(pieces), message);
            let check = Check::Assertion {
                message: Some(Operand::Move(Place::from(text))),
            };
            self.then(statement, |target| TerminatorKind::Assert {
                condition: holds,
                check,
                target,
            });
            self.terminate(TerminatorKind::Unreachable, statement);
        }
        self.leave(statement);
        self.start(after);
    }
}
