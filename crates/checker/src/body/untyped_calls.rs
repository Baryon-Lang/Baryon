//! Calls the checker cannot give a type to, reported where they are written (roadmap 1.9.48 and
//! 1.9.49) instead of passing on an unknown type that a later stage stops on with a message
//! about itself, such as "the compiler cannot handle this call yet":
//!
//! - a type parameter called as a conversion, `T(0)`, under a bound other than `Number` or
//!   `Float`, the two that allow it (decision 0066);
//! - a method called on a value whose type is a type parameter with no trait that has the
//!   method, `x.copy()` for `def last[T](xs: list[T])`;
//! - a generic function or constructor whose arguments do not fix one of its type parameters,
//!   `make()` for `def make[T]() -> list[T]`;
//! - a built-in constructor with its type arguments written, `Array[f64, 1]([1.0])` or
//!   `DataFrame[Trade]({...})`, which only a user struct takes (decision 0066; the
//!   `written_constructors` module);
//! - a member a standard module does not have, `math.nothing(1.0)`, or `cond(a)` after
//!   `from linalg import cond` (roadmap 1.9.52), and such a member read as a value with no
//!   call, `zlib.nothing` or `math.sqrt` (roadmap 1.9.56).
//!
//! ```text
//! error: `T` is a type parameter, which cannot be called
//! ```

