//! Bytes held in memory as numbers, and back (decision 0036 as amended, roadmap 1.14.6):
//! `Array.frombuffer(data, dtype, count, offset)` and `a.tobytes()`, with `NumPy`'s names.
//!
//! `frombuffer` gives an `Array[T, 1]`, where `T` is the `dtype` argument, else the element type
//! the context needs, else `f64`, as `NumPy`'s default is. The bytes become the elements as
//! they are, so `T` is a type every pattern of bytes is a value of, as for `Array.fromfile`.
//! `tobytes` gives an `Array[u8, 1]` and takes an array of such elements. Neither can fail in a
//! way a program handles: a count or an offset out of range panics, as a slice does.

use super::Body;
use super::calls::Arguments;
use syntax::NodeId;
use types::{Call, Callee, Float, Integer, Key, Primitive, Type, TypeKind};

/// What `Array.frombuffer` takes, for its messages.
const FROMBUFFER: &str = "for example `Array.frombuffer(data, f64)` or \
                          `Array.frombuffer(data, f32, count=1024, offset=8192)`";

impl<'db> Body<'db> {
    /// `Array.frombuffer(data)`, with an optional `dtype`, `count` and `offset`, each positional
    /// in that order or by keyword. `expected` is the type the context needs. Records the call
    /// with the bytes, the count and the offset, the last two `None` where left out.
    pub(super) fn array_frombuffer(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let [data, mut dtype, mut count, mut offset] = {
            let mut positional = arguments.positional.iter().copied();
            [(); 4].map(|()| positional.next())
        };
        let mut wrong = data.is_none() || arguments.positional.len() > 4;
        for &(name, value) in &arguments.keywords {
            let slot = match self.tree.text(name, self.text) {
                "dtype" => &mut dtype,
                "count" => &mut count,
                "offset" => &mut offset,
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
                "`Array.frombuffer` takes bytes and an optional `dtype`, `count` and `offset`",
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
        for (argument, what) in [(count, "a count is"), (offset, "an offset is")] {
            if let Some(argument) = argument {
                let found = self.expression(argument, Some(int));
                self.expect(argument, int, found, what);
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
        let call = Call {
            callee: Callee::Builtin("Array.frombuffer".to_owned()),
            type_arguments: Vec::new(),
            arguments: [Some(data), count, offset]
                .into_iter()
                .map(|argument| argument.map(Key))
                .collect(),
        };
        self.typed.calls.insert(Key(node), call);
        Type::new(self.db, TypeKind::Array { element, rank: 1 })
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
            "tofile" => self.array_tofile(node, arguments),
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
