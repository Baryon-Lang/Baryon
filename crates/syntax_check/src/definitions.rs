//! Checks on definitions: where a function may be, its decorators, and a class's bases and
//! decorators.

use crate::{Checker, Scope};
use source::Span;
use syntax::{Flags, NodeId, Role, SyntaxKind};

/// The bases that say what a class is: a struct, a copy struct, an error type, an enum or a
/// trait.
const KIND_BASES: [&str; 5] = ["Struct", "Copy", "Exception", "Enum", "Protocol"];

/// The function decorators the language has: `@test` and `@bench` mark functions for the test
/// runner, and `@elementwise` marks a standard-library function that applies to arrays element
/// by element (decision 0073). The type checker reports `@elementwise` outside the standard
/// library, so the note below names only the first two.
const DECORATORS: [&str; 3] = ["test", "bench", "elementwise"];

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

    /// Checks a function's decorators: only `@test`, `@bench` and `@elementwise` exist, and
    /// `@property` on a method (decision 0083). A setter, `@jd.setter`, gets an error of its
    /// own: a property is read-only.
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
                || (scope == Scope::Class && named("property"));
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
            } else if named("property") && !known {
                self.error(
                    "`@property` is for a method of a struct",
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
                        "the only function decorators are `@test` and `@bench`, which mark test \
                         and benchmark functions, and `@property` on a struct's method",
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
        let allowed: [&[&str]; 5] = [
            &["Struct"],
            &["Struct", "Copy"],
            &["Exception"],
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
                    "a class's bases are `Struct`, `Struct, Copy`, `Exception`, `Enum` or \
                     `Protocol`, and the traits it implements",
                ],
            );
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

    /// Checks a class's decorators: `@layout("C")`, only on a class with the base `Struct`
    /// (decision 0017), and `@default_types(...)`, only on a generic class (decision 0091).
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
            let call = (self.tree.kind(value) == SyntaxKind::Call)
                .then(|| self.tree.child(value, Role::Function))
                .flatten();
            let named = call.unwrap_or(value);
            let name = (self.tree.kind(named) == SyntaxKind::Name).then(|| self.text(named));
            if name == Some("default_types") && call.is_some() {
                self.default_types(id, span);
                continue;
            }
            if name != Some("layout") {
                self.error(
                    "this decorator is not supported",
                    span,
                    "",
                    &[
                        "the class decorators are `@layout(\"C\")`, which keeps a struct's fields \
                         in the order written without the padding warning, and \
                         `@default_types(...)`, which gives a generic class's default type \
                         arguments",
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
