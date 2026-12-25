//! `list(values)` and `sorted(values)` of anything a `for` loop goes over (language reference,
//! "Lists", roadmap 1.7.66): a `dict` and its views, `range`, `enumerate`, `zip`, `reversed`, a
//! rank-1 array, a tuple of one type, the characters of a `str` and a list. Each makes a new
//! list, whose elements are copies, or the values themselves of an iterator class, which gives
//! each away.

use super::calls::Arguments;
use super::keys::{Holder, key_error};
use super::{Body, relations};
use database::{File, library_module};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

/// The standard modules whose functions take any iterable where they name a list, as Python's do.
const ITERABLES: [&str; 4] = ["itertools", "statistics", "functools", "math_parts"];

impl<'db> Body<'db> {
    /// The types of `all` the arguments of the call `node` of the built-in `name`, the positional
    /// ones first. The first positional one of `list` and `sorted` may be a call that only a loop
    /// reads, and the `key=` of `sorted` a built-in function.
    pub(super) fn builtin_arguments(
        &mut self,
        (node, name): (NodeId, &str),
        arguments: &Arguments,
        all: &[NodeId],
    ) -> Vec<Type<'db>> {
        let values = match name {
            "list" | "sorted" | "dict" | "sum" => arguments.positional.first(),
            "min" | "max" | "any" | "all" if all.len() == 1 => all.first(),
            _ => None,
        };
        let key = self.key_keyword(name, arguments);
        let mut types = Vec::with_capacity(all.len());
        for argument in all {
            if key == Some(*argument) {
                types.push(self.sort_key(*argument));
                continue;
            }
            let made = matches!(name, "list" | "sorted" | "dict");
            let walked = (made && values == Some(argument))
                .then(|| self.walked_call(*argument))
                .flatten();
            let ty = walked.unwrap_or_else(|| self.expression(*argument, None));
            // `dict(groups)` copies the `dict` inside a `defaultdict`, whose loop gives only keys.
            let table = name == "dict" && self.dict_within(ty).is_some();
            let taken = (values == Some(argument) && !table)
                .then(|| self.taken_from(node, *argument, ty))
                .flatten();
            types.push(taken.unwrap_or(ty));
        }
        if let (&[sequence], [ty]) = (all, &mut types[..]) {
            *ty = self.extreme_sequence(name, sequence, *ty);
        }
        if let (true, Some(&sequence)) = (matches!(name, "sum" | "any" | "all"), values)
            && let TypeKind::Dict { .. } | TypeKind::Tuple(_) = types[0].kind(self.db)
        {
            types[0] = self.made_from(sequence, types[0]).unwrap_or(types[0]);
        }
        types
    }

    /// Marks the sequence of a call of the built-in `name` that reduces one: `max(d.values())` is
    /// the largest of a new list of the values, and `sum(range(10))` the sum of one. Of several
    /// arguments of `min` or `max`, each is a value of its own.
    pub(super) fn take_sequence(&mut self, name: &str, arguments: &Arguments) {
        let (("min" | "max" | "any" | "all", &[sequence]) | ("sum", &[sequence, ..])) =
            (name, &arguments.positional[..])
        else {
            return;
        };
        self.listed.insert(sequence);
    }

    /// The type `min` or `max`, `name`, sees for its only sequence `argument`, of type `ty`: the
    /// list of the keys of a `dict` or of the characters of a `str`, and `ty` for anything else.
    pub(super) fn extreme_sequence(
        &mut self,
        name: &str,
        argument: NodeId,
        ty: Type<'db>,
    ) -> Type<'db> {
        match ty.kind(self.db) {
            TypeKind::Dict { .. } | TypeKind::Str if matches!(name, "min" | "max") => {
                self.made_from(argument, ty).unwrap_or(ty)
            }
            _ => ty,
        }
    }

    /// The type of `dict(source)`, whose argument has type `ty`: a new `dict` of the pairs a
    /// loop over it gives, or a copy of a `dict`. `None` for anything else, a `set` too, which
    /// gives no pairs.
    pub(super) fn dict_made(&mut self, source: NodeId, ty: Type<'db>) -> Option<Type<'db>> {
        if ty.set_item(self.db).is_some() {
            return None;
        }
        if let Some(dict) = self.dict_within(ty) {
            self.refuse_no_copy(source, dict);
            return Some(dict);
        }
        let TypeKind::List(pair) = ty.kind(self.db) else {
            return None;
        };
        let TypeKind::Tuple(parts) = pair.kind(self.db) else {
            return None;
        };
        let &[key, value] = parts.as_slice() else {
            return None;
        };
        if let Some((message, label, hint)) = key_error(self.db, key, Holder::Dict) {
            return Some(self.lowerer.error(source, &message, label, Some(&hint)));
        }
        self.refuse_no_copy(source, ty);
        Some(Type::new(self.db, TypeKind::Dict { key, value }))
    }

    /// The type of the list the call `node` of `list` or `sorted` makes of `argument`, a class
    /// of type `ty` that a `for` loop walks: a loop over it, whose values the list owns. `sum`,
    /// `min`, `max`, `any` and `all` reduce such a list. `None` for any other type.
    ///
    /// The loop's calls are recorded at the call's list of arguments, since the call and the
    /// argument may each be a call with a record of its own, and so is the type of the list.
    pub(super) fn taken_from(
        &mut self,
        node: NodeId,
        argument: NodeId,
        ty: Type<'db>,
    ) -> Option<Type<'db>> {
        if !matches!(ty.kind(self.db), TypeKind::Struct(_)) || self.is_path(ty) {
            return None;
        }
        let place = self.tree.child(node, Role::Arguments)?;
        let statement = self.iterating.replace(place);
        let element = self.user_iteration(argument, ty);
        self.iterating = statement;
        let list = self.list_of(element?);
        self.typed.expressions.insert(types::Key(place), list);
        Some(list)
    }

    /// Marks the arguments of a call of the function `name` of `file` that stand for a list, when
    /// that is a file of the library: where a program's own function is given `list(range(3))`, the
    /// library's take the call as it is, as Python's take any iterable, and get a new list of what
    /// it gives.
    ///
    /// Every module takes a call that only a loop reads, such as `range(3)`, `d.items()` or
    /// `zip(xs, ys)`. Those of [`ITERABLES`] take a `str`, an array, a tuple or a `dict` too; in
    /// any other, text given for a list of texts is more likely a mistake than its characters. The
    /// first argument of `itertools.repeat` is one value, whatever it is.
    pub(super) fn take_iterables(&mut self, (file, name): (File, NodeId), arguments: &Arguments) {
        let source = file.source(self.db);
        let Some(module) = library_module(source.name()) else {
            return;
        };
        let function = self.db.parse(file).tree().text(name, source.text());
        if (module, function) == ("itertools", "repeat") {
            return;
        }
        let sequence = |name: &str| !matches!(name, "fillvalue" | "function" | "initial");
        let keywords = arguments.keywords.iter();
        let keywords = keywords.filter(|(name, _)| sequence(self.tree.text(*name, self.text)));
        // `reduce(function, iterable, initial)` starts from a value, which may be text.
        let first = usize::from(module == "functools");
        let end = if first == 1 { 2 } else { usize::MAX };
        let positional = arguments.positional.iter().take(end).skip(first).copied();
        let all: Vec<NodeId> = positional
            .chain(keywords.map(|&(_, value)| value))
            .collect();
        if ITERABLES.contains(&module) {
            self.iterables.extend(all.iter().copied());
        }
        self.listed.extend(all);
    }

    /// The type a function that takes any iterable sees for `argument`, of type `ty`: the list
    /// made of a `str`, an array, a tuple or a `dict`, and `ty` for anything else.
    pub(super) fn taken_as_list(&mut self, argument: NodeId, ty: Type<'db>) -> Type<'db> {
        match ty.kind(self.db) {
            TypeKind::List(_) => ty,
            _ => self.made_from(argument, ty).unwrap_or(ty),
        }
    }

    /// The type of the call `list(values)`, whose arguments have `types`; `None` for any other
    /// call and when no list of the values is built. For `sorted(values)`, puts the type of the
    /// list it sorts first in `types`.
    pub(super) fn list_made(
        &mut self,
        name: &str,
        arguments: &Arguments,
        types: &mut [Type<'db>],
    ) -> Option<Type<'db>> {
        if name == "dict" && types.len() == 1 {
            return self.dict_made(arguments.positional[0], types[0]);
        }
        if !matches!(name, "list" | "sorted") {
            return None;
        }
        let &values = arguments.positional.first()?;
        let list = self.made_from(values, types[0])?;
        if name == "list" && types.len() == 1 {
            return Some(list);
        }
        types[0] = list;
        None
    }

    /// The list `argument` stands for as the values of `list` or `sorted`, when it is a call
    /// that only a loop reads: `d.items()`, `range(n)`, `zip(a, b)`. `None` for any other
    /// expression, which has a type of its own.
    pub(super) fn walked_call(&mut self, argument: NodeId) -> Option<Type<'db>> {
        if self.tree.kind(argument) != SyntaxKind::Call {
            return None;
        }
        let element = if self.calls_iterator(argument) {
            self.iteration(argument)
        } else {
            self.dict_iteration(argument)?
        };
        Some(self.list_of(element))
    }

    /// Whether `argument`, already checked, is a call that only a loop reads, so that a call it is
    /// given to makes a list of its own of it.
    pub(super) fn is_walked_call(&self, argument: NodeId) -> bool {
        self.calls_iterator(argument) || self.dict_view_receiver(argument).is_some()
    }

    /// Whether `node` is a call of `range`, `enumerate`, `zip` or `reversed`.
    fn calls_iterator(&self, node: NodeId) -> bool {
        ["range", "enumerate", "zip", "reversed"]
            .iter()
            .any(|name| self.calls_builtin(node, name))
    }

    /// The type of `list(argument)`, or of the list `sorted(argument)` puts in order, where
    /// `argument` has type `ty`; `None` when no list of it is built. Reports elements that have
    /// no copy.
    pub(super) fn made_from(&mut self, argument: NodeId, ty: Type<'db>) -> Option<Type<'db>> {
        let element = match ty.kind(self.db) {
            TypeKind::Dict { key, .. } => *key,
            TypeKind::List(element) | TypeKind::Array { element, rank: 1 } => *element,
            TypeKind::Fixed { element, shape } if shape.rank() == 1 => *element,
            TypeKind::Tuple(items) if items.windows(2).all(|pair| pair[0] == pair[1]) => {
                *items.first()?
            }
            TypeKind::Str => ty,
            TypeKind::TextArray => Type::new(self.db, TypeKind::Str),
            TypeKind::OptionalArray(element) => Type::new(self.db, TypeKind::Optional(*element)),
            _ => return None,
        };
        // What a type parameter's value owns is known only at each call.
        if relations::is_open(self.db, element) && self.moves(element) {
            return None;
        }
        let list = self.list_of(element);
        self.refuse_no_copy(argument, list);
        Some(list)
    }

    /// The type of a list of `element`s.
    fn list_of(&self, element: Type<'db>) -> Type<'db> {
        Type::new(self.db, TypeKind::List(element))
    }
}
