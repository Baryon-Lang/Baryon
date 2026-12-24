//! `events=` and `jac=` of `integrate.solve_ivp`, chosen when compiling (decision 0065 point 2
//! and card 73).
//!
//! A call of `solve_ivp` with neither is not routed here: its overloads in `integrate`
//! list the methods as literals, so the overload chooser sends a written method to its
//! integrator, a variable to the overload that picks at run time, and reports an unknown literal
//! (decision 0067, amendment of 2026-12-05).
//!
//! A call with `events=` goes to the method's events form, since version 0 cannot leave out a
//! `Callable` parameter (decision 0026): the list form, whose `terminal=` and `direction=` take
//! one entry for each event, or the one-event form when `terminal=` is written as `True` or
//! `False` or `direction=` as a number. The events forms take the event function fourth, so
//! the arguments after `y0` are passed by keyword with it.
//!
//! A call with `jac=`, a function as well, goes to the Jacobian form of an implicit method,
//! `"Radau"` or `"BDF"`, which takes it fourth too (roadmap 3.19.11). The explicit methods use no
//! Jacobian, where `SciPy` warns that it ignores one.

use super::Body;
use super::calls::Arguments;
use database::File;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::Type;

/// The methods `solve_ivp` builds, in `SciPy`'s spelling: the library module each is checked
/// in, and its function with a list of events and with one event.
const METHODS: [(&str, &str, [&str; 2]); 4] = [
    (
        "RK45",
        "integrate_ivp",
        ["solve_ivp_events", "solve_ivp_event"],
    ),
    (
        "DOP853",
        "integrate_dop853",
        ["solve_ivp_dop853_events", "solve_ivp_dop853_event"],
    ),
    (
        "Radau",
        "integrate_stiff",
        ["solve_ivp_radau_events", "solve_ivp_radau_event"],
    ),
    (
        "BDF",
        "integrate_stiff",
        ["solve_ivp_bdf_events", "solve_ivp_bdf_event"],
    ),
];

/// The methods that use a Jacobian, and the function of `integrate_stiff` that takes one.
const WITH_JACOBIAN: [(&str, &str); 2] = [
    ("Radau", "solve_ivp_radau_jac"),
    ("BDF", "solve_ivp_bdf_jac"),
];

/// The functions that pick the method at run time, with a list of events and with one event,
/// both in `integrate`.
const NAMED: [&str; 2] = ["_solve_ivp_named_events", "_solve_ivp_named_event"];

impl<'db> Body<'db> {
    /// The function a call of the library function `name` of `file` is checked as: for
    /// `solve_ivp` with `events=`, the events form of the integrator its `method=` names when
    /// that is a literal, or of `_solve_ivp_named_events` or `_solve_ivp_named_event` when it is
    /// held in a variable, after reporting an unknown literal; the function itself for any other
    /// call, whose overloads then choose. With `events=`, the method is passed only as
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
        if self.library_function("integrate", "solve_ivp") != Some((file, name)) {
            return Ok((file, name));
        }
        if let Some(jacobian) = self.keyword_value(arguments, "jac") {
            return self.jacobian_form((file, name), arguments, jacobian);
        }
        let Some(form) = self.events_form(arguments)? else {
            return Ok((file, name));
        };
        let method = self.keyword_value(arguments, "method");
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

    /// The Jacobian form of `solve_ivp`, the function `whole`, that a call with `jac=`, given as
    /// `jacobian`, asks for.
    ///
    /// # Errors
    ///
    /// The call's type, as [`Self::ode_method`] gives it, after reporting a method that uses no
    /// Jacobian or is not written in the call, `events=` beside `jac=`, or a fourth positional
    /// argument, which the form would take as the Jacobian.
    fn jacobian_form(
        &mut self,
        whole: (File, NodeId),
        arguments: &Arguments,
        jacobian: NodeId,
    ) -> Result<(File, NodeId), Type<'db>> {
        let extra = arguments.positional.get(3).copied();
        let written = self
            .keyword_value(arguments, "method")
            .or(extra)
            .and_then(|method| super::files::literal(self.tree, self.text, method));
        let form = WITH_JACOBIAN
            .iter()
            .find(|&&(method, _)| written.as_deref() == Some(method));
        let events = self.keyword_value(arguments, "events");
        let (place, message, label, note) = match (form, events, extra) {
            (Some(&(_, function)), None, None) => {
                return Ok(self
                    .library_function("integrate_stiff", function)
                    .unwrap_or(whole));
            }
            (Some(_), Some(events), _) => (
                events,
                "`solve_ivp` does not take `jac=` and `events=` together yet",
                "with `jac=`",
                "leave out `jac=`: the Jacobian then comes from finite differences",
            ),
            (Some(_), None, Some(extra)) => (
                extra,
                "with `jac=`, `solve_ivp` takes `method` and the arguments after it by keyword",
                "passed by position",
                "the Jacobian takes the fourth place",
            ),
            (None, ..) => (
                jacobian,
                "`jac=` is for the methods that use a Jacobian",
                "not used by this method",
                "write `method=\"Radau\"` or `method=\"BDF\"` in the call, or leave out `jac=`",
            ),
        };
        self.untyped(arguments);
        Err(self.lowerer.error(place, message, label, Some(note)))
    }

    /// Which events form of `solve_ivp` the call asks for: `None` without `events=`, 0 for the
    /// list form, and 1 for the one-event form, chosen by how `terminal=` and `direction=` are
    /// written.
    ///
    /// # Errors
    ///
    /// The call's type, as [`Self::ode_method`] gives it, for a fourth positional argument
    /// beside `events=`.
    fn events_form(&mut self, arguments: &Arguments) -> Result<Option<usize>, Type<'db>> {
        if self.keyword_value(arguments, "events").is_none() {
            return Ok(None);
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
        Ok(Some(usize::from(flag || number)))
    }

    /// The value of the keyword argument `keyword` of a call, if it has one.
    pub(super) fn keyword_value(&self, arguments: &Arguments, keyword: &str) -> Option<NodeId> {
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
