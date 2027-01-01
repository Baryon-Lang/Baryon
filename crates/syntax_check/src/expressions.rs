//! Checks on expressions and the other nodes inside statements: parameters, arguments and
//! comprehension clauses.

use crate::{Checker, Context};
use syntax::{Flags, NodeId, Operator, Role, SyntaxKind};

impl Checker<'_> {
    /// Checks `id`, a node that is not a statement, whose parent is `parent`. Returns whether to
    /// check its children: a rejected construct is reported once, as a whole, and what is
    /// inside it is not checked, since it will be rewritten anyway.
    pub(crate) fn expression(&mut self, id: NodeId, parent: NodeId, context: Context) -> bool {
        let kind = self.tree.kind(id);
        let parent_kind = self.tree.kind(parent);
        if Self::is_rejected_expression(kind) && self.taken_generator != Some(id) {
            self.rejected_expression(id, parent_kind, context);
            return false;
        }
        match kind {
            // A class's bases are checked with the class.
            SyntaxKind::Arguments if parent_kind == SyntaxKind::ClassDefinition => return false,
            SyntaxKind::DoubleStarred if parent_kind == SyntaxKind::Arguments => {
                self.error(
                    "`**` unpacking in a call is not supported",
                    self.tree.span(id),
                    "",
                    &["pass each argument by name"],
                );
                return false;
            }
            SyntaxKind::StarParameter => {
                self.error(
                    "`*args` parameters are not supported",
                    self.tree.span(id),
                    "",
                    &["declare each parameter, or take a `list[T]` or an `Array`"],
                );
                return false;
            }
            SyntaxKind::DoubleStarParameter => {
                self.error(
                    "`**kwargs` parameters are not supported",
                    self.tree.span(id),
                    "",
                    &["declare each parameter by name; one with a default value is optional"],
                );
                return false;
            }
            SyntaxKind::Comprehension if self.tree.node(id).flags().contains(Flags::ASYNC) => {
                let start = self.tree.node(id).start();
                self.report_async(
                    "async",
                    source::Span::new(self.tree.file(), start, start + 5),
                );
            }
            SyntaxKind::Call => {
                self.taken_generator = self.generator_taken(id);
                self.added_generator = self.generator_added(id);
            }
            // `f(lambda x: x)` and `f(key=lambda x: x)`: nothing keeps a lambda past the call that
            // runs it, so what it reads outlives it (the decision 0026 amendment of 2026-12-23).
            SyntaxKind::Lambda
                if !matches!(parent_kind, SyntaxKind::Arguments | SyntaxKind::Keyword) =>
            {
                self.error(
                    "a `lambda` is written as an argument of a call",
                    self.tree.span(id),
                    "",
                    &[
                        "`sorted(words, key=lambda word: len(word))` runs it and lets go of it; \
                         a function to keep, store or return is defined with `def` at the top \
                         level of the module",
                    ],
                );
                return false;
            }
            SyntaxKind::Compare => self.identity(id),
            SyntaxKind::Arguments => self.repeated_keywords(id),
            _ => {}
        }
        true
    }

    /// Reports each keyword a call's `arguments` give a second time, as Python's own syntax does.
    ///
    /// Checked here, for every call at once, because a call whose checker did not look let the
    /// last value win, as `print(1, 2, sep="a", sep="b")` did (roadmap 1.9.1372).
    fn repeated_keywords(&mut self, arguments: NodeId) {
        let tree = self.tree;
        let mut given: Vec<&str> = Vec::new();
        for item in tree.children(arguments) {
            if tree.kind(item) != SyntaxKind::Keyword {
                continue;
            }
            let Some(name) = tree.child(item, Role::Name) else {
                continue;
            };
            let text = self.text(name);
            if given.contains(&text) {
                self.error(
                    format!("`{text}=` is given twice"),
                    tree.span(name),
                    "given again here",
                    &["a call takes each keyword once"],
                );
            } else {
                given.push(text);
            }
        }
    }

    /// The generator expression that `call` may take: the first argument of a call of `sum`, `any`,
    /// `all` or `next`, which reads the values one by one and keeps none, so no generator has to
    /// exist as a value (roadmap 1.7.70). The type checker reports one given to a program's own
    /// function of such a name, which this check cannot tell apart. One given to a call that
    /// builds a list of its values, such as `sorted`, reaches this check as that list
    /// comprehension (roadmap 1.7.121.1).
    fn generator_taken(&self, call: NodeId) -> Option<NodeId> {
        let function = self.tree.child(call, Role::Function)?;
        let named = self.tree.kind(function) == SyntaxKind::Name
            && matches!(self.text(function), "sum" | "any" | "all" | "next");
        self.first_generator(call).filter(|_| named)
    }

    /// The generator expression that `call` gives to a method `extend`. Python adds each of its
    /// values before the next is made, so a list comprehension is not the same: with
    /// `seen.extend(x for x in xs if x not in seen)` it would keep repeats.
    fn generator_added(&self, call: NodeId) -> Option<NodeId> {
        let function = self.tree.child(call, Role::Function)?;
        let method = self.tree.child(function, Role::Attribute)?;
        self.first_generator(call)
            .filter(|_| self.text(method) == "extend")
    }

    /// The first argument of `call` when it is a generator expression.
    fn first_generator(&self, call: NodeId) -> Option<NodeId> {
        let arguments = (self.tree.children(call))
            .find(|&child| self.tree.kind(child) == SyntaxKind::Arguments)?;
        let first = self.tree.children(arguments).next()?;
        (self.tree.kind(first) == SyntaxKind::Generator).then_some(first)
    }

    /// Whether every node of this kind is rejected, wherever it appears, but for a generator
    /// expression that [`generator_taken`](Self::generator_taken) allows.
    pub(crate) fn is_rejected_expression(kind: SyntaxKind) -> bool {
        matches!(
            kind,
            SyntaxKind::Generator
                | SyntaxKind::NamedExpression
                | SyntaxKind::Await
                | SyntaxKind::Yield
                | SyntaxKind::YieldFrom
                | SyntaxKind::Starred
        )
    }

    /// Reports `id`, whose kind [`is_rejected_expression`](Self::is_rejected_expression).
    fn rejected_expression(&mut self, id: NodeId, parent_kind: SyntaxKind, context: Context) {
        let span = self.tree.span(id);
        match self.tree.kind(id) {
            SyntaxKind::Generator => {
                let suggestion = if self.added_generator == Some(id) {
                    "write a loop with `append` instead, since `extend` adds each value before \
                     the next is made"
                        .to_owned()
                } else {
                    self.list_comprehension(id)
                };
                self.error(
                    "generator expressions are not supported",
                    span,
                    "",
                    &[
                        "`sum`, `any`, `all`, `next`, `list`, `sorted`, `set`, `dict`, `min`, `max` \
                         and `join` take one, as their first argument",
                        &suggestion,
                    ],
                );
            }
            SyntaxKind::NamedExpression => {
                let suggestion = match (
                    self.tree.child(id, Role::Target),
                    self.tree.child(id, Role::Value),
                ) {
                    (Some(target), Some(value)) if !self.text(value).contains('\n') => format!(
                        "assign on the line before: `{} = {}`",
                        self.text(target),
                        self.text(value)
                    ),
                    _ => "assign on the line before".to_owned(),
                };
                self.error(
                    "assignment expressions `:=` are not supported",
                    span,
                    "",
                    &[&suggestion],
                );
            }
            SyntaxKind::Await => self.report_async("await", span),
            SyntaxKind::Yield | SyntaxKind::YieldFrom => self.error(
                "`yield` is not supported",
                span,
                "",
                &["generators are not in version 0; build and return a `list` instead"],
            ),
            _ => self.starred(id, parent_kind, context),
        }
    }

    /// Reports `*value`, with a message for where it is. A star in a call's arguments or in a
    /// subscript is the type checker's to judge.
    fn starred(&mut self, id: NodeId, parent_kind: SyntaxKind, context: Context) {
        let span = self.tree.span(id);
        if context.in_target {
            // `first, *rest = items`: how many stars there are and what the value is are the type
            // checker's to judge.
        } else if parent_kind == SyntaxKind::Arguments || context.in_index {
            // `fun(t, *args)` and `tuple[*Ts]` (the decision 0026 amendment): whether the star
            // is allowed depends on types, so the type checker decides.
        } else {
            self.error(
                "`*` unpacking is not supported",
                span,
                "",
                &["build the collection with a loop, or join lists with `+`"],
            );
        }
    }

    /// The list comprehension that replaces the generator expression `id`.
    fn list_comprehension(&self, id: NodeId) -> String {
        let text = self.text(id);
        let inner = if self.tree.node(id).flags().contains(Flags::PARENTHESIZED) {
            text.get(1..text.len().saturating_sub(1)).unwrap_or(text)
        } else {
            text
        };
        if inner.contains('\n') {
            "write a list comprehension, in `[` and `]`, instead".to_owned()
        } else {
            format!("write a list comprehension instead: `[{}]`", inner.trim())
        }
    }

    /// Offers, for the error reported last, to write `equality` between the operands `left` and
    /// `right` of the comparison at `whole`. Nothing is offered where more than the operator
    /// stands between them, such as a parenthesis or a comment.
    fn offer_equality(
        &mut self,
        whole: source::Span,
        left: Option<NodeId>,
        right: Option<NodeId>,
        equality: &str,
    ) {
        let (Some(left), Some(right)) = (left, right) else {
            return;
        };
        let (from, to) = (self.tree.node(left).end(), self.tree.node(right).start());
        let written = self.source.get(from as usize..to as usize);
        let words: Vec<&str> = written.unwrap_or_default().split_whitespace().collect();
        if matches!(words[..], ["is"] | ["is", "not"])
            && let Some(error) = self.diagnostics.pop()
        {
            let between = source::Span::new(whole.file(), from, to);
            self.diagnostics.push(error.with_fix(
                format!("Write `{equality}`"),
                [(between, format!(" {equality} "))],
            ));
        }
    }

    /// Checks a comparison chain: `is` and `is not` compare only with `None`.
    fn identity(&mut self, id: NodeId) {
        let mut operand = self.tree.child(id, Role::Left);
        let comparators: Vec<NodeId> = self.tree.children_with(id, Role::Item).collect();
        for comparator in comparators {
            let right = self.tree.child(comparator, Role::Right);
            let operator = self.tree.node(comparator).operator();
            let is_none = |node: Option<NodeId>| {
                node.is_some_and(|node| self.tree.kind(node) == SyntaxKind::None)
            };
            if matches!(operator, Operator::Is | Operator::IsNot)
                && !is_none(operand)
                && !is_none(right)
            {
                let equality = if operator == Operator::Is { "==" } else { "!=" };
                let suggestion = format!("to compare values, write `{equality}`");
                let start = operand.map_or(self.tree.node(comparator).start(), |operand| {
                    self.tree.node(operand).start()
                });
                let end = self.tree.node(comparator).end();
                let whole = source::Span::new(self.tree.file(), start, end);
                self.error(
                    "`is` compares only with `None`",
                    whole,
                    "",
                    &["`x is None` asks whether a value is missing", &suggestion],
                );
                self.offer_equality(whole, operand, right, equality);
            }
            operand = right;
        }
    }
}
