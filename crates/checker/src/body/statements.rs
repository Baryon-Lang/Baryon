//! Statements: one walk over a block in source order, each statement checked by its kind, with
//! whether control can fall through to the next; `return` against the function's return type;
//! and conditions, which must be `bool`.

use super::{Body, relations};
use crate::units::conversion_unasked;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// Checks every statement of `parent` with the role `role`, in order, and returns whether
    /// the block can fall through to what follows it. Statements after one that cannot are
    /// still checked.
    pub(super) fn block(&mut self, parent: NodeId, role: Role) -> bool {
        let statements: Vec<NodeId> = self.tree.children_with(parent, role).collect();
        let mut falls = true;
        for statement in statements {
            falls &= self.statement(statement);
        }
        falls
    }

    /// Checks one statement, and returns whether it can fall through to the next: `return`,
    /// `raise`, `break` and `continue` cannot, nor can an `if` or `match` none of whose branches
    /// can.
    pub(super) fn statement(&mut self, statement: NodeId) -> bool {
        let outer = std::mem::take(&mut self.claimed);
        let outer_held = std::mem::take(&mut self.read_held);
        let outer_passed = std::mem::take(&mut self.passed_arguments);
        let falls = self.statement_kind(statement);
        self.separate(statement);
        self.claimed = outer;
        self.read_held = outer_held;
        self.passed_arguments = outer_passed;
        falls
    }

    /// Applies the statement-level rule of decision 0075 to `statement`, or to a lambda, which
    /// holds one expression, given what was claimed while it was checked.
    pub(super) fn separate(&mut self, statement: NodeId) {
        let claimed = std::mem::take(&mut self.claimed);
        let held = std::mem::take(&mut self.read_held);
        let passed = std::mem::take(&mut self.passed_arguments);
        if !self.guard_lends_subject(statement, &claimed, &held)
            && !self.display_takes_whole(statement, &claimed, &held)
        {
            self.exclusive_statement(statement, &claimed, (&held, &passed));
        }
    }

    /// Checks one statement by its kind, for `statement`.
    fn statement_kind(&mut self, statement: NodeId) -> bool {
        let child = |role| self.tree.child(statement, role);
        match self.tree.kind(statement) {
            SyntaxKind::Raise => {
                self.raise(statement);
                return false;
            }
            SyntaxKind::Return => {
                self.return_statement(statement);
                return false;
            }
            SyntaxKind::Break | SyntaxKind::Continue => {
                self.jump(statement);
                return false;
            }
            SyntaxKind::ExpressionStatement => {
                if let Some(value) = child(Role::Value) {
                    self.expression(value, None);
                    return !self.ends_program(value);
                }
            }
            SyntaxKind::Assign => self.assignment(statement),
            SyntaxKind::AnnotatedAssign => self.annotated(statement),
            SyntaxKind::AugmentedAssign => self.augmented(statement),
            SyntaxKind::If => return self.if_statement(statement),
            SyntaxKind::While => return self.while_statement(statement),
            SyntaxKind::For => return self.for_statement(statement),
            SyntaxKind::With => return self.with_statement(statement),
            SyntaxKind::Delete => self.delete(statement),
            SyntaxKind::Match => return self.match_statement(statement),
            SyntaxKind::Try => return self.try_statement(statement),
            SyntaxKind::Assert => {
                let condition = child(Role::Condition);
                self.condition(condition);
                let (yes, no) = condition
                    .map(|condition| self.facts(condition))
                    .unwrap_or_default();
                if let Some(message) = child(Role::Message) {
                    // Computed and shown only when the condition is false, and the program ends
                    // there: what it moves is whole for the statements that follow.
                    let holding = self.state.clone();
                    self.assume(&no);
                    let ty = self.expression(message, None);
                    self.shown(message, ty);
                    self.state = holding;
                }
                self.assume(&yes);
            }
            _ => {}
        }
        true
    }

    /// Whether `return value` gives a new array because the function names another unit of the
    /// same kind: `value` is then only read, so it may belong to the caller (decision 0078, point
    /// 4; roadmap 3.35.7). Two names of one unit change no number, and the array itself moves.
    fn returned_converted(&self, value: NodeId, expected: Type<'db>, found: Type<'db>) -> bool {
        let expected = match expected.kind(self.db) {
            TypeKind::Optional(inner) => *inner,
            _ => expected,
        };
        let place = matches!(
            self.tree.kind(value),
            SyntaxKind::Name | SyntaxKind::Attribute | SyntaxKind::Subscript
        );
        let (Some((number, target)), Some((held, unit)), true) = (
            self.quantity_parts(expected),
            self.quantity_parts(found),
            place,
        ) else {
            return false;
        };
        number == held
            && self.moves(held)
            && conversion_unasked(&unit, &target).is_some_and(|step| !step.is_identity())
    }

    /// `return value`, checked against the function's return type. In a function that returns
    /// `Raises[T, E]`, a `return` gives the `T`.
    pub(super) fn return_statement(&mut self, statement: NodeId) {
        if self.initializer.is_some() {
            if let Some(value) = self.tree.child(statement, Role::Value) {
                self.lowerer.error(
                    value,
                    "`__init__` returns nothing",
                    "a value",
                    Some("calling the class gives the struct; write `return` alone"),
                );
            }
            return self.leave_function(statement);
        }
        let expected = match self.signature.returns.kind(self.db) {
            TypeKind::Fallible { value, .. } => *value,
            _ => self.signature.returns,
        };
        if let Some(value) = self.tree.child(statement, Role::Value)
            && self.signature.borrows
        {
            self.return_borrowed(value, expected);
        } else if let Some(value) = self.tree.child(statement, Role::Value) {
            let found = self.expression(value, Some(expected));
            if !self.returned_converted(value, expected, found) {
                self.consume(value, found);
            }
            if self.tree.child(self.function, Role::Returns).is_none()
                && (relations::is_unknown(self.db, expected)
                    || !relations::compatible(self.db, expected, found))
            {
                if relations::is_unknown(self.db, found)
                    || matches!(found.kind(self.db), TypeKind::None)
                {
                    // What `found` comes from is reported already, and a `return None` beside a
                    // `return` of a value adds nothing to what that one says.
                    return self.leave_function(statement);
                }
                self.undeclared_return.get_or_insert(found);
                let message = format!(
                    "this function has no return type, so it cannot return `{}`",
                    self.show(found)
                );
                // A tuple that holds a function cannot be returned at all (decision 0026).
                let note = if relations::holds_function(self.db, found) {
                    "a function, or a tuple that holds one, cannot be returned in version 0 \
                     (decision 0026); return what it computes"
                        .to_owned()
                } else {
                    format!("declare what it returns: `-> {}`", self.show(found))
                };
                self.lowerer
                    .error(value, &message, "returns a value", Some(&note));
            } else {
                self.expect(value, expected, found, "the function returns");
            }
        } else {
            let nothing = Type::new(self.db, TypeKind::None);
            if !relations::compatible(self.db, expected, nothing) {
                let message = format!(
                    "this function returns `{}`, so `return` needs a value",
                    self.show(expected)
                );
                self.lowerer.error(statement, &message, "no value", None);
            }
        }
        self.leave_function(statement);
    }

    /// Checks that a condition is a `bool`. A missing condition, after a syntax error, is
    /// skipped.
    pub(super) fn condition(&mut self, condition: Option<NodeId>) {
        let Some(condition) = condition else {
            return;
        };
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let found = self.expression(condition, Some(boolean));
        if !relations::compatible(self.db, boolean, found) {
            let message = format!("a condition must be a `bool`, found `{}`", self.show(found));
            let note = self.truth_note(condition, found);
            self.lowerer
                .error(condition, &message, "not a `bool`", Some(&note));
        }
    }
}
