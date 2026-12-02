//! `method=` and `events=` of `integrate.solve_ivp`, chosen when compiling (decision 0065 point
//! 2, card 73).
//!
//! A method written as a literal, or left out, sends the call to the integrator for that method,
//! so only that integrator is compiled for each right-hand side. An unknown literal, such as
//! `"RK54"`, is a compile error that lists the methods built. A method held in a variable is
//! picked at run time by `_solve_ivp_named`, which raises `ValueError` for an unknown name, so
//! only that form adds `Raises[..., ValueError]` to the call.
//!
//! A call with `events=` goes to the method's events form, since version 0 cannot leave out a
//! `Callable` parameter (decision 0026): the list form, whose `terminal=` and `direction=` take
//! one entry for each event, or the one-event form when `terminal=` is written as `True` or
//! `False` or `direction=` as a number. The events forms take the event function fourth, so
//! the arguments after `y0` are passed by keyword with it.

use super::Body;
use super::calls::Arguments;
use database::File;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::Type;

/// The methods `solve_ivp` builds, in `SciPy`'s spelling: the library module each is checked
/// in, and its function without events, with a list of events, and with one event. RK45 is
/// `solve_ivp` itself.
const METHODS: [(&str, &str, [&str; 3]); 2] = [
    (
        "RK45",
        "integrate_ivp",
        ["solve_ivp", "solve_ivp_events", "solve_ivp_event"],
    ),
    (
        "DOP853",
        "integrate_dop853",
        [
            "solve_ivp_dop853",
            "solve_ivp_dop853_events",
            "solve_ivp_dop853_event",
        ],
    ),
];

/// The functions that pick the method at run time, without events, with a list of events, and
/// with one event, all in `integrate`.
const NAMED: [&str; 3] = [
    "_solve_ivp_named",
    "_solve_ivp_named_events",
    "_solve_ivp_named_event",
];

impl<'db> Body<'db> {
    /// The function a call of the library function `name` of `file` is checked as: for
    /// `solve_ivp`, the integrator its `method=` names when that is a literal, or
    /// `_solve_ivp_named` when it is held in a variable, after reporting an unknown literal, in
    /// the form its `events=` asks for; the function itself for any other call. The method is
    /// the fourth argument, by position or as `method=`, as in `SciPy`; with `events=`, only as
    /// `method=`.
    ///
    /// # Errors
    ///
    /// The call's type, unknown, after reporting a fourth positional argument beside
    /// `events=`, which the events forms would take as the event function. The arguments are
    /// typed with no expectation, so the call reports nothing else.
    pub(super) fn ode_method(
        &mut self,
        file: File,
        name: NodeId,
        arguments: &Arguments,
    ) -> Result<(File, NodeId), Type<'db>> {
        if self.library_function("integrate_ivp", "solve_ivp") != Some((file, name)) {
            return Ok((file, name));
        }
        let form = self.events_form(arguments)?;
        let method = self.keyword_value(arguments, "method").or_else(|| {
            if form == 0 {
                arguments.positional.get(3).copied()
            } else {
                None
            }
        });
        let (module, routed) = match method {
            None => ("integrate_ivp", METHODS[0].2[form]),
            Some(method) => match super::files::literal(self.tree, self.text, method) {
                Some(written) => {
                    let found = METHODS.iter().find(|&&(method, _, _)| method == written);
                    if found.is_none() {
                        let names: Vec<String> = METHODS
                            .iter()
                            .map(|(method, _, _)| format!("\"{method}\""))
                            .collect();
                        let message = format!("`{written}` is not a method of `solve_ivp`");
                        let note = format!("the methods built are {}", names.join(", "));
                        self.lowerer
                            .error(method, &message, "unknown method", Some(&note));
                    }
                    let (module, functions) = found.map_or(
                        ("integrate_ivp", METHODS[0].2),
                        |&(_, module, functions)| (module, functions),
                    );
                    (module, functions[form])
                }
                None => ("integrate", NAMED[form]),
            },
        };
        Ok(self
            .library_function(module, routed)
            .unwrap_or((file, name)))
    }

    /// Which form of `solve_ivp` the call asks for: 0 without `events=`, 1 for the list form,
    /// and 2 for the one-event form, chosen by how `terminal=` and `direction=` are written.
    ///
    /// # Errors
    ///
    /// The call's type, as [`Self::ode_method`] gives it, for a fourth positional argument
    /// beside `events=`.
    fn events_form(&mut self, arguments: &Arguments) -> Result<usize, Type<'db>> {
        if self.keyword_value(arguments, "events").is_none() {
            return Ok(0);
        }
        if let Some(&extra) = arguments.positional.get(3) {
            self.untyped(arguments);
            return Err(self.lowerer.error(
                extra,
                "with `events=`, `solve_ivp` takes `method` and the arguments after it by keyword",
                "passed by position",
                Some("the event function takes the fourth place"),
            ));
        }
        let flag = self
            .keyword_value(arguments, "terminal")
            .is_some_and(|terminal| {
                matches!(
                    self.tree.kind(terminal),
                    SyntaxKind::True | SyntaxKind::False
                )
            });
        let number = self
            .keyword_value(arguments, "direction")
            .is_some_and(|direction| self.written_number(direction));
        Ok(if flag || number { 2 } else { 1 })
    }

    /// The value of the keyword argument `keyword` of a call, if it has one.
    fn keyword_value(&self, arguments: &Arguments, keyword: &str) -> Option<NodeId> {
        arguments
            .keywords
            .iter()
            .find(|&&(name, _)| self.tree.text(name, self.text) == keyword)
            .map(|&(_, value)| value)
    }

    /// Whether `node` is a number written as a literal, possibly negated, such as `-1.0`.
    fn written_number(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Integer | SyntaxKind::Float => true,
            SyntaxKind::UnaryOperation => {
                matches!(
                    self.tree.node(node).operator(),
                    Operator::Negate | Operator::Plus
                ) && self
                    .tree
                    .child(node, Role::Value)
                    .is_some_and(|value| self.written_number(value))
            }
            _ => false,
        }
    }
}
