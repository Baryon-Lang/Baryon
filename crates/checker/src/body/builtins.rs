//! Calls to the language's built-in names: the built-in functions, and the iterators `range`,
//! `prange`, `enumerate`, `zip` and `reversed` in a `for` loop. The number conversions, such as
//! `f64(n)`, are the `number_conversions` module's.

use super::calls::Arguments;
use super::{Body, relations};
use crate::traits::Trait;
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Call, Callee, Integer, Key, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// A call to one of the language's names: a number conversion such as `f64(n)`, or a
    /// built-in function.
    pub(super) fn builtin(&mut self, node: NodeId, name: &str, arguments: &Arguments) -> Type<'db> {
        // `concat` reads the frames of its list one by one, so the list is not typed as a list.
        if name == "concat" {
            return self.frame_concat(node, arguments);
        }
        if name == "int"
            && let Some(ty) = self.integer_in_base(node, arguments)
        {
            return ty;
        }
        if matches!(name, "cut" | "qcut") {
            return self.frame_bins(node, name, arguments);
        }
        if let Some(ty) = self.keyword_builtin(node, name, arguments) {
            return ty;
        }
        self.take_sequence(name, arguments);
        if matches!(name, "min" | "max") && !arguments.keywords.is_empty() {
            return self.extreme_with(node, name, arguments);
        }
        if let Some(ty) = self.everyday_builtin(node, name, arguments) {
            return ty;
        }
        let all: Vec<NodeId> = arguments
            .positional
            .iter()
            .copied()
            .chain(arguments.keywords.iter().map(|&(_, value)| value))
            .collect();
        self.generator_start(name, arguments);
        let mut types = self.builtin_arguments((node, name), arguments, &all);
        self.lend_to_builtin(name, &all);
        if let Some(ty) = self.struct_absolute(node, name, (&all, &types)) {
            return ty;
        }
        if self.needs_present(name, arguments, &types) {
            return self.lowerer.unknown();
        }
        if let Some(list) = self.list_made(name, arguments, &mut types) {
            return list;
        }
        if let Some(unbuilt) = self.array_builtin_unbuilt(name, &all, &types) {
            return unbuilt;
        }
        let given = types.first().copied();
        let unit = match self.builtin_units((node, name), &all, &mut types) {
            Some(Err(error)) => return error,
            Some(Ok(unit)) => unit,
            None => None,
        };
        let ty = self.typed_builtin(node, name, arguments, (&all, &types));
        // `round(distance)` keeps its unit, so it stays a float where a number gives an `int`.
        match (name, given.and_then(|ty| self.quantity_parts(ty))) {
            ("round", Some((value, _))) if types.len() == 1 && self.is_number(ty) => {
                self.with_unit(value, unit)
            }
            _ => self.with_unit(ty, unit),
        }
    }

    /// The type of the call `node` of the built-in `name` whose arguments, `all` in order,
    /// have the types `types`, once [`builtin`](Self::builtin) has typed them.
    fn typed_builtin(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
        (all, types): (&[NodeId], &[Type<'db>]),
    ) -> Type<'db> {
        if let Some(ty) = self.unit_builtin(name, all, types) {
            return ty;
        }
        if let Some(ty) = self.class_conversion(node, name, all, types) {
            return ty;
        }
        let wrong = self.wrong_builtin_kind(name, all, types);
        if let Some(refused) = wrong.or_else(|| self.unbuilt_builtin(node, name, arguments, types))
        {
            return refused;
        }
        if let Some(target) = Primitive::from_name(name) {
            return self.number_conversion(node, name, target, all, types);
        }
        if let Some(ty) = self.complex_builtin(node, name, all, types) {
            return ty;
        }
        if matches!(name, "sum" | "min" | "max")
            && let Some(ty) = self.reduction(node, name, arguments, types)
        {
            return ty;
        }
        if matches!(name, "any" | "all") {
            return self.truth_of(node, name, arguments, types);
        }
        if name == "sorted" {
            return self.sorted(node, arguments, types);
        }
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        match (name, types) {
            ("str" | "repr", [value]) => self.text_of(all[0], *value),
            ("hex" | "bin" | "oct", _) => self.digits_of(node, name, (all, types)),
            ("print", _) => {
                for (&argument, &ty) in all.iter().zip(types) {
                    self.shown(argument, ty);
                }
                let keywords = &types[arguments.positional.len()..];
                self.print_keywords(arguments, keywords);
                self.print_target(node, arguments, keywords)
            }
            ("input", _) => self.input(node, arguments, types),
            ("len", [value]) => match self.class_length(node, all[0], *value) {
                Some(length) => length,
                None => self.length_of(all[0], *value, int),
            },
            ("round", [value])
                if self.is_number(*value)
                    || matches!(
                        value.kind(self.db),
                        TypeKind::Primitive(Primitive::Bool) | TypeKind::Parameter { .. }
                    ) =>
            {
                self.round_one(all[0], *value, int)
            }
            // Python counts `True` as 1, so its absolute value is a whole number.
            ("abs", [value])
                if matches!(value.kind(self.db), TypeKind::Primitive(Primitive::Bool)) =>
            {
                int
            }
            ("abs" | "round", [value, ..])
                if let Some(refused) = self.no_size_of(node, name, *value) =>
            {
                refused
            }
            ("abs", [value]) => *value,
            ("round", [value, digits]) => self.round_to_digits(all[1], *value, *digits),
            ("min" | "max", [first, rest @ ..]) if !rest.is_empty() => {
                self.several(name, all, *first, rest)
            }
            ("min" | "max", &[tuple]) if let TypeKind::Tuple(items) = tuple.kind(self.db) => {
                self.extreme_item(name, all[0], items)
            }
            ("range" | "prange" | "enumerate" | "zip" | "reversed" | "simd", _) => {
                self.iterator_value(node, name)
            }
            _ => self.makes_no_value(node, name, types),
        }
    }

    /// Reports each positional argument of the built-in `name`, of types `types`, that may be
    /// `None` where the built-in needs a value: a number conversion, `len`, `abs`, `round`,
    /// `min`, `max`, `sum`, `any`, `all` and `sorted` (roadmap 1.9.152). Returns whether any
    /// was reported.
    /// `print`, `str` and `repr` show `None`, so they take one.
    fn needs_present(&mut self, name: &str, arguments: &Arguments, types: &[Type<'db>]) -> bool {
        let needs = Primitive::from_name(name).is_some()
            || matches!(
                name,
                "len" | "abs" | "round" | "min" | "max" | "sum" | "any" | "all" | "sorted" | "list"
            );
        let mut reported = false;
        if needs {
            for (&argument, &ty) in arguments.positional.iter().zip(types) {
                reported |= self.maybe_none(argument, ty);
            }
        }
        reported
    }

    /// Checks `print`'s keyword arguments, whose types are `types`: `sep=` and `end=`, each a
    /// `str` or `None`, as Python allows. `file=` and `flush=`, the only others, are checked
    /// with the standard streams (the `streams` module).
    fn print_keywords(&mut self, arguments: &Arguments, types: &[Type<'db>]) {
        for (&(name, value), &ty) in arguments.keywords.iter().zip(types) {
            let written = self.tree.text(name, self.text);
            if written == "file" || written == "flush" {
                continue;
            }
            if written != "sep" && written != "end" {
                let message = format!("`print` has no parameter `{written}`");
                self.lowerer.error(
                    name,
                    &message,
                    "unknown parameter",
                    Some(
                        "`print` takes the values to write, then `sep=`, `end=`, `file=` and \
                         `flush=`",
                    ),
                );
                continue;
            }
            let text = matches!(ty.kind(self.db), TypeKind::Str | TypeKind::None);
            if !text && !relations::is_unknown(self.db, ty) {
                let message = format!(
                    "`{written}=` takes a `str` or `None`, found `{}`",
                    self.show(ty)
                );
                let hint = self.parameter_hint(ty, "str");
                self.lowerer
                    .error(value, &message, "not a `str`", hint.as_deref());
            }
        }
    }

    /// The element type of a `for` loop over `range`, `prange`, `simd(range(...))`, `enumerate`,
    /// `zip` or `reversed`, or `None` when the iterator is not a call to one of them.
    pub(super) fn builtin_iteration(&mut self, iterator: NodeId) -> Option<Type<'db>> {
        if self.tree.kind(iterator) != SyntaxKind::Call {
            return None;
        }
        let function = self.tree.child(iterator, Role::Function)?;
        let Some(Definition::Builtin(name)) = self.lowerer.definition(function) else {
            return None;
        };
        let arguments = self.arguments(iterator);
        if let Some(ty) = self.starred_built_in(name, &arguments) {
            return Some(ty);
        }
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        match *name {
            "range" | "prange" => {
                if *name == "range" && self.no_keywords("range", &arguments).is_some() {
                    return Some(int);
                }
                let mut element: Option<Type<'db>> = None;
                for &argument in &arguments.positional {
                    let found = self.expression(argument, Some(element.unwrap_or(int)));
                    if self.maybe_none(argument, found) {
                        continue;
                    }
                    let is_integer = matches!(
                        found.kind(self.db),
                        TypeKind::Primitive(Primitive::Integer(_))
                    );
                    if !is_integer && !relations::is_unknown(self.db, found) {
                        let message =
                            format!("`{name}` counts in integers, found `{}`", self.show(found));
                        let hint = self.parameter_hint(found, "i64");
                        self.lowerer
                            .error(argument, &message, "not an integer", hint.as_deref());
                    } else if is_integer && element.is_none() {
                        element = Some(found);
                    }
                }
                if *name == "prange" {
                    self.wrapped_loop_kind(iterator, name);
                    self.prange_counts(&arguments.positional, element.unwrap_or(int));
                    self.prange_keywords(&arguments);
                }
                self.range_count(iterator, name, arguments.positional.len());
                Some(element.unwrap_or(int))
            }
            "simd" => {
                self.wrapped_loop_kind(iterator, name);
                let range = match arguments.positional.as_slice() {
                    [range]
                        if arguments.keywords.is_empty() && self.calls_builtin(*range, "range") =>
                    {
                        Some(*range)
                    }
                    _ => None,
                };
                if let Some(range) = range {
                    // The inner `range` call is recorded too, for lowering to read its bounds.
                    let element = self.builtin_iteration(range)?;
                    if let Some(function) = self.tree.child(range, Role::Function) {
                        let inner = self.arguments(range);
                        self.record_builtin(range, function, &inner, element);
                    }
                    return Some(element);
                }
                let keywords = arguments.keywords.iter().map(|&(_, value)| value);
                for argument in arguments.positional.iter().copied().chain(keywords) {
                    self.expression(argument, None);
                }
                self.lowerer.error(
                    iterator,
                    "`simd` takes one `range(...)`",
                    "not `simd(range(...))`",
                    Some("write the loop as `for i in simd(range(n)):`"),
                );
                Some(int)
            }
            "enumerate" => {
                let element = match arguments.positional.first() {
                    Some(&sequence) => self.by_position(name, sequence),
                    None => self.lowerer.unknown(),
                };
                self.enumerate_start(iterator, &arguments, int);
                Some(Type::new(self.db, TypeKind::Tuple(vec![int, element])))
            }
            "reversed" => Some(self.reversed(iterator, &arguments)),
            "zip" => {
                if let Some(refused) = self.zip_refused(iterator, &arguments) {
                    return Some(refused);
                }
                let elements = arguments
                    .positional
                    .iter()
                    .map(|&sequence| self.by_position(name, sequence))
                    .collect();
                Some(Type::new(self.db, TypeKind::Tuple(elements)))
            }
            _ => None,
        }
    }

    /// Checks the count to start from in `enumerate(sequence, start)` at `iterator`, written
    /// second or as `start=`, which is an integer converted to `int`, as the count is. Python
    /// takes nothing else.
    fn enumerate_start(&mut self, iterator: NodeId, arguments: &Arguments, int: Type<'db>) {
        let mut starts: Vec<NodeId> = arguments.positional.iter().skip(1).copied().collect();
        for &(name, value) in &arguments.keywords {
            if self.tree.text(name, self.text) == "start" {
                starts.push(value);
            } else {
                self.expression(value, None);
                let message = format!(
                    "`enumerate` has no parameter `{}`",
                    self.tree.text(name, self.text)
                );
                self.lowerer.error(
                    name,
                    &message,
                    "unknown parameter",
                    Some("`enumerate` takes the sequence, then `start=`"),
                );
            }
        }
        for &start in &starts {
            let found = self.expression(start, Some(int));
            let is_integer = matches!(
                found.kind(self.db),
                TypeKind::Primitive(Primitive::Integer(_))
            );
            if !is_integer && !relations::is_unknown(self.db, found) {
                let message = format!(
                    "`enumerate` counts in integers, found `{}`",
                    self.show(found)
                );
                let hint = self.parameter_hint(found, "i64");
                self.lowerer
                    .error(start, &message, "not an integer", hint.as_deref());
            }
        }
        if arguments.positional.is_empty() || starts.len() > 1 {
            self.lowerer.error(
                iterator,
                "`enumerate` takes one sequence and at most one start",
                "wrong number of arguments",
                Some("write `enumerate(values)` or `enumerate(values, start=1)`"),
            );
        }
    }

    /// The element type of `reversed(sequence)` at `iterator`: the sequence's own element,
    /// from the last to the first. Like Python, it reverses a sequence whose length is known,
    /// such as a list, an array or a `range`, and not `enumerate` or `zip`, which only count
    /// forward.
    fn reversed(&mut self, iterator: NodeId, arguments: &Arguments) -> Type<'db> {
        for &(_, value) in &arguments.keywords {
            self.expression(value, None);
        }
        let [sequence] = arguments.positional.as_slice() else {
            for &argument in &arguments.positional {
                self.expression(argument, None);
            }
            return self.lowerer.error(
                iterator,
                "`reversed` takes one sequence",
                "wrong number of arguments",
                None,
            );
        };
        let element = self.by_position("reversed", *sequence);
        if !arguments.keywords.is_empty() {
            return self.lowerer.error(
                iterator,
                "`reversed` takes no keyword arguments",
                "unknown parameter",
                None,
            );
        }
        if self.calls_builtin(*sequence, "enumerate") || self.calls_builtin(*sequence, "zip") {
            return self.lowerer.error(
                *sequence,
                "`reversed` needs a sequence, and this counts forward only",
                "not reversible",
                Some("reverse the sequences inside: `zip(reversed(a), reversed(b))`"),
            );
        }
        element
    }

    /// Records the call `node` of `function` for the stages after the checker, when it calls
    /// something the language provides rather than a declared function: a conversion such as
    /// `f64(x)` or `Vec3(1.0, 0.0, 0.0)`, which builds `ty`, a built-in function, a `math`
    /// function such as `math.sqrt`, an `Array` or `Fixed` function, or a method of a list or
    /// array, whose receiver comes first. A call the checker could not resolve, after an error,
    /// is not recorded.
    pub(super) fn record_builtin(
        &mut self,
        node: NodeId,
        function: NodeId,
        arguments: &Arguments,
        ty: Type<'db>,
    ) {
        let mut receiver = None;
        let callee = match (self.tree.kind(function), self.lowerer.definition(function)) {
            (_, Some(Definition::Builtin(name))) if Primitive::from_name(name).is_some() => {
                // `int(text)` has the type `Raises[int, ValueError]`; it still builds an `int`.
                match ty.kind(self.db) {
                    TypeKind::Fallible { value, .. } => Callee::Conversion(*value),
                    _ => Callee::Conversion(ty),
                }
            }
            (_, Some(Definition::Builtin(name))) => Callee::Builtin((*name).to_owned()),
            (
                _,
                Some(Definition::Standard {
                    module: "math",
                    member: Some(member),
                }),
            ) if !matches!(ty.kind(self.db), TypeKind::Unknown) => {
                Callee::Builtin(format!("math.{member}"))
            }
            (
                _,
                Some(Definition::Standard {
                    module: module @ ("random" | "sys" | "os" | "time"),
                    member: Some(member),
                }),
            ) if !matches!(ty.kind(self.db), TypeKind::Unknown) => {
                Callee::Builtin(format!("{module}.{member}"))
            }
            (_, Some(Definition::Item(..)))
                if matches!(ty.kind(self.db), TypeKind::Fixed { .. }) =>
            {
                Callee::Conversion(ty)
            }
            (SyntaxKind::Attribute, None) => {
                let (Some(value), Some(attribute)) = (
                    self.tree.child(function, Role::Value),
                    self.tree.child(function, Role::Attribute),
                ) else {
                    return;
                };
                let method = self.tree.text(attribute, self.text);
                // `Array[f64, 1].zeros(n)` and `Fixed[f64, (3,)].zeros()` name the class through a
                // subscript.
                let class = (self.tree.kind(value) == SyntaxKind::Subscript)
                    .then(|| self.tree.child(value, Role::Value))
                    .flatten()
                    .filter(|&class| {
                        matches!(
                            self.lowerer.definition(class),
                            Some(Definition::Builtin("Array" | "Fixed"))
                        )
                    });
                let owner = match self.lowerer.definition(class.unwrap_or(value)) {
                    Some(Definition::Builtin("Array")) => "Array",
                    Some(Definition::Builtin("Fixed") | Definition::Item(..)) => "Fixed",
                    _ => {
                        receiver = Some(value);
                        // A method of a quantity's array is the array's (decision 0078).
                        let held = self.typed.expression(value);
                        let held = held.map(|ty| self.unit_view(ty).0);
                        match held.map(|ty| ty.kind(self.db)) {
                            Some(TypeKind::List(_)) => "list",
                            Some(TypeKind::Dict { .. }) => "dict",
                            Some(
                                TypeKind::Array { .. }
                                | TypeKind::TextArray
                                | TypeKind::OptionalArray(_),
                            ) => "Array",
                            Some(TypeKind::Fixed { .. }) => "Fixed",
                            Some(TypeKind::DataFrame { .. }) => "DataFrame",
                            Some(TypeKind::Standard(standard)) => standard.name(),
                            _ => return,
                        }
                    }
                };
                Callee::Builtin(format!("{owner}.{method}"))
            }
            _ => return,
        };
        let written = receiver
            .into_iter()
            .chain(arguments.positional.iter().copied())
            .chain(arguments.keywords.iter().map(|&(_, value)| value))
            .map(|argument| Some(Key(argument)))
            .collect();
        let call = Call {
            callee,
            type_arguments: Vec::new(),
            arguments: written,
        };
        self.typed.calls.insert(Key(node), call);
    }

    /// The type of `round(value)` with one argument, `argument`, of type `value`: an integer.
    /// `round(True)` is `1`, and a `Float` type parameter's value rounds as its instance's float
    /// does (roadmap 1.9.431); any other type parameter may stand for a list or a struct, which
    /// Python cannot round, so it is reported.
    fn round_one(&mut self, argument: NodeId, value: Type<'db>, int: Type<'db>) -> Type<'db> {
        if !matches!(value.kind(self.db), TypeKind::Parameter { .. })
            || self.trait_of(value) == Some(Trait::Float)
        {
            return int;
        }
        let message = format!("`round` of a `{}` is not built yet", self.show(value));
        let hint = "bound the type parameter by `Float`: `[T: Float]` (roadmap 1.9.431)";
        self.lowerer
            .error(argument, &message, "not built yet", Some(hint))
    }
}
