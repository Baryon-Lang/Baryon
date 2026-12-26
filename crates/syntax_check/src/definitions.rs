//! Checks on definitions: where a function may be, its decorators, and a class's bases and
//! decorators.

use crate::{Checker, Scope};
use source::Span;
use syntax::{Flags, NodeId, Role, SyntaxKind};

/// The bases that say what a class is: a struct, a copy struct, an error type, a warning
/// category (decision 0082), an enum or a trait.
const KIND_BASES: [&str; 6] = ["Struct", "Copy", "Exception", "Warning", "Enum", "Protocol"];

/// The function decorators the language has: `@test` and `@bench` mark functions for the test
/// runner, `@elementwise` marks a standard-library function that applies to arrays element by
/// element (decision 0073), and `@builtin` one that the runtime implements (decision 0072). The
/// type checker reports the last two outside the standard library, so the note below names only
/// the first two.
const DECORATORS: [&str; 4] = ["test", "bench", "elementwise", "builtin"];

impl Checker<'_> {
    /// Checks a function definition: where it is, `async`, and its decorators.
    pub(crate) fn function(&mut self, id: NodeId, scope: Scope) {
        let name = self.tree.child(id, Role::Name);
        let name_span = name.map_or_else(|| self.tree.span(id), |name| self.tree.span(name));
        if scope == Scope::Function {
            self.error(
                "functions cannot be defined inside functions",
                name_span,
                "a nested function",
                &[
                    "nested functions are not in version 0",
                    "move it to the top level of the module, and pass what it uses as parameters",
                ],
            );
        }
        if self.tree.node(id).flags().contains(Flags::ASYNC) {
            let from = self
                .tree
                .children_with(id, Role::Decorator)
                .last()
                .map_or(self.tree.node(id).start(), |decorator| {
                    self.tree.node(decorator).end()
                });
            let span = self.keyword("async", from, name_span.start(), name_span);
            self.report_async("async", span);
        }
        self.decorators(id, scope);
    }

    /// Whether the decorator `value` is `deprecated(...)` or `warnings.deprecated(...)`, which
    /// marks a function, method or class as deprecated (decision 0082). The type checker reads
    /// its message and warns at each call.
    fn is_deprecated(&self, value: NodeId) -> bool {
        self.tree.kind(value) == SyntaxKind::Call
            && self
                .tree
                .child(value, Role::Function)
                .is_some_and(|function| {
                    matches!(
                        (self.tree.kind(function), self.text(function)),
                        (SyntaxKind::Name, "deprecated")
                            | (SyntaxKind::Attribute, "warnings.deprecated")
                    )
                })
    }

    /// Whether the decorator `value` is `cached_property` or `functools.cached_property`, which
    /// marks a property that keeps the value of its first read (decision 0125).
    fn is_kept(&self, value: NodeId) -> bool {
        matches!(
            (self.tree.kind(value), self.text(value)),
            (SyntaxKind::Name, "cached_property")
                | (SyntaxKind::Attribute, "functools.cached_property")
        )
    }

    /// Checks a function's decorators: only `@test`, `@bench`, `@elementwise`,
    /// `@builtin` and `@deprecated` exist, and on a method `@property` (decision 0083) and
    /// `@cached_property` (decision 0125). A setter, `@jd.setter`, gets an error of its own: a
    /// property is read-only.
    fn decorators(&mut self, id: NodeId, scope: Scope) {
        let decorators: Vec<NodeId> = self.tree.children_with(id, Role::Decorator).collect();
        for decorator in decorators {
            let value = self.tree.child(decorator, Role::Value);
            let named = |name: &str| {
                value.is_some_and(|value| {
                    self.tree.kind(value) == SyntaxKind::Name && self.text(value) == name
                })
            };
            let known = DECORATORS.iter().any(|name| named(name))
                || value.is_some_and(|value| self.is_deprecated(value))
                || (scope == Scope::Class
                    && (named("property") || value.is_some_and(|value| self.is_kept(value))));
            let setter = value.is_some_and(|value| {
                self.tree.kind(value) == SyntaxKind::Attribute
                    && self
                        .tree
                        .child(value, Role::Attribute)
                        .is_some_and(|attribute| {
                            matches!(self.text(attribute), "setter" | "deleter" | "getter")
                        })
            });
            if setter {
                self.error(
                    "a property is read-only",
                    self.tree.span(decorator),
                    "no setters in this version",
                    &[
                        "a property is computed from the struct's fields; assign those instead \
                       (decision 0083)",
                    ],
                );
            } else if !known
                && (named("property") || value.is_some_and(|value| self.is_kept(value)))
            {
                let name = value.map_or("property", |value| self.text(value));
                self.error(
                    &format!("`@{name}` is for a method of a struct"),
                    self.tree.span(decorator),
                    "not in a class",
                    &["a function outside a class is called with parentheses"],
                );
            } else if !known {
                self.error(
                    "this decorator is not supported",
                    self.tree.span(decorator),
                    "",
                    &[
                        "the function decorators are `@test` and `@bench`, which mark test and \
                         benchmark functions, `@deprecated(\"message\")`, and `@property` on a \
                         struct's method",
                    ],
                );
            }
        }
    }

    /// Checks a class definition: its bases and its decorators. A class takes exactly one of
    /// the bases `Struct`, `Struct, Copy`, `Exception`, `Enum` and `Protocol`: there is no
    /// inheritance (decision 0015). Any other name among the bases must be a trait, which only
    /// the type checker can tell, since it needs to know what the name refers to (decision
    /// 0031); `Protocol` goes last, as Python requires.
    pub(crate) fn class(&mut self, id: NodeId) {
        self.class_decorators(id);
        let name = self
            .tree
            .child(id, Role::Name)
            .map_or("Name", |name| self.text(name));
        let Some(arguments) = self.tree.child(id, Role::Arguments) else {
            let span = self
                .tree
                .child(id, Role::Name)
                .map_or_else(|| self.tree.span(id), |name| self.tree.span(name));
            let suggestion = format!("for a struct, write `class {name}(Struct):`");
            self.error(
                "a class needs a base: `Struct`, `Exception`, `Enum` or `Protocol`",
                span,
                "no base",
                &[
                    "the base says what the class is: a struct, an error type, an enum or a trait",
                    &suggestion,
                ],
            );
            return;
        };
        let mut bases = Vec::new();
        let mut others = false;
        let mut valid = true;
        let items: Vec<NodeId> = self.tree.children(arguments).collect();
        for &base in &items {
            let text = self.text(base);
            let kind = self.tree.kind(base);
            if kind == SyntaxKind::Name && KIND_BASES.contains(&text) {
                bases.push(text);
            } else if matches!(kind, SyntaxKind::Name | SyntaxKind::Attribute) {
                // A trait, or a class the type checker reports as inheritance.
                others = true;
            } else {
                valid = false;
                if kind == SyntaxKind::Keyword {
                    self.error(
                        format!("class keyword `{text}` is not supported"),
                        self.tree.span(base),
                        "",
                        &["metaclasses and class keywords are not in version 0"],
                    );
                } else {
                    self.error(
                        format!("a class cannot inherit from `{text}`"),
                        self.tree.span(base),
                        "not a name",
                        &[
                            "there is no class inheritance (decision 0015)",
                            "a class's bases say what it is, and name the traits it implements",
                        ],
                    );
                }
            }
        }
        let allowed: [&[&str]; 6] = [
            &["Struct"],
            &["Struct", "Copy"],
            &["Exception"],
            &["Warning"],
            &["Enum"],
            &["Protocol"],
        ];
        // With no base of its own beside trait names, the type checker says what is missing.
        let unnamed = bases.is_empty() && others;
        if valid && !unnamed && !allowed.contains(&bases.as_slice()) {
            self.error(
                "these bases cannot be combined",
                self.tree.span(arguments),
                "",
                &[
                    "a class's bases are `Struct`, `Struct, Copy`, `Exception`, `Warning`, \
                     `Enum` or `Protocol`, and the traits it implements",
                ],
            );
        }
        if bases == ["Warning"] {
            self.category_body(id);
        }
        let last = items.last().copied();
        if bases == ["Protocol"]
            && last.is_some_and(|last| self.text(last) != "Protocol")
            && let Some(protocol) = items.iter().find(|&&base| self.text(base) == "Protocol")
        {
            self.error(
                "`Protocol` goes after the traits a trait requires",
                self.tree.span(*protocol),
                "move it to the end",
                &[&format!(
                    "for example `class {name}(Body, Charged, Protocol)`, the order Python \
                     requires (decision 0031)"
                )],
            );
        }
    }

    /// Checks the body of a warning category, a class with the base `Warning` (decision 0082):
    /// a category only names a kind of warning, so its body holds a docstring, `pass` or `...`,
    /// and no fields or methods.
    fn category_body(&mut self, id: NodeId) {
        let statements: Vec<NodeId> = self.tree.children_with(id, Role::Body).collect();
        for statement in statements {
            let plain = match self.tree.kind(statement) {
                SyntaxKind::Pass => true,
                SyntaxKind::ExpressionStatement => self
                    .tree
                    .child(statement, Role::Value)
                    .is_some_and(|value| {
                        matches!(
                            self.tree.kind(value),
                            SyntaxKind::StringLiteral | SyntaxKind::Ellipsis
                        )
                    }),
                _ => false,
            };
            if !plain {
                self.error(
                    "a warning category has no fields or methods",
                    self.tree.span(statement),
                    "not allowed in a category",
                    &[
                        "a category only names a kind of warning; the message says what \
                         happened: `warnings.warn(\"dubious year\", ErfaWarning)` (decision 0082)",
                    ],
                );
            }
        }
    }

    /// Checks a class's decorators: `@layout("C")`, only on a class with the base `Struct`
    /// (decision 0017), `@default_types(...)`, only on a generic class (decision 0091), and
    /// `@deprecated(...)`.
    /// Which bases may be combined is checked with the bases.
    fn class_decorators(&mut self, id: NodeId) {
        let is_struct = self
            .tree
            .child(id, Role::Arguments)
            .into_iter()
            .flat_map(|arguments| self.tree.children(arguments))
            .any(|base| self.tree.kind(base) == SyntaxKind::Name && self.text(base) == "Struct");
        let decorators: Vec<NodeId> = self.tree.children_with(id, Role::Decorator).collect();
        for decorator in decorators {
            let span = self.tree.span(decorator);
            let Some(value) = self.tree.child(decorator, Role::Value) else {
                continue;
            };
            if self.is_deprecated(value) {
                continue;
            }
            let call = (self.tree.kind(value) == SyntaxKind::Call)
                .then(|| self.tree.child(value, Role::Function))
                .flatten();
            let named = call.unwrap_or(value);
            let name = (self.tree.kind(named) == SyntaxKind::Name).then(|| self.text(named));
            if name == Some("default_types") && call.is_some() {
                self.default_types(id, span);
                continue;
            }
            if name == Some("dataclass") {
                self.error(
                    "`@dataclass` is not needed",
                    span,
                    "",
                    &["a class with the base `Struct` is one already: `class Star(Struct):`"],
                );
                continue;
            }
            if name != Some("layout") {
                self.error(
                    "this decorator is not supported",
                    span,
                    "",
                    &[
                        "the class decorators are `@layout(\"C\")`, which keeps a struct's fields \
                         in the order written without the padding warning, \
                         `@default_types(...)`, which gives a generic class's default type \
                         arguments, and `@deprecated(\"message\")`",
                    ],
                );
                continue;
            }
            if !self.is_c_layout(value) {
                self.error(
                    "`@layout` takes one argument, `\"C\"`",
                    span,
                    "",
                    &[
                        "C layout is the only one: fields in the order written, each at the next \
                         offset its alignment allows",
                    ],
                );
                continue;
            }
            if !is_struct {
                self.error(
                    "`@layout` applies only to structs",
                    span,
                    "",
                    &[
                        "enums and error types are never shared with other programs byte for \
                         byte, so their layout is the compiler's",
                    ],
                );
            }
        }
    }

    /// Checks `@default_types(...)` on the class `id`, at `span`: it applies only to a class
    /// with type parameters, whose declaration checks the types it names (decision 0091).
    fn default_types(&mut self, id: NodeId, span: Span) {
        if self.tree.child(id, Role::TypeParameters).is_none() {
            self.error(
                "`@default_types` applies only to a generic class",
                span,
                "",
                &[
                    "it names the type argument each type parameter takes where nothing else \
                     says, as `@default_types(f64)` on `class SkyCoord[V]`",
                ],
            );
        }
    }

    /// Whether the decorator expression `value` is exactly `layout("C")`.
    fn is_c_layout(&self, value: NodeId) -> bool {
        if self.tree.kind(value) != SyntaxKind::Call {
            return false;
        }
        let items: Vec<NodeId> = self
            .tree
            .child(value, Role::Arguments)
            .into_iter()
            .flat_map(|arguments| self.tree.children(arguments))
            .collect();
        matches!(items.as_slice(), [only]
            if self.tree.kind(*only) == SyntaxKind::StringLiteral
                && ["\"C\"", "'C'"].contains(&self.text(*only)))
    }
}
