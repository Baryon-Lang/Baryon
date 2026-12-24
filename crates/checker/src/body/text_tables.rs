//! Text tables of numbers (decision 0043): `Array.loadtxt(fname)` and `Array.savetxt(fname, X)`,
//! with `NumPy`'s names.
//!
//! Both are written in Baryon, in the standard library's `<std>/arrays.byn` (decision 0038), so
//! each call here is checked as a call of the library function that fits, and lowered as any
//! call of a function is. `loadtxt` picks its function by the rank the context needs: a table,
//! `Array[f64, 2]`, unless the context needs a rank-1 array or `usecols` names one column.
//! `savetxt` picks its function by the rank of the array it writes, and by whether `fmt` is left
//! out, a `str` or a list. `NumPy` has the array second, but each library function takes it
//! first, so the array is checked here and passed as the call's receiver.
//!
//! The first version reads and writes `f64` only, and every keyword `NumPy` has that is not
//! built yet is an error that names it, never silently ignored.

use super::Body;
use super::calls::Arguments;
use super::exclusive::Passed;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Callee, Declaration, Float, Integer, Item, Primitive, Type, TypeKind};

/// `NumPy`'s keywords of `loadtxt` that the first version does not take.
const LOADTXT_LATER: [&str; 6] = [
    "converters",
    "unpack",
    "ndmin",
    "encoding",
    "quotechar",
    "like",
];

/// `NumPy`'s keywords of `savetxt` that the first version does not take.
const SAVETXT_LATER: [&str; 1] = ["encoding"];

/// How many columns the `usecols` of a call of `Array.loadtxt` names, as far as the call shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Columns {
    /// One, as a whole number.
    One,
    /// One, as a list or tuple written out.
    ListOfOne,
    /// Any number of them, as a list.
    List,
    /// All of the file's, since `usecols` is left out.
    All,
}

