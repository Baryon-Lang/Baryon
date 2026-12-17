//! Bytes held in memory as numbers, and back (decision 0036 as amended, roadmap 1.14.6):
//! `Array.frombuffer(data, dtype, count, offset)` and `a.tobytes()`, with `NumPy`'s names.
//!
//! `frombuffer` gives an `Array[T, 1]`, where `T` is the `dtype` argument, else the element type
//! the context needs, else `f64`, as `NumPy`'s default is. The bytes become the elements as
//! they are, so `T` is a type every pattern of bytes is a value of, as for `Array.fromfile`.
//! `stride` sets the bytes from one element's start to the next, so one field of fixed-size
//! records is read in one call, and `byteorder`, a literal `"<"`, `">"` or `"="` (or
//! `"little"`, `"big"`, `"native"`), says the bytes are little- or big-endian; `">"` turns
//! each number around as it is copied, so it needs a number type that is not complex.
//! `tobytes` gives an `Array[u8, 1]` and takes an array of such elements. Neither can fail in a
//! way a program handles: a count or an offset out of range panics, as a slice does.

use super::Body;
use super::calls::Arguments;
use syntax::NodeId;
use types::{Call, Callee, Float, Integer, Key, Primitive, Type, TypeKind};

/// What `Array.frombuffer` takes, for its messages.
const FROMBUFFER: &str = "for example `Array.frombuffer(data, f64)` or \
                          `Array.frombuffer(data, f64, offset=8, stride=20, byteorder=\">\")`";

