//! The `bytest` module's `warns` (decision 0082, roadmap 1.7.25): pytest's `warns`, with the
//! category a class the compiler checks.
//!
//! `bytest.warns(Category, match="text")` is typed here and recorded as the built-in call
//! `bytest.warns` with its two slots; lowering builds the library's `WarningsChecker` from the
//! category's bare class name and the message start, and the library's `__enter__` and
//! `__exit__` do the rest.

use super::Body;
use super::calls::Arguments;
use syntax::{NodeId, SyntaxKind};
use types::{Call, Callee, Key, Type, TypeKind};

/// What a call is told the module has.
const BUILT: &str = "`bytest` has `warns` (decision 0082)";

impl<'db> Body<'db> {
    /// `bytest.member(arguments)`, the call `node`.
    pub(super) fn bytest_call(
        &mut self,
        node: NodeId,
        member: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        if member != "warns" {
            self.untyped(arguments);
            let message = format!("`bytest.{member}` is not in Baryon yet");
            return self
                .lowerer
                .error(node, &message, "not built yet", Some(BUILT));
        }
        let Some((category, start)) = self.warns_slots(node, arguments) else {
            self.untyped(arguments);
            return self.lowerer.unknown();
        };
        let sound = self.warns_category(category);
        let mut sound = sound;
        if let Some(start) = start {
            let str = Type::new(self.db, TypeKind::Str);
            let found = self.expression(start, Some(str));
            self.expect(start, str, found, "the start of a message to match is");
            let written = matches!(
                self.tree.kind(start),
                SyntaxKind::StringLiteral | SyntaxKind::FormattedString
            );
            if !written {
                self.lowerer.error(
                    start,
                    "`match=` of `bytest.warns` is written out as a string here",
                    "not a string written out",
                    Some("write the message start in quotes, or as an f-string (roadmap 1.7.25)"),
                );
                sound = false;
            }
        }
        let Some(checker) = self.library_class_in("bytest", "WarningsChecker") else {
            return self.lowerer.unknown();
        };
        if sound {
            let call = Call {
                callee: Callee::Builtin("bytest.warns".to_owned()),
                type_arguments: Vec::new(),
                arguments: vec![Some(Key(category)), start.map(Key)],
            };
            self.typed.calls.insert(Key(node), call);
        }
        checker
    }

    /// The category and the `match` argument of the call `node` of `bytest.warns`, or `None`
    /// after reporting a call that is not `warns(Category)` or `warns(Category, match=text)`.
    fn warns_slots(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
    ) -> Option<(NodeId, Option<NodeId>)> {
        let mut start = arguments.positional.get(1).copied();
        let mut sound = arguments.positional.len() <= 2;
        for &(name, value) in &arguments.keywords {
            if self.tree.text(name, self.text) == "match" && start.is_none() {
                start = Some(value);
            } else {
                sound = false;
            }
        }
        match arguments.positional.first() {
            Some(&category) if sound => Some((category, start)),
            _ => {
                self.lowerer.error(
                    node,
                    "`bytest.warns` takes a category and, if you like, `match=`",
                    "these arguments",
                    Some("write `bytest.warns(RuntimeWarning, match=\"start of the message\")`"),
                );
                None
            }
        }
    }

    /// Checks the category of a `bytest.warns` call: one warning category, as `warnings.warn`
    /// takes.
    fn warns_category(&mut self, category: NodeId) -> bool {
        if self.tree.kind(category) == SyntaxKind::Tuple {
            self.lowerer.error(
                category,
                "`bytest.warns` takes one category",
                "a tuple",
                Some("use one `bytest.warns` block for each category"),
            );
            return false;
        }
        self.warning_category(category)
    }
}