use super::Body;
use super::calls::Arguments;
use super::process::READ_ONLY_ENVIRONMENT;
use super::relations;
use crate::outline::{Kind, outline};
use crate::standard_members::reference_note;
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Key, Signature, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of `function(arguments)` at `node` when `function` is a type parameter in
    /// scope, `T(0)`, which converts under `Number` or `Float` and is an error otherwise, or a
    /// class with its type arguments written, `Box[f64]([])`, or a built-in one, which is an
    /// error (the `written_constructors` module). A name whose import has its own error is unknown
    /// here. `None` for any other call.
    pub(super) fn untyped_call(
        &mut self,
        node: NodeId,
        function: NodeId,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        match self.tree.kind(function) {
            SyntaxKind::Name if self.lowerer.refused_import(function) => {
                Some(self.untyped(arguments))
            }
            SyntaxKind::Name => {
                let &Definition::Local(binding) = self.lowerer.definition(function)? else {
                    return None;
                };
                if !self.lowerer.is_type_parameter(binding) {
                    return None;
                }
                let name = self.tree.text(function, self.text);
                if let Some(ty) = self.parameter_conversion(node, name, binding, arguments) {
                    return Some(ty);
                }
                self.untyped(arguments);
                let message = format!("`{name}` is a type parameter, which cannot be called");
                Some(self.lowerer.error(
                    node,
                    &message,
                    "not a function",
                    Some(
                        "a type parameter converts a number only under `Number` or `Float`, as \
                         `T(n)`; a conversion otherwise names a number type, such as `f64(n)`",
                    ),
                ))
            }
            SyntaxKind::Subscript => {
                let class = self.tree.child(function, Role::Value)?;
                let &Definition::Item(file, name) = self.lowerer.definition(class)? else {
                    let &Definition::Builtin(builtin) = self.lowerer.definition(class)? else {
                        return None;
                    };
                    return Some(self.written_builtin(node, function, builtin, arguments));
                };
                if !matches!(
                    outline(self.db, file).get(name).map(|entry| &entry.kind),
                    Some(Kind::Class(_))
                ) {
                    return None;
                }
                self.written_constructor(node, function, (file, name), arguments)
            }
            _ => None,
        }
    }

    /// The error for the method called at `function`, an `Attribute` node, on `base`, a type
    /// parameter with no trait that has it: `x.copy()` for `def last[T](xs: list[T])`.
    pub(super) fn parameter_method(
        &mut self,
        function: NodeId,
        base: Type<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        self.untyped(arguments);
        let attribute = self.tree.child(function, Role::Attribute);
        let name = attribute.map_or("", |attribute| self.tree.text(attribute, self.text));
        let message = format!("`{}` has no method `{name}`", self.show(base));
        self.lowerer.error(
            function,
            &message,
            "not known for a type parameter",
            Some(
                "a type parameter has only what its bound allows, and a trait has methods \
                 only: bound it by a trait that lists the method",
            ),
        )
    }

    /// Reports a type parameter of the generic function or constructor called at `node` that
    /// no argument fixed, and returns the unknown type: `make()` for
    /// `def make[T]() -> list[T]`. Nothing is reported when checking the call reported an
    /// error already, its count of errors grown past `before`: a wrong argument leaves its
    /// type parameter unfixed too. Nor is it when a parameter's type is unknown, from an error
    /// reported where the function is declared, such as `Array[T | None, 1]` (roadmap
    /// 1.9.73): no argument can fix a type parameter that parameter no longer names. Nor is it
    /// when an argument has no type, from an error reported in it, such as an undefined name.
    pub(super) fn unfixed_type_argument(
        &mut self,
        (node, before): (NodeId, usize),
        callee: &str,
        signature: &Signature<'db>,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let undefined = |&value: &NodeId| {
            let ty = self.typed.expression(value);
            ty.is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::Unknown))
        };
        let keywords = arguments.keywords.iter().map(|(_, value)| value);
        if !self.lowerer.diagnostics.is_empty()
            && arguments.positional.iter().chain(keywords).any(undefined)
        {
            return None;
        }
        if self.lowerer.diagnostics.len() > before
            || signature
                .parameters
                .iter()
                .any(|parameter| relations::is_unknown(self.db, parameter.ty))
        {
            return None;
        }
        let call = self.typed.calls.get(&Key(node))?;
        let (file, name) = signature
            .type_parameters
            .iter()
            .zip(&call.type_arguments)
            .find_map(|(parameter, argument)| match parameter.kind(self.db) {
                TypeKind::Parameter { file, name } if relations::is_unknown(self.db, *argument) => {
                    Some((*file, *name))
                }
                _ => None,
            })?;
        let written = self
            .db
            .parse(file)
            .tree()
            .text(name, file.source(self.db).text());
        let message = format!("`{callee}` does not say what `{written}` is from its arguments");
        let hint = format!(
            "a type argument is never written at a call; give the function a parameter whose \
             argument fixes `{written}`"
        );
        Some(
            self.lowerer
                .error(node, &message, "type argument not found", Some(&hint)),
        )
    }

    /// The error for the call `node` of `module.member`, a member the standard module `module`
    /// does not have: neither its library source (decision 0038) nor the compiler defines it,
    /// as for `cond` after `from linalg import cond`.
    pub(super) fn missing_member(
        &mut self,
        node: NodeId,
        (module, member): (&str, &str),
        arguments: &Arguments,
    ) -> Type<'db> {
        self.untyped(arguments);
        if (module, member) == ("enum", "auto") {
            return self.lowerer.error(
                node,
                "`auto()` is the value of an enum member",
                "not a member's value",
                Some("write it in the class, such as `GAS = auto()`"),
            );
        }
        let message = format!("`{module}.{member}` is not in Baryon yet");
        let hint = python_member_note(module, member).unwrap_or_else(|| reference_note(module));
        self.lowerer.error(node, &message, "not built", Some(&hint))
    }

    /// The type of `module.member` read as a value at `node`, where `member` is no constant the
    /// compiler builds in and `expected` is the type wanted there. A function of `math` is one
    /// ([`math_value`](Self::math_value)). Anything else, such as `zlib.nothing`, is an error,
    /// as only a call of another built-in function has a type (roadmap 1.9.56).
    pub(super) fn standard_value(
        &mut self,
        node: NodeId,
        (module, member): (&str, &str),
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        if module == "math"
            && let Some(ty) = self.math_value(member, expected)
        {
            return ty;
        }
        let message = format!("`{module}.{member}` is not a value in Baryon");
        let hint = python_member_note(module, member).or_else(|| self.near_unit(module, member));
        let hint = hint.unwrap_or_else(|| format!(
            "only a module's constants, such as `math.pi`, and most functions of `math` are read \
             without a call; the language reference lists what `{module}` has"
        ));
        self.lowerer
            .error(node, &message, "not a constant", Some(&hint))
    }

    /// A call the checker has no rule for, at `node`, whose callee resolved to `resolved`: the
    /// error for a member a standard module does not have, or else the unknown type, as for
    /// a callee whose own error was reported where it is named.
    pub(super) fn unresolved_call(
        &mut self,
        node: NodeId,
        resolved: Option<&Definition>,
        arguments: &Arguments,
    ) -> Type<'db> {
        match resolved {
            Some(&Definition::Standard {
                module,
                member: Some(ref member),
            }) => {
                let member = member.clone();
                self.missing_member(node, (module, &member), arguments)
            }
            Some(Definition::Module(_) | Definition::Standard { .. }) => {
                self.called_module(node, arguments)
            }
            _ => self.untyped(arguments),
        }
    }

    /// Reports the call `node` of a module, `time()` after `import time`. Several modules of Python
    /// hold a function or a class of their own name, which is the one meant.
    fn called_module(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        self.untyped(arguments);
        let function = self.tree.child(node, Role::Function);
        let name = function.map_or("", |function| self.tree.text(function, self.text));
        let hint = match name {
            "time" | "datetime" | "glob" => format!(
                "call the one inside it, `{name}.{name}(...)`, or import that: `from {name} import {name}`"
            ),
            _ => python_member_note(name, name)
                .unwrap_or_else(|| format!("call a function of it: `{name}.name(...)`")),
        };
        let message = format!("`{name}` is a module and cannot be called");
        self.lowerer
            .unbuilt(node, &message, "a module", Some(&hint))
    }
}