impl<'db> Body<'db> {
    /// `Array.loadtxt(fname)`, with an optional `dtype` by position or keyword and the rest of
    /// its arguments by keyword. `expected` is the type the context needs, which picks the rank.
    pub(super) fn array_loadtxt(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let mut dtype = arguments.positional.get(1).copied();
        let mut keywords = Vec::new();
        for &(name, value) in &arguments.keywords {
            if self.tree.text(name, self.text) == "dtype" && dtype.is_none() {
                dtype = Some(value);
            } else {
                keywords.push((name, value));
            }
        }
        if arguments.positional.len() > 2 {
            return self.table_error(
                node,
                arguments,
                (
                    "`Array.loadtxt` takes `fname` and `dtype` by position",
                    "too many by position",
                ),
                "pass the rest by keyword, such as `delimiter=\",\"`",
            );
        }
        if let Some(dtype) = dtype {
            let element = self.lowerer.lower(dtype);
            if !self.is_f64(element) {
                return self.table_error(
                    dtype,
                    arguments,
                    (
                        "`Array.loadtxt` reads `f64` numbers only in this version",
                        "not built yet",
                    ),
                    "leave out `dtype`, or write `dtype=f64`, and convert the array after",
                );
            }
        }
        if let Some(problem) = self.later_keyword(&keywords, &LOADTXT_LATER, "Array.loadtxt") {
            return self.table_error(
                problem.0,
                arguments,
                (&problem.1, "not built yet"),
                &problem.2,
            );
        }
        let early = self.early_usecols(arguments, &keywords);
        let columns = self.named_columns(arguments);
        let vector = match expected.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Array { rank, .. }) => *rank == 1,
            _ => matches!(columns, Columns::One | Columns::ListOfOne),
        };
        let function = match (columns, vector) {
            (Columns::One, true) => "loadtxt_column_vector",
            (Columns::One, false) => "loadtxt_column",
            (Columns::ListOfOne | Columns::List, true) => "loadtxt_columns_vector",
            (Columns::ListOfOne | Columns::List, false) => "loadtxt_columns",
            (Columns::All, true) => "loadtxt_vector",
            (Columns::All, false) => "loadtxt",
        };
        let Some((file, name)) = self.library_function("arrays", function) else {
            return self.table_error(
                node,
                arguments,
                (
                    "`Array.loadtxt` is missing from the standard library",
                    "cannot be typed",
                ),
                "the compiler adds the library's files to every package (decision 0038)",
            );
        };
        let given = Arguments {
            positional: arguments.positional.iter().copied().take(1).collect(),
            keywords,
        };
        let ty = self.call_item(node, "Array.loadtxt", file, name, &given);
        self.forget_early(&early);
        ty
    }

    /// Checks the `usecols` of `arguments` and every argument written before it, in the order
    /// they are written, since its type decides which function reads the file. A tuple stands
    /// for a list, and so does an array, `range(3)` or any other value a list is made of. Gives
    /// the arguments checked.
    fn early_usecols(
        &mut self,
        arguments: &Arguments,
        keywords: &[(NodeId, NodeId)],
    ) -> Vec<NodeId> {
        let Some(usecols) = self.keyword_value(arguments, "usecols") else {
            return Vec::new();
        };
        let early = self.written_before(arguments, keywords, usecols);
        self.list_written(usecols);
        self.listed.insert(usecols);
        self.iterables.insert(usecols);
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        let written = matches!(
            self.tree.kind(usecols),
            SyntaxKind::List | SyntaxKind::Tuple
        );
        self.check_early(
            usecols,
            written.then(|| Type::new(self.db, TypeKind::List(int))),
        );
        early.into_iter().chain([usecols]).collect()
    }

    /// How many columns the checked `usecols` of `arguments` names, as far as the call shows: one
    /// for a whole number and for a list or tuple of one, which `NumPy` squeezes to rank 1.
    fn named_columns(&self, arguments: &Arguments) -> Columns {
        let Some(usecols) = self.keyword_value(arguments, "usecols") else {
            return Columns::All;
        };
        let listed = matches!(
            self.tree.kind(usecols),
            SyntaxKind::List | SyntaxKind::Tuple
        );
        match self.typed.expression(usecols).map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Primitive(Primitive::Integer(_))) => Columns::One,
            _ if listed && self.tree.children_with(usecols, Role::Item).count() == 1 => {
                Columns::ListOfOne
            }
            _ => Columns::List,
        }
    }

    /// Checks the arguments written before `node`, in the order they are written, ahead of the
    /// call, which computes them first though `node` decides what is called. Gives them.
    fn written_before(
        &mut self,
        arguments: &Arguments,
        keywords: &[(NodeId, NodeId)],
        node: NodeId,
    ) -> Vec<NodeId> {
        let start = self.tree.span(node).start();
        let fname = arguments.positional.first().copied();
        let mut early: Vec<NodeId> = fname
            .into_iter()
            .chain(keywords.iter().map(|&(_, value)| value))
            .filter(|&value| self.tree.span(value).start() < start)
            .collect();
        early.sort_by_key(|&value| self.tree.span(value).start());
        for &value in &early {
            let text = (Some(value) == fname).then(|| Type::new(self.db, TypeKind::Str));
            self.check_early(value, text);
        }
        early
    }

    /// Reads the tuple `node` as a list where it is written out, so `usecols=(0, 2)` and
    /// `fmt=("%d", "%.3f")` work as in `NumPy`.
    fn list_written(&mut self, node: NodeId) {
        if self.tree.kind(node) == SyntaxKind::Tuple {
            self.listed_tuples.insert(node);
        }
    }

    /// `Array.savetxt(fname, X)`, with `X` by position or keyword and the rest of its
    /// arguments by keyword. `X` is checked first, since its rank picks the function.
    pub(super) fn array_savetxt(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let mut array = arguments.positional.get(1).copied();
        let mut keywords = Vec::new();
        for &(name, value) in &arguments.keywords {
            if self.tree.text(name, self.text) == "X" && array.is_none() {
                array = Some(value);
            } else {
                keywords.push((name, value));
            }
        }
        if arguments.positional.len() > 2 {
            return self.table_error(
                node,
                arguments,
                (
                    "`Array.savetxt` takes `fname` and `X` by position",
                    "too many by position",
                ),
                "pass the rest by keyword, such as `delimiter=\",\"`",
            );
        }
        let Some(array) = array else {
            return self.table_error(
                node,
                arguments,
                ("`Array.savetxt` needs the array to write", "no array"),
                "for example `Array.savetxt(\"out.txt\", table)`",
            );
        };
        if let Some(problem) = self.later_keyword(&keywords, &SAVETXT_LATER, "Array.savetxt") {
            return self.table_error(
                problem.0,
                arguments,
                (&problem.1, "not built yet"),
                &problem.2,
            );
        }
        // What is written before the array is checked first, as the call computes it first,
        // though the array decides which function writes it: the file name (roadmap
        // 1.9.1145) and any keyword, `delimiter=` or `header=` (roadmap 1.9.1173).
        if let Some(fmt) = self.keyword_value(arguments, "fmt") {
            self.list_written(fmt);
        }
        let early = self.written_before(arguments, &keywords, array);
        let ty = self.savetxt_of(node, arguments, array, keywords);
        self.forget_early(&early);
        ty
    }

    /// `Array.savetxt` once its file name is checked: checks `array`, the table to write, and
    /// the call to the library function that writes a table of its rank.
    fn savetxt_of(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        array: NodeId,
        keywords: Vec<(NodeId, NodeId)>,
    ) -> Type<'db> {
        let found = self.expression(array, None);
        let (function, hint) = match found.kind(self.db) {
            TypeKind::Unknown => return self.untyped_rest(arguments, array),
            TypeKind::Array { element, rank } if self.is_f64(*element) => match rank {
                1 => ("savetxt_vector", ""),
                2 => ("savetxt", ""),
                _ => (
                    "",
                    "a text table has rows and columns; write one slice at a time",
                ),
            },
            _ => ("", "convert the elements to `f64` first: `a.astype(f64)`"),
        };
        if !hint.is_empty() {
            self.untyped_rest(arguments, array);
            let message = format!(
                "`Array.savetxt` writes an `Array[f64, 1]` or `Array[f64, 2]`, found `{}`",
                self.show(found)
            );
            return self
                .lowerer
                .error(array, &message, "cannot be written as a table", Some(hint));
        }
        let early = self.early_fmt(arguments, &keywords);
        let (module, function) = match (self.fmt_is_list(arguments), function) {
            (None, _) => ("arrays", function),
            (Some(true), "savetxt") => ("arrays_formats", "savetxt_formats"),
            (Some(true), _) => ("arrays_formats", "savetxt_formats_vector"),
            (Some(false), "savetxt") => ("arrays_formats", "savetxt_format"),
            (Some(false), _) => ("arrays_formats", "savetxt_format_vector"),
        };
        let Some((file, name)) = self.library_function(module, function) else {
            self.untyped_rest(arguments, array);
            return self.lowerer.error(
                node,
                "`Array.savetxt` is missing from the standard library",
                "cannot be typed",
                Some("the compiler adds the library's files to every package (decision 0038)"),
            );
        };
        let item = Item::new(self.db, self.lowerer.package, file, name);
        let Declaration::Function(signature) = self.db.declaration(item).declaration.clone() else {
            return self.untyped_rest(arguments, array);
        };
        let Some(first) = signature.parameters.first() else {
            return self.untyped_rest(arguments, array);
        };
        let receiver = Passed {
            node: array,
            mode: first.mode,
            ty: found,
        };
        let given = Arguments {
            positional: arguments.positional.iter().copied().take(1).collect(),
            keywords,
        };
        let ty = self.check_call(
            node,
            "Array.savetxt",
            &signature,
            Some(receiver),
            Callee::Function(item),
            &given,
        );
        self.forget_early(&early);
        ty
    }

    /// Checks the `fmt` of `arguments`, and every argument written before it, in the order they
    /// are written, since its type decides which function writes the file. Gives them.
    fn early_fmt(&mut self, arguments: &Arguments, keywords: &[(NodeId, NodeId)]) -> Vec<NodeId> {
        let Some(fmt) = self.keyword_value(arguments, "fmt") else {
            return Vec::new();
        };
        let early = self.written_before(arguments, keywords, fmt);
        self.list_written(fmt);
        self.check_early(fmt, None);
        early.into_iter().chain([fmt]).collect()
    }

    /// Whether the checked `fmt` of `arguments` is a list of formats rather than one; `None` when
    /// it is left out.
    fn fmt_is_list(&self, arguments: &Arguments) -> Option<bool> {
        let fmt = self.keyword_value(arguments, "fmt")?;
        let ty = self.typed.expression(fmt).map(|ty| ty.kind(self.db));
        Some(matches!(ty, Some(TypeKind::List(_))))
    }

    /// Whether `ty` is `f64`, the one element type text tables read and write so far.
    fn is_f64(&self, ty: Type<'db>) -> bool {
        matches!(
            ty.kind(self.db),
            TypeKind::Primitive(Primitive::Float(Float::F64))
        )
    }

    /// The first of `keywords` that `NumPy`'s function `callee` has but this version does not
    /// take: its name node, the message and the hint.
    fn later_keyword(
        &self,
        keywords: &[(NodeId, NodeId)],
        later: &[&str],
        callee: &str,
    ) -> Option<(NodeId, String, String)> {
        keywords.iter().find_map(|&(name, _)| {
            let written = self.tree.text(name, self.text);
            let hint = match written {
                "unpack" => {
                    "take each column from the table: `x = data[:, 0].copy()` after \
                     `data = Array.loadtxt(path)`"
                }
                _ => {
                    "decision 0043 lists what the first version takes; until then, `open`, \
                     `str` methods and f-strings do it by hand"
                }
            };
            later.contains(&written).then(|| {
                let message = format!("`{callee}` does not take `{written}` yet");
                (name, message, hint.to_owned())
            })
        })
    }

    /// Types every argument with no expectation and reports `message` at `node`, with its
    /// `label` and `hint`.
    fn table_error(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
        (message, label): (&str, &str),
        hint: &str,
    ) -> Type<'db> {
        self.untyped(arguments);
        self.lowerer.error(node, message, label, Some(hint))
    }

    /// Types every argument but `done`, which is typed already, with no expectation, and gives
    /// the call an unknown type.
    fn untyped_rest(&mut self, arguments: &Arguments, done: NodeId) -> Type<'db> {
        let rest = Arguments {
            positional: arguments
                .positional
                .iter()
                .copied()
                .filter(|&argument| argument != done)
                .collect(),
            keywords: arguments
                .keywords
                .iter()
                .copied()
                .filter(|&(_, value)| value != done)
                .collect(),
        };
        self.untyped(&rest)
    }
}
