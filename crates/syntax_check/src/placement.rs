//! Checks on where a statement may appear: only definitions at the top level of a module, only
//! fields, methods and documentation in a class, and only calls and documentation strings as
//! expression statements in a function. [`statements`](crate::statements) calls these for each
//! statement before its own checks.

use crate::Checker;
use syntax::{NodeId, Operator, Role, SyntaxKind};

impl Checker<'_> {
    /// Checks a statement at the top level of a module, which may only define things.
    pub(crate) fn top_level(&mut self, id: NodeId, previous: Option<NodeId>) {
        if let Some(start) = self.script
            && self.is_script_statement(id, previous)
        {
            if id == start {
                self.report_script(start);
            }
            return;
        }
        let span = self.tree.span(id);
        let kind = self.tree.kind(id);
        match kind {
            SyntaxKind::Import
            | SyntaxKind::ImportFrom
            | SyntaxKind::FunctionDefinition
            | SyntaxKind::ClassDefinition
            // Reported by their own checks, with a better message.
            | SyntaxKind::TypeAlias
            | SyntaxKind::Delete
            | SyntaxKind::Global
            | SyntaxKind::Nonlocal => {}
            SyntaxKind::ExpressionStatement if self.is_documentation(id, previous) => {}
            SyntaxKind::ExpressionStatement if self.is_string(id) => self.stray_string(
                id,
                "documentation goes first in the module, or right after the constant or type \
                 alias it documents",
            ),
            SyntaxKind::Assign if self.assigns_one_name(id) && self.is_typelike(id) => {}
            SyntaxKind::Assign | SyntaxKind::AnnotatedAssign
                if kind == SyntaxKind::AnnotatedAssign || self.assigns_one_name(id) =>
            {
                let annotation = self.tree.child(id, Role::Annotation);
                if !annotation.is_some_and(|annotation| self.is_final(annotation)) {
                    let target = self.tree.child(id, Role::Target);
                    let name = target.map_or("NAME", |target| self.text(target));
                    let value = self.tree.child(id, Role::Value);
                    let suggestion = self.constant_advice(name, value);
                    self.error(
                        "module-level variables are not supported",
                        span,
                        "a variable at the top level of a module",
                        &[
                            "a module-level variable is shared mutable state, which a parallel \
                             loop could race on",
                            &suggestion,
                        ],
                    );
                }
            }
            SyntaxKind::ExpressionStatement if self.calls_main(id) => self.error(
                "only definitions may be at the top level of a module",
                span,
                "`main` runs without a call",
                &["the program starts at its `main` function; remove this line"],
            ),
            _ => self.error(
                "only definitions may be at the top level of a module",
                span,
                "this is code that would run when the module loads",
                &[
                    "a module holds only imports, `Final` constants, type aliases, functions and \
                     classes; the program starts at its `main` function",
                    "move this into `main` or another function",
                ],
            ),
        }
    }

    /// Whether the statement `id` is only `main()`, which ends many Python programs.
    pub(crate) fn calls_main(&self, id: NodeId) -> bool {
        self.tree.child(id, Role::Value).is_some_and(|call| {
            self.tree.kind(call) == SyntaxKind::Call
                && self
                    .tree
                    .child(call, Role::Function)
                    .is_some_and(|function| self.text(function) == "main")
        })
    }

    /// What to write in place of the variable `name` at the top of a file, which holds `value`: a
    /// `Final` constant for a number or a text, and for a list, a tuple or a `dict`, which
    /// `Final` cannot hold, a function that gives it (roadmap 1.7.143).
    fn constant_advice(&self, name: &str, value: Option<NodeId>) -> String {
        if let Some(call) = value.filter(|&value| self.calls_at_run_time(value)) {
            let function = format!("make_{}", name.to_lowercase());
            return format!(
                "a `Final` constant cannot hold what this call gives: write a function \
                 `{function}()` that returns `{}`, and call it where `{name}` is used; in a loop, \
                 call it once before",
                self.shortened(call)
            );
        }
        let Some(value) = value.filter(|&value| {
            matches!(
                self.tree.kind(value),
                SyntaxKind::List
                    | SyntaxKind::Dictionary
                    | SyntaxKind::Set
                    | SyntaxKind::Tuple
                    | SyntaxKind::ListComprehension
                    | SyntaxKind::DictionaryComprehension
                    | SyntaxKind::SetComprehension
            )
        }) else {
            return format!("mark a constant with `Final`: `{name}: Final = ...`");
        };
        // The variable's own name may stay in use, and in small letters it may be a built-in's or a
        // keyword, as `LIST` and `CLASS` are.
        let function = format!("make_{}", name.to_lowercase());
        let gives = self.written_type(value);
        let gives = gives.as_deref().unwrap_or(match self.tree.kind(value) {
            SyntaxKind::Dictionary | SyntaxKind::DictionaryComprehension => "dict[...]",
            SyntaxKind::Set | SyntaxKind::SetComprehension => "set[...]",
            SyntaxKind::Tuple => "tuple[...]",
            _ => "list[...]",
        });
        let written = self.shortened(value);
        format!(
            "write a function that gives it, `def {function}() -> {gives}:` with \
             `return {written}`, and call `{function}()` where `{name}` is used; in a loop, \
             call it once before"
        )
    }

    /// The text of `value` for a note, or `...` for one that is long or written over several lines.
    fn shortened(&self, value: NodeId) -> &str {
        let written = self.text(value);
        if written.contains('\n') || written.len() > 40 {
            "..."
        } else {
            written
        }
    }

    /// Whether `value` is a call that a `Final` constant cannot hold, `re.compile("[a-z]+")`: any
    /// but `math.sqrt` and the number types, `f32(2.0)`.
    fn calls_at_run_time(&self, value: NodeId) -> bool {
        const NUMBERS: [&str; 14] = [
            "int",
            "float",
            "bool",
            "i8",
            "i16",
            "i32",
            "i64",
            "u8",
            "u16",
            "u32",
            "u64",
            "f32",
            "f64",
            "math.sqrt",
        ];
        self.tree.kind(value) == SyntaxKind::Call
            && self
                .tree
                .child(value, Role::Function)
                .is_some_and(|function| !NUMBERS.contains(&self.text(function)))
    }

    /// The type of `value` as far as its text alone says: a number, a text, a `bool`, or a list,
    /// `dict`, `set` or tuple of these. `None` when a name or a call would have to be looked up,
    /// and for an empty list or one of several types.
    fn written_type(&self, value: NodeId) -> Option<String> {
        let items = || self.tree.children_with(value, Role::Item);
        Some(match self.tree.kind(value) {
            SyntaxKind::Integer => "int".to_owned(),
            SyntaxKind::Float => "float".to_owned(),
            SyntaxKind::StringLiteral => "str".to_owned(),
            SyntaxKind::True | SyntaxKind::False => "bool".to_owned(),
            SyntaxKind::List => format!("list[{}]", self.shared_type(items().map(Some))?),
            SyntaxKind::Set => format!("set[{}]", self.shared_type(items().map(Some))?),
            SyntaxKind::Tuple => {
                let types: Option<Vec<_>> = items().map(|item| self.written_type(item)).collect();
                format!("tuple[{}]", types?.join(", "))
            }
            SyntaxKind::Dictionary => {
                let part = |role| self.shared_type(items().map(|item| self.tree.child(item, role)));
                format!("dict[{}, {}]", part(Role::Key)?, part(Role::Value)?)
            }
            _ => return None,
        })
    }

    /// The one [`written_type`](Self::written_type) of all `values`, `float` when some are `int`
    /// and some `float`; `None` for any other mix, for no values, and when one is missing.
    fn shared_type(&self, values: impl Iterator<Item = Option<NodeId>>) -> Option<String> {
        let mut shared: Option<String> = None;
        for value in values {
            let found = self.written_type(value?)?;
            shared = Some(match shared.as_deref() {
                None => found,
                Some(before) if before == found => found,
                Some("int" | "float") if matches!(found.as_str(), "int" | "float") => {
                    "float".to_owned()
                }
                Some(_) => return None,
            });
        }
        shared
    }

    /// Checks a statement directly in a class body, which may only declare fields, enum
    /// members and methods.
    pub(crate) fn class_level(&mut self, id: NodeId, previous: Option<NodeId>) {
        match self.tree.kind(id) {
            SyntaxKind::AnnotatedAssign
            | SyntaxKind::Assign
            | SyntaxKind::FunctionDefinition
            | SyntaxKind::Pass
            // Reported by their own checks, with a better message.
            | SyntaxKind::TypeAlias
            | SyntaxKind::Delete
            | SyntaxKind::Global
            | SyntaxKind::Nonlocal => {}
            SyntaxKind::ExpressionStatement if self.is_documentation(id, previous) => {}
            SyntaxKind::ExpressionStatement if self.is_string(id) => self.stray_string(
                id,
                "documentation goes first in the class, or right after the field it documents",
            ),
            _ => self.error(
                "a class body holds only fields, methods and documentation",
                self.tree.span(id),
                "",
                &["move this code into a method"],
            ),
        }
    }

    /// Whether `id`, an expression statement after `previous`, is a documentation string: a
    /// string literal first in a module, class or function, or right after a constant, type
    /// alias, field or enum member that it documents.
    pub(crate) fn is_documentation(&self, id: NodeId, previous: Option<NodeId>) -> bool {
        let follows_declaration = previous.is_some_and(|previous| {
            matches!(
                self.tree.kind(previous),
                SyntaxKind::Assign | SyntaxKind::AnnotatedAssign
            )
        });
        self.is_string(id) && (previous.is_none() || follows_declaration)
    }

    /// Whether `id`, an expression statement, is a string literal on its own line.
    fn is_string(&self, id: NodeId) -> bool {
        self.tree
            .child(id, Role::Value)
            .is_some_and(|value| self.tree.kind(value) == SyntaxKind::StringLiteral)
    }

    /// Reports a string on its own line that is not in a place where it documents anything.
    fn stray_string(&mut self, id: NodeId, hint: &str) {
        self.error(
            "this string documents nothing",
            self.tree.span(id),
            "not in a documentation position",
            &[hint],
        );
    }

    /// Whether `id`, a top-level assignment, assigns one name once, as a type alias does.
    pub(crate) fn assigns_one_name(&self, id: NodeId) -> bool {
        let mut targets = self.tree.children_with(id, Role::Target);
        let first = targets.next();
        targets.next().is_none()
            && first.is_some_and(|target| self.tree.kind(target) == SyntaxKind::Name)
    }

    /// Whether the value of the top-level assignment `id` is shaped like a type, so the
    /// assignment can be a type alias: a name, `a.b`, `T[...]`, `None` or `A | B`. Whether it
    /// really is a type is for the type checker to say. A value of any other shape, such as
    /// `N = 10`, makes a module-level variable, reported as one rather than as a bad type.
    pub(crate) fn is_typelike(&self, id: NodeId) -> bool {
        self.tree
            .child(id, Role::Value)
            .is_some_and(|value| match self.tree.kind(value) {
                SyntaxKind::Name
                | SyntaxKind::Attribute
                | SyntaxKind::Subscript
                | SyntaxKind::None => true,
                SyntaxKind::BinaryOperation => self.tree.node(value).operator() == Operator::BitOr,
                _ => false,
            })
    }

    /// Whether `annotation` is `Final` or `Final[T]`.
    pub(crate) fn is_final(&self, annotation: NodeId) -> bool {
        let name = match self.tree.kind(annotation) {
            SyntaxKind::Subscript => match self.tree.child(annotation, Role::Value) {
                Some(value) => value,
                None => return false,
            },
            _ => annotation,
        };
        self.tree.kind(name) == SyntaxKind::Name && self.text(name) == "Final"
    }

    /// Checks an expression statement in a function: it must be a call, or a documentation
    /// string. Anything else computes a value and throws it away, which is usually a typo.
    pub(crate) fn expression_statement(
        &mut self,
        id: NodeId,
        parent: NodeId,
        previous: Option<NodeId>,
    ) {
        let Some(value) = self.tree.child(id, Role::Value) else {
            return;
        };
        let kind = self.tree.kind(value);
        let is_block_start = matches!(
            self.tree.kind(parent),
            SyntaxKind::FunctionDefinition | SyntaxKind::ClassDefinition
        ) && previous.is_none();
        let accepted = kind == SyntaxKind::Call
            || (kind == SyntaxKind::StringLiteral && is_block_start)
            || (kind == SyntaxKind::Ellipsis
                && (self.is_trait_method(parent) || self.is_builtin_function(parent)))
            || Self::is_rejected_expression(kind)
            || kind == SyntaxKind::Missing;
        if accepted {
            return;
        }
        let comparison = kind == SyntaxKind::Compare
            && self
                .tree
                .children_with(value, Role::Item)
                .next()
                .is_some_and(|comparator| self.tree.node(comparator).operator() == Operator::Equal);
        if kind == SyntaxKind::StringLiteral {
            self.stray_string(id, "documentation goes first in the function");
            return;
        }
        let hint = if comparison {
            "to assign, write `=` instead of `==`"
        } else if kind == SyntaxKind::Ellipsis {
            "write `pass` for an empty block"
        } else {
            "only a call, or a documentation string, can stand on a line by itself"
        };
        self.error(
            "this expression's value is never used",
            self.tree.span(id),
            "computed, then thrown away",
            &[hint],
        );
    }

    /// Whether `function` is decorated `@builtin`, so its body is `...` (decision 0072). The type
    /// checker checks that it is in the standard library and that the body is nothing else.
    fn is_builtin_function(&self, function: NodeId) -> bool {
        self.tree
            .children_with(function, Role::Decorator)
            .filter_map(|decorator| self.tree.child(decorator, Role::Value))
            .any(|value| self.tree.kind(value) == SyntaxKind::Name && self.text(value) == "builtin")
    }

    /// Whether `function` is a method of a trait, a class with the base `Protocol`, whose body
    /// is `...` (decision 0031). The type checker checks that the body is nothing else.
    ///
    /// Cost: a look at each top-level class's statements; a module has tens of them.
    fn is_trait_method(&self, function: NodeId) -> bool {
        self.tree
            .children_with(self.tree.root(), Role::Body)
            .filter(|&statement| self.tree.kind(statement) == SyntaxKind::ClassDefinition)
            .filter(|&class| {
                self.tree
                    .child(class, Role::Arguments)
                    .into_iter()
                    .flat_map(|arguments| self.tree.children(arguments))
                    .any(|base| {
                        self.tree.kind(base) == SyntaxKind::Name && self.text(base) == "Protocol"
                    })
            })
            .any(|class| {
                self.tree
                    .children_with(class, Role::Body)
                    .any(|method| method == function)
            })
    }
}