/// What to write instead of `module.member`, a function Python programmers reach for first and
/// Baryon does another way: `random`'s functions on a generator nobody named, pyplot's functions
/// on the current axes, `csv`'s writers, Pillow's other modules, `AstroPy`'s tables and `SciPy`'s
/// functions. `None` for any other member.
pub(crate) fn python_member_note(module: &str, member: &str) -> Option<String> {
    match (module, member) {
        (
            "random",
            "random" | "seed" | "uniform" | "randint" | "randrange" | "gauss" | "normalvariate"
            | "choice" | "choices" | "shuffle" | "sample" | "expovariate" | "triangular"
            | "getrandbits",
        ) => Some(format!(
            "every random number comes from a generator you make with its seed: \
             `rng = random.Random(42)`, then `rng.{member}(...)` gives Python's numbers for that \
             seed"
        )),
        ("random", "rand" | "randn" | "normal" | "integers") => Some(
            "every random number comes from a generator you make with its seed: \
             `from random import default_rng`, `rng = default_rng(42)`, then `rng.random()` is \
             the next number from 0 up to 1"
                .to_owned(),
        ),
        ("argparse", "ArgumentParser") => Some(
            "the arguments are the fields of a class, `class Options(Struct, Fields):` with \
             `path: str` and `lines: int = 10`, and `options = argparse.parse_args(Options)` reads \
             them"
                .to_owned(),
        ),
        ("re", "error") => {
            Some("it is `re.PatternError` here, and only `re.try_compile` raises it".to_owned())
        }
        ("os", "putenv" | "unsetenv") => Some(READ_ONLY_ENVIRONMENT.to_owned()),
        ("byplot", _) => crate::matplotlib_names::module_note(member),
        ("csv", "writer" | "DictWriter") => Some(
            "write each row's text: `f.write(\",\".join(cells) + \"\\n\")`, or a whole table with \
             `df.to_csv(path)`"
                .to_owned(),
        ),
        ("images", _) => crate::pillow_names::module_note(member).map(str::to_owned),
        _ => crate::astropy_names::module_note(module, member)
            .or_else(|| crate::scipy_names::module_note(module, member))
            .or_else(|| crate::photutils_names::module_note(module, member))
            .map(str::to_owned),
    }
}
