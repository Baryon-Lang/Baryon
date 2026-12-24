//! Arguments passed in a way the function's definition rules out, as in Python: by name for a
//! parameter written before `/`, or by position for one written after `*`.
//!
//! ```text
//! def area(width: f64, /, height: f64, *, scale: f64 = 1.0) -> f64: ...
//!
//! area(width=2.0, height=3.0)  # error: `width` is passed by position only
//! area(2.0, 3.0, 4.0)          # error: `scale` is passed by name only
//! ```

use super::Body;
use super::calls::Arguments;
use crate::passing::one_way;
use syntax::NodeId;
use types::{Callee, Item, Parameter, Type};

/// The most characters of a call that a note repeats with its names put in.
const LONGEST_CALL: usize = 100;

impl<'db> Body<'db> {
    /// Reports those of `arguments`, given for `parameters` in the call `node` of `target`, named
    /// `callee`, that are passed in the way their parameter does not take.
    pub(super) fn passed_the_wrong_way(
        &mut self,
        node: NodeId,
        callee: &str,
        target: &Callee<'db>,
        parameters: &[Parameter<'db>],
        arguments: &Arguments,
    ) {
        let (Callee::Function(item) | Callee::Method(item)) = *target else {
            return;
        };
        let ways = one_way(self.db, item);
        let unnamed: Vec<(NodeId, &str)> = arguments
            .positional
            .iter()
            .zip(parameters)
            .filter(|(_, parameter)| ways.by_name(&parameter.name))
            .map(|(&argument, parameter)| (argument, parameter.name.as_str()))
            .collect();
        if let Some(&(first, _)) = unnamed.first() {
            let are = if unnamed.len() == 1 { "is" } else { "are" };
            let message = format!(
                "{} of `{callee}` {are} passed by name only",
                named(&unnamed)
            );
            let advice = self.named_call_note(node, arguments, &unnamed);
            self.lowerer
                .error(first, &message, "passed by position", Some(&advice));
        }
        for &(name, _) in &arguments.keywords {
            let written = self.tree.text(name, self.text);
            if ways.by_position(written) {
                self.lowerer.error(
                    name,
                    &format!("`{written}` of `{callee}` is passed by position only"),
                    "passed by name",
                    Some(
                        "it stands before `/` in the definition: write the value alone, in its \
                         place among the arguments",
                    ),
                );
            }
        }
    }

    /// The note for the call `node`, whose arguments `unnamed` are given by position for the
    /// parameters beside them, which are passed by name only: the call as it is written, with
    /// those names put in. One that is long or on several lines is not repeated. The note asks
    /// whether that parameter is meant, since the function a caller knows from Python may have
    /// another one in that place: the second argument of `SciPy`'s `sem` is `axis`, not `ddof`.
    pub(super) fn named_call_note(
        &self,
        node: NodeId,
        arguments: &Arguments,
        unnamed: &[(NodeId, &str)],
    ) -> String {
        let start = self.tree.node(node).start();
        let mut call = self.tree.text(node, self.text).to_owned();
        for &(argument, name) in unnamed.iter().rev() {
            let place = self.tree.node(argument).start() - start;
            let place = before_parentheses(&call, place as usize, arguments, argument);
            call.insert_str(place, &format!("{name}="));
        }
        let (stand, meant, how) = if unnamed.len() == 1 {
            ("stands", "it", "the name and `=` before the value")
        } else {
            ("stand", "them", "each name and `=` before its value")
        };
        let how = if call.len() > LONGEST_CALL || call.contains('\n') {
            how.to_owned()
        } else {
            format!("`{call}`")
        };
        format!(
            "{} {stand} after `*` in the definition: if you mean {meant}, write {how}",
            named(unnamed)
        )
    }

    /// Reports the call `node` of `target`, named `callee`, whose `arguments` give more values by
    /// position than its `count` parameters. When it takes some of those by name only, the note
    /// says which.
    pub(super) fn too_many_arguments(
        &mut self,
        node: NodeId,
        callee: &str,
        target: &Callee<'db>,
        count: usize,
        arguments: &Arguments,
    ) -> Type<'db> {
        let message = format!(
            "`{callee}` takes {count} argument{}, found {}",
            if count == 1 { "" } else { "s" },
            arguments.positional.len() + arguments.keywords.len()
        );
        self.untyped(arguments);
        let named = match *target {
            Callee::Function(item) | Callee::Method(item) => {
                let ways = one_way(self.db, item);
                let taken = count.saturating_sub(ways.count_by_name());
                too_many_by_position(taken, ways.names_by_name())
            }
            _ => None,
        };
        let advice = named.or_else(|| self.fieldless_note(callee, target).map(str::to_owned));
        self.lowerer
            .error(node, &message, "too many arguments", advice.as_deref())
    }

    /// Reports the function `item`, read as a value at `node`, when it needs a parameter passed by
    /// name only: the arguments of a value's call have no names, so no call could give it. One
    /// with a default is left out by every such call. The type to use in its place, when it was
    /// reported.
    pub(super) fn named_parameter_in_value(
        &mut self,
        node: NodeId,
        item: Item<'db>,
    ) -> Option<Type<'db>> {
        let name = one_way(self.db, item).required_by_name()?.to_owned();
        let shown = self.tree.text(node, self.text);
        Some(self.lowerer.error(
            node,
            &format!("`{shown}` needs `{name}` by name, so it cannot be used as a value"),
            "a function, not called",
            Some(
                "a call of a value passes every argument by position; use a function without `*` \
                 that calls this one",
            ),
        ))
    }
}

/// The note for a call with more arguments by position than the first `taken` parameters of the
/// function, which are all it takes that way: the names it takes the others by, `by_name`. `None`
/// when there are no others.
///
/// `SciPy`'s order may hold an argument that the function leaves out, as `map_coordinates(image,
/// places, None, 3)` has `output` third, so no value can be matched with its name here.
pub(super) fn too_many_by_position<'a>(
    taken: usize,
    by_name: impl IntoIterator<Item = &'a str>,
) -> Option<String> {
    let mut names: Vec<String> = Vec::new();
    for name in by_name {
        let shown = format!("`{name}=`");
        if !names.contains(&shown) {
            names.push(shown);
        }
    }
    let names = match names.split_last()? {
        (last, []) => last.clone(),
        (last, rest) => format!("{} and {last}", rest.join(", ")),
    };
    Some(match taken {
        0 => format!("it takes every value by name: {names}"),
        1 => format!("it takes one value by position, and any other by name: {names}"),
        _ => format!("it takes {taken} values by position, and any other by name: {names}"),
    })
}

/// The names beside `unnamed`, as a sentence lists them: `` `a`, `b` and `c` ``.
fn named(unnamed: &[(NodeId, &str)]) -> String {
    let names: Vec<String> = unnamed
        .iter()
        .map(|(_, name)| format!("`{name}`"))
        .collect();
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => names.concat(),
    }
}

/// Where `argument`, which starts at `place` in the text of a `call`, starts with the parentheses
/// written around it, as in `f(a, (0))`. Those of the call itself are not among them when it is the
/// first of `arguments`.
fn before_parentheses(call: &str, place: usize, arguments: &Arguments, argument: NodeId) -> usize {
    let own = usize::from(arguments.positional.first() == Some(&argument));
    let before = &call[..place];
    let opened = before.len() - before.trim_end_matches([' ', '(']).len();
    let around = before[place - opened..].matches('(').count();
    let kept = around.saturating_sub(own);
    before
        .match_indices('(')
        .rev()
        .take(kept)
        .last()
        .map_or(place, |(at, _)| at)
}