impl<'db> Body<'db> {
    /// `Array.frombuffer(data)`, with an optional `dtype`, `count`, `offset`, `stride` and
    /// `byteorder`, each positional in that order or by keyword. `expected` is the type the
    /// context needs. Records the call with the bytes, the count, the offset, the stride and
    /// the byte order, each `None` where left out.
    pub(super) fn array_frombuffer(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let [
            data,
            mut dtype,
            mut count,
            mut offset,
            mut stride,
            mut order,
        ] = {
            let mut positional = arguments.positional.iter().copied();
            [(); 6].map(|()| positional.next())
        };
        let mut wrong = data.is_none() || arguments.positional.len() > 6;
        for &(name, value) in &arguments.keywords {
            let slot = match self.tree.text(name, self.text) {
                "dtype" => &mut dtype,
                "count" => &mut count,
                "offset" => &mut offset,
                "stride" => &mut stride,
                "byteorder" => &mut order,
                _ => {
                    wrong = true;
                    continue;
                }
            };
            wrong |= slot.replace(value).is_some();
        }
        let Some(data) = data.filter(|_| !wrong) else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`Array.frombuffer` takes bytes and an optional `dtype`, `count`, `offset`, \
                 `stride` and `byteorder`",
                "wrong arguments",
                Some(FROMBUFFER),
            );
        };
        let bytes = self.bytes_type();
        let found = self.expression(data, Some(bytes));
        self.expect(data, bytes, found, "the bytes are");
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        // In the order the call computes them, as written (roadmap 1.9.1173).
        let whats = ["a count is", "an offset is", "a stride is"];
        let given = [count, offset, stride];
        for position in self.source_order(&given) {
            if let Some(argument) = given[position] {
                let found = self.expression(argument, Some(int));
                self.expect(argument, int, found, whats[position]);
            }
        }
        let context = match expected.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Array { element, rank: 1 }) => Some(*element),
            _ => None,
        };
        let element = dtype
            .map(|dtype| self.lowerer.lower(dtype))
            .or(context)
            .unwrap_or_else(|| {
                Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)))
            });
        if matches!(element.kind(self.db), TypeKind::Unknown) {
            return self.lowerer.unknown();
        }
        if !self.is_plain_data(element) {
            let message = format!(
                "`Array.frombuffer` cannot read elements of type `{}`",
                self.show(element)
            );
            return self.lowerer.error(
                dtype.unwrap_or(node),
                &message,
                "not plain data",
                Some(
                    "the bytes become the elements as they are, so the element type is a \
                     number, a `bool`, a `Fixed` array of them or a `Copy` struct of them, \
                     written out",
                ),
            );
        }
        if let Some(order) = order
            && !self.byte_order(order, element)
        {
            return self.lowerer.unknown();
        }
        let call = Call {
            callee: Callee::Builtin("Array.frombuffer".to_owned()),
            type_arguments: Vec::new(),
            arguments: [Some(data), count, offset, stride, order]
                .into_iter()
                .map(|argument| argument.map(Key))
                .collect(),
        };
        self.typed.calls.insert(Key(node), call);
        Type::new(self.db, TypeKind::Array { element, rank: 1 })
    }

    /// Checks `frombuffer`'s `byteorder` argument `order` for elements of type `element`: a
    /// string literal naming a byte order, and, for big-endian, a number type that is not
    /// complex, whose bytes can be turned around as one value. Reports an error and gives
    /// `false` otherwise.
    fn byte_order(&mut self, order: NodeId, element: Type<'db>) -> bool {
        let text = Type::new(self.db, TypeKind::Str);
        self.expression(order, Some(text));
        let Some(big) = self.literal_text(order).and_then(byte_order_is_big) else {
            self.lowerer.error(
                order,
                "`byteorder` is written as a string literal: `\"<\"`, `\">\"` or `\"=\"`",
                "not a byte order",
                Some(
                    "`\"<\"` or `\"little\"` for little-endian bytes, `\">\"` or `\"big\"` \
                     for big-endian, `\"=\"` or `\"native\"` for the machine's own",
                ),
            );
            return false;
        };
        let number = matches!(
            element.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(_) | Primitive::Float(_))
        );
        if big && !number {
            let message = format!(
                "`byteorder=\">\"` cannot turn around elements of type `{}`",
                self.show(element)
            );
            self.lowerer.error(
                order,
                &message,
                "not a whole number or a float",
                Some(
                    "big-endian bytes are read into a whole number or a float type; read a \
                     struct's fields one at a time, each with its own `offset` and `stride`",
                ),
            );
            return false;
        }
        true
    }

    /// `a.tofile(path)`, `a.tobytes()` or `a.astype(dtype)`, the method `name`, on the `Array`
    /// type `base`: the methods an `Array` has and a `Fixed` array does not.
    pub(super) fn array_only(
        &mut self,
        node: NodeId,
        name: &str,
        base: Type<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let TypeKind::Array { element, rank } = *base.kind(self.db) else {
            return self.untyped(arguments);
        };
        match name {
            "tofile" => self.array_tofile(node, element, arguments),
            "astype" => self.array_astype(node, (element, rank), arguments),
            _ => self.array_tobytes(node, element, arguments),
        }
    }

    /// `a.tobytes()` on an `Array` whose elements have the type `element`: no arguments.
    fn array_tobytes(
        &mut self,
        node: NodeId,
        element: Type<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        if !arguments.positional.is_empty() || !arguments.keywords.is_empty() {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`tobytes` takes no arguments",
                "wrong arguments",
                Some("it gives the array's elements as bytes, `raw = a.tobytes()`"),
            );
        }
        if !self.is_plain_data(element) {
            let message = format!(
                "`tobytes` cannot give the bytes of elements of type `{}` yet",
                self.show(element)
            );
            return self.lowerer.error(
                node,
                &message,
                "not plain data",
                Some(
                    "the elements are a number, a `bool`, a `Fixed` array of them or a `Copy` \
                     struct of them",
                ),
            );
        }
        self.bytes_type()
    }

    /// `Array[u8, 1]`, the type that holds bytes.
    fn bytes_type(&self) -> Type<'db> {
        let element = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::U8)),
        );
        Type::new(self.db, TypeKind::Array { element, rank: 1 })
    }
}

/// Whether the byte order `text` names is big-endian: `Some(true)` for `">"` and `"big"`,
/// `Some(false)` for `"<"`, `"little"`, `"="` and `"native"`, since every platform Baryon
/// supports is little-endian, and `None` for anything else.
pub(crate) fn byte_order_is_big(text: &str) -> Option<bool> {
    match text {
        ">" | "big" => Some(true),
        "<" | "little" | "=" | "native" => Some(false),
        _ => None,
    }
}
