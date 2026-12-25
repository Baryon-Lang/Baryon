//! `prange` loops that run on a GPU (decision 0099). A loop whose body uses a `DeviceArray` is
//! compiled for the GPU that holds it, with no word in the source to say so, and its body
//! follows these rules beside the ones every parallel loop follows (the `parallel` module):
//!
//! - Every array it uses is on the GPU: an `Array` of the host is an error, and so is a value
//!   that holds one.
//! - It holds numbers, with a unit or without, `bool`, `Fixed` arrays, enums, and tuples and
//!   structs of those. Text, lists, dicts, new arrays, files and `print` are errors.
//! - It catches nothing: there is no `try` in it.
//! - It takes no `accumulate=` (the `accumulate` module).
//! - The loop itself can fail with `DeviceError`, as a call can.
//!
//! What the functions it calls do is for the backend to refuse, which reports it at the loop.

use super::Body;
use super::parallel::Parallel;
use database::Definition;
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Key, Type, TypeKind};

impl<'db> Body<'db> {
    /// When the `prange` loop `statement`, whose body has been checked, uses a `DeviceArray`:
    /// checks its body by the rules above, and records that the loop can fail with
    /// `DeviceError`, which is also how lowering knows that it runs on the GPU.
    pub(super) fn device_loop(&mut self, statement: NodeId, parallel: &Parallel) {
        let mut nodes = Vec::new();
        for child in self.tree.children_with(statement, Role::Body) {
            self.computed(child, &mut nodes);
        }
        let Some(device) = nodes.iter().copied().find(|&node| {
            self.typed
                .expression(node)
                .is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::DeviceArray { .. }))
        }) else {
            return;
        };
        for &node in &nodes {
            if let Some((message, label, hint)) = self.not_in_device_loop(node) {
                self.refuse_in_device_loop(node, device, &message, label, hint);
                break;
            }
        }
        let Some(error) = self.library_class_in(super::device::MODULE, "DeviceError") else {
            return;
        };
        self.typed.errors.insert(Key(statement), vec![error]);
        let what = "this loop runs on a GPU, so it can fail with";
        self.propagate(parallel.call, what, &[error]);
    }

    /// Adds `node` and everything inside it to `out`, in source order, but for the message of
    /// an `assert`, which nothing computes.
    fn computed(&self, node: NodeId, out: &mut Vec<NodeId>) {
        out.push(node);
        for child in self.tree.children(node) {
            if self.tree.node(child).role() != Role::Message {
                self.computed(child, out);
            }
        }
    }

    /// Why `node` cannot be in the body of a loop on a GPU, as a message, a label and a hint, or
    /// `None` when it can.
    fn not_in_device_loop(&self, node: NodeId) -> Option<(String, &'static str, &'static str)> {
        match self.tree.kind(node) {
            SyntaxKind::Try => {
                return Some((
                    "a loop on a GPU cannot catch errors".to_owned(),
                    "`try` in the loop",
                    "count what goes wrong with `failed += 1`, and look at the count after the \
                     loop",
                ));
            }
            SyntaxKind::Call => {
                let function = self.tree.child(node, Role::Function)?;
                if let Some(Definition::Builtin("print")) = self.lowerer.definition(function) {
                    return Some((
                        "a loop on a GPU cannot print".to_owned(),
                        "no output from here",
                        "store what to print in a `DeviceArray`, and print `d.to_host()` after \
                         the loop",
                    ));
                }
            }
            _ => {}
        }
        let ty = self.typed.expression(node)?;
        if let (TypeKind::Array { .. }, SyntaxKind::Call) = (ty.kind(self.db), self.tree.kind(node))
        {
            return Some((
                "a loop on a GPU cannot make an array".to_owned(),
                "a new array",
                "make it before the loop with `gpu.zeros`, with a row or an element for each \
                 iteration; for a few numbers of its own, use a `Fixed` array",
            ));
        }
        if let TypeKind::Array { .. } = ty.kind(self.db) {
            let name = self.tree.text(node, self.text);
            return Some((
                format!("`{name}` is an array of the host, and this loop runs on a GPU"),
                "not on the GPU",
                "copy it before the loop with `gpu.to_device(a)`, and use the copy here",
            ));
        }
        if let TypeKind::Quantity { value, .. } = ty.kind(self.db)
            && let TypeKind::Array { .. } = value.kind(self.db)
        {
            let name = self.tree.text(node, self.text);
            return Some((
                format!("`{name}` is an array of the host, and this loop runs on a GPU"),
                "not on the GPU",
                "copy its numbers before the loop with `gpu.to_device(a.value)`, and give each \
                 one its unit here, `d[i] * u.km`",
            ));
        }
        let refused = self.not_on_device(ty)?;
        Some((
            format!(
                "a loop on a GPU cannot use a value of type `{}`: {refused}",
                self.show(ty)
            ),
            "cannot be on a GPU",
            "its body holds numbers, `bool`, `Fixed` arrays, enums, device arrays, and tuples \
             and structs of those (decision 0099)",
        ))
    }

    /// Reports `node` of a loop that runs on a GPU because of `device`, with that use as the
    /// second place.
    fn refuse_in_device_loop(
        &mut self,
        node: NodeId,
        device: NodeId,
        message: &str,
        label: &str,
        hint: &str,
    ) {
        let array = self.tree.text(device, self.text);
        let diagnostic = Diagnostic::error(message.to_owned())
            .with_primary(self.tree.span(node), label.to_owned())
            .with_secondary(
                self.tree.span(device),
                format!("`{array}` is on a GPU, so the loop runs there"),
            )
            .with_note(hint.to_owned());
        self.lowerer.diagnostics.push(diagnostic);
    }

    /// Why a value of type `ty` cannot be on a GPU, as the end of a sentence, or `None` when it
    /// can: numbers and quantities, `bool`, `Fixed` arrays, enums, device arrays, and tuples and
    /// structs of those. A type parameter's value and an unknown one pass: the backend sees the type that
    /// takes its place.
    pub(super) fn not_on_device(&self, ty: Type<'db>) -> Option<&'static str> {
        Some(match ty.kind(self.db) {
            TypeKind::Primitive(_)
            | TypeKind::None
            | TypeKind::Enum(_)
            // Its fields, each with the struct's type arguments, are checked where the body uses
            // them, and all of them once the loop is compiled.
            | TypeKind::Struct(_)
            | TypeKind::Unknown
            | TypeKind::Parameter { .. }
            | TypeKind::Function { .. }
            | TypeKind::Fallible { .. } => return None,
            TypeKind::DeviceArray { element, .. } | TypeKind::Fixed { element, .. } => {
                return self.not_on_device(*element);
            }
            TypeKind::Tuple(items) => {
                return items.iter().find_map(|&item| self.not_on_device(item));
            }
            TypeKind::Str | TypeKind::TextArray => "text stays on the host",
            TypeKind::List(_) | TypeKind::Dict { .. } => {
                "a collection that can grow stays on the host"
            }
            TypeKind::Array { .. } | TypeKind::OptionalArray(_) => {
                "it is an array of the host's memory"
            }
            TypeKind::DataFrame { .. } => "a frame stays on the host",
            TypeKind::Standard(_) => "it belongs to the host",
            TypeKind::Callable { .. } => "a function held as a value cannot be called there",
            TypeKind::Optional(_) | TypeKind::Union(_) => {
                "a value of one of several types on a GPU is not built yet"
            }
            // The compiled program holds a quantity as its number, and a unit not at all.
            TypeKind::Unit(_) => return None,
            TypeKind::Quantity { value, .. } => return self.not_on_device(*value),
            TypeKind::Unpacked(_) => "`*args` cannot be used there",
        })
    }
}
