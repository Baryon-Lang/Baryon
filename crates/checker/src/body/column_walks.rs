//! pandas's methods that walk down a column (roadmap 3.13.46): `a.shift(1)`, `a.rank()`,
//! `a.rolling(5).mean()` and the rest, on an array of numbers of rank 1 with or without missing
//! values, and the same work inside each group, `df.groupby("key")["a"].shift(1)` and
//! `df.groupby("key")["a"].transform("sum")`.
//!
//! Each gives a new array, or one number for `median` and `quantile`. pandas has one missing value
//! for numbers, NaN, and the column a method gives may have one where the column it read had none,
//! as `shift` leaves in the first row. So the result holds `f64`s, NaN where nothing is there, also
//! for a column of whole numbers, as in pandas, or one that may hold `None`. Text has no NaN: `shift`,
//! `ffill` and `bfill` of a column of text give one that may hold `None` (roadmap 3.13.67).

use super::Body;
use super::calls::Arguments;
use super::frame_group_methods::Chosen;
use super::frame_groups::REDUCTIONS;
use super::relations;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Call, Callee, Column, Float, Key, Primitive, Type, TypeKind};

/// What an argument of one of these methods is.
#[derive(Clone, Copy)]
pub(super) enum Takes {
    /// A whole number, computed when the program runs.
    Whole,
    /// A number, computed when the program runs.
    Real,
    /// A value the column could hold: a number, or a text for a column of text.
    Element,
    /// Another column of numbers.
    Column,
    /// `True` or `False`, written out.
    Flag,
    /// One of these words, written as a string literal.
    Word(&'static [&'static str]),
}

/// One parameter: its name, what it takes, and whether a call must give it.
pub(super) type Taken = (&'static str, Takes, bool);

/// How many rows to look back.
const PERIODS: &[Taken] = &[("periods", Takes::Whole, false)];

/// The parameters of `rolling`.
const ROLLING: &[Taken] = &[
    ("window", Takes::Whole, true),
    ("min_periods", Takes::Whole, false),
    ("center", Takes::Flag, false),
];

/// The parameters of `rank`, which pandas users give by name.
const RANK: &[Taken] = &[
    (
        "method",
        Takes::Word(&["average", "min", "max", "first", "dense"]),
        false,
    ),
    ("ascending", Takes::Flag, false),
    ("pct", Takes::Flag, false),
];

/// The parameters of `between`.
const BETWEEN: &[Taken] = &[
    ("left", Takes::Element, true),
    ("right", Takes::Element, true),
    (
        "inclusive",
        Takes::Word(&["both", "neither", "left", "right"]),
        false,
    ),
];

/// The reductions of a window, for the hint of one that is not built.
const WINDOW_REDUCTIONS: &str = "a window has `mean`, `sum`, `min`, `max`, `median`, `std`, `var` \
                                 and `count`: `a.rolling(5).mean()`";

/// The methods of one chosen column of a grouping that give a column as long as the frame.
const GROUP_WALKS: [&str; 12] = [
    "transform",
    "cumsum",
    "cumprod",
    "cummax",
    "cummin",
    "cumcount",
    "shift",
    "diff",
    "pct_change",
    "rank",
    "ffill",
    "bfill",
];

/// The parameters of the method `name` of a column, or `None` for a name that is no such method.
fn parameters(name: &str) -> Option<&'static [Taken]> {
    Some(match name {
        "shift" | "diff" | "pct_change" => PERIODS,
        "rank" => RANK,
        "between" => BETWEEN,
        "quantile" => &[("q", Takes::Real, false)],
        "interpolate" => &[("method", Takes::Word(&["linear"]), false)],
        "corr" => &[("other", Takes::Column, true)],
        "idxmax" | "idxmin" | "argmax" | "argmin" | "mean" | "ffill" | "bfill" | "cummax"
        | "cummin" | "median" | "abs" | "tolist" | "to_list" => &[],
        _ => return None,
    })
}

impl<'db> Body<'db> {
    /// The call `node` of the method `name` of the array `base` of rank 1, checked as one of the
    /// methods of a column. `None`, with nothing checked, for any other name, and for an array the
    /// method has no meaning for.
    pub(super) fn column_walk(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let taken = parameters(name)?;
        let (element, optional) = match *base.kind(self.db) {
            TypeKind::Array { element, rank: 1 } => (element, false),
            TypeKind::OptionalArray(element) => (element, true),
            TypeKind::TextArray => (Type::new(self.db, TypeKind::Str), false),
            _ => return None,
        };
        let text = matches!(element.kind(self.db), TypeKind::Str);
        let flags = matches!(element.kind(self.db), TypeKind::Primitive(Primitive::Bool));
        let known = match name {
            "tolist" | "to_list" => !optional && (text || self.holds_numbers(element) || flags),
            "between" => self.holds_numbers(element) || (text && !optional),
            "abs" => !optional && self.holds_numbers(element),
            "shift" => self.holds_numbers(element) || text,
            "ffill" | "bfill" => self.holds_numbers(element) || (text && optional),
            // The rest of these are methods of every array.
            "argmax" | "argmin" => optional && self.holds_numbers(element),
            "mean" => !optional && flags,
            _ => self.holds_numbers(element),
        };
        if !known {
            return None;
        }
        if !self.walk_arguments(node, name, taken, element, arguments) {
            return Some(self.lowerer.unknown());
        }
        let function = self.tree.child(node, Role::Function)?;
        let read = self.tree.child(function, Role::Value)?;
        self.walk_recorded(node, &format!("Array.walk_{name}"), read);
        let float = self.wide_float();
        let same = !optional;
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        Some(match name {
            "tolist" | "to_list" => Type::new(self.db, TypeKind::List(element)),
            "median" | "quantile" | "corr" | "mean" => float,
            "idxmax" | "idxmin" | "argmax" | "argmin" => self.int_type(),
            "between" => self.line_of(boolean),
            "abs" | "cummax" | "cummin" if same => self.line_of(element),
            "shift" | "ffill" | "bfill" if text => {
                Type::new(self.db, TypeKind::OptionalArray(element))
            }
            _ => self.line_of(float),
        })
    }

    /// The type of the call `node` of `function` with `arguments` when it reduces the windows of a
    /// column, `a.rolling(5).mean()`. `None` for any other call.
    pub(super) fn window_call(
        &mut self,
        node: NodeId,
        function: NodeId,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let method = self.tree.child(function, Role::Attribute)?;
        let windows = self.tree.child(function, Role::Value)?;
        let rolling = (self.tree.kind(windows) == SyntaxKind::Call)
            .then(|| self.tree.child(windows, Role::Function))
            .flatten()
            .filter(|&rolling| self.tree.kind(rolling) == SyntaxKind::Attribute)?;
        let named = self.tree.child(rolling, Role::Attribute)?;
        if self.tree.text(named, self.text) != "rolling" {
            return None;
        }
        // A window inside the groups of a frame is not built, and says so once.
        let rolled = self.arguments(windows);
        if let Some(reported) = self.group_unbuilt(rolling, &rolled) {
            self.untyped(arguments);
            return Some(reported);
        }
        let array = self.tree.child(rolling, Role::Value)?;
        let base = self.check_early(array, None);
        let (&TypeKind::Array { element, rank: 1 } | &TypeKind::OptionalArray(element)) =
            base.kind(self.db)
        else {
            return None;
        };
        if !self.holds_numbers(element) {
            return None;
        }
        let name = self.tree.text(method, self.text).to_owned();
        let taken: &[Taken] = match name.as_str() {
            "mean" | "sum" | "min" | "max" | "median" | "count" => &[],
            "std" | "var" => &[("ddof", Takes::Whole, false)],
            _ => {
                let rolled = self.arguments(windows);
                self.untyped(&rolled);
                self.untyped(arguments);
                let message = format!("a window has no method `{name}` yet");
                return Some(self.lowerer.error(
                    node,
                    &message,
                    "not built yet",
                    Some(WINDOW_REDUCTIONS),
                ));
            }
        };
        let rolled = self.arguments(windows);
        let whole = self.walk_arguments(windows, "rolling", ROLLING, element, &rolled);
        let reduced = self.walk_arguments(node, &name, taken, element, arguments);
        if !(whole && reduced) {
            return Some(self.lowerer.unknown());
        }
        self.walk_recorded(node, &format!("Array.window_{name}"), array);
        let float = self.wide_float();
        Some(self.line_of(float))
    }

    /// The type of the call `node` of `function` with `arguments` when it walks one column inside
    /// each group, `df.groupby("key")["a"].shift(1)`, or numbers the rows of each,
    /// `df.groupby("key").cumcount()`: an array with a value for each row of the frame, in the
    /// frame's order. `None` for any other call.
    pub(super) fn group_walk(
        &mut self,
        node: NodeId,
        function: NodeId,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let (frame, grouping, chosen) = self.grouped_method(function, &GROUP_WALKS)?;
        let base = self.check_early(frame, None);
        if !matches!(base.kind(self.db), TypeKind::DataFrame { .. }) {
            return None;
        }
        let method = self.tree.child(function, Role::Attribute)?;
        let name = self.tree.text(method, self.text).to_owned();
        let keys = self.grouping_keys(node, Some(grouping), base);
        let Some((names, keys, true)) = keys else {
            self.untyped(arguments);
            return Some(self.lowerer.unknown());
        };
        let whole = self.int_type();
        // The row of a missing key is in no group, and its value is missing, which only a float
        // can say.
        let loose = keys.iter().any(|key| self.may_be_missing(key.element));
        let kept = |body: &mut Self, element| if loose { body.wide_float() } else { element };
        if name == "cumcount" {
            if !self.walk_arguments(node, &name, &[], whole, arguments) {
                return Some(self.lowerer.unknown());
            }
            self.walk_recorded(node, "DataFrame.group_cumcount", frame);
            let element = kept(self, whole);
            return Some(self.line_of(element));
        }
        let Some(column) = self.walked_column(node, (base, chosen), &name) else {
            self.untyped(arguments);
            return Some(self.lowerer.unknown());
        };
        if names.contains(&column.name) && name != "transform" {
            // Every row of a group has one value of its key, so this is a mistake in the names.
            self.untyped(arguments);
            let message = format!("`{}` is a key of the grouping", column.name);
            let hint = "choose another column: every row of a group has the same key";
            return Some(self.lowerer.error(node, &message, "a key", Some(hint)));
        }
        if name == "transform"
            && let Some(element) = self.transformed_by(&column, loose, arguments)
        {
            if relations::is_unknown(self.db, element) {
                return Some(element);
            }
            self.walk_recorded(node, "DataFrame.group_transform", frame);
            return Some(self.line_of(element));
        }
        let taken: &[Taken] = match name.as_str() {
            "transform" => &[("func", Takes::Word(&REDUCTIONS), true)],
            "cumsum" | "cumprod" => &[],
            _ => parameters(&name)?,
        };
        if !self.walk_arguments(node, &name, taken, whole, arguments) {
            return Some(self.lowerer.unknown());
        }
        let (stored, optional) = match *column.element.kind(self.db) {
            TypeKind::Optional(element) => (element, true),
            _ => (column.element, false),
        };
        let integer = matches!(
            stored.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(_))
        );
        let float = self.wide_float();
        let element = match name.as_str() {
            "transform" => {
                let how = self.walk_word(arguments, 0, "func").unwrap_or_default();
                // A column that may hold `None` is reduced as pandas's column with NaN.
                let read = Column {
                    name: column.name.clone(),
                    element: if optional { float } else { stored },
                };
                self.reduced_element(node, &read, &how)?
            }
            "cumsum" | "cumprod" if integer && !optional => whole,
            "cummax" | "cummin" if !optional => stored,
            _ => float,
        };
        self.walk_recorded(node, &format!("DataFrame.group_{name}"), frame);
        let element = kept(self, element);
        Some(self.line_of(element))
    }

    /// Takes the `q` of `df.groupby("key").quantile(q)`, the call `node`, out of `arguments` and
    /// checks it, a number computed when the program runs. False after reporting an argument that
    /// is not one of pandas's, or not built.
    pub(super) fn quantile_share(&mut self, node: NodeId, arguments: &mut Arguments) -> bool {
        let is_numeric =
            |body: &Self, keyword: NodeId| body.tree.text(keyword, body.text) == "numeric_only";
        let (numeric, rest) = std::mem::take(&mut arguments.keywords)
            .into_iter()
            .partition(|&(keyword, _)| is_numeric(self, keyword));
        let share = Arguments {
            positional: std::mem::take(&mut arguments.positional),
            keywords: rest,
        };
        arguments.keywords = numeric;
        let float = self.wide_float();
        let taken = &[("q", Takes::Real, false)];
        let fits = self.walk_arguments(node, "quantile", taken, float, &share);
        if !fits {
            self.untyped(arguments);
        }
        fits
    }

    /// The one column of numbers that `chosen` names of the frame `base`, for the method `name` of
    /// a grouping. `None` after a report at `node`.
    fn walked_column(
        &mut self,
        node: NodeId,
        (base, chosen): (Type<'db>, Chosen),
        name: &str,
    ) -> Option<Column<'db>> {
        let TypeKind::DataFrame { columns, .. } = base.kind(self.db) else {
            return None;
        };
        let written = match chosen {
            Chosen::Index(index) if self.tree.kind(index) != SyntaxKind::List => {
                self.column_name(index, base)?
            }
            Chosen::Named(column) => self.grouped_attribute(column, base)?.0,
            _ => {
                let message = format!("`{name}` of a grouping takes one column");
                let given = if name == "transform" { "\"sum\"" } else { "" };
                let hint = format!(
                    "choose it, and give the result a name: \
                     `df.assign(new=df.groupby(\"key\")[\"a\"].{name}({given}))`"
                );
                self.lowerer
                    .error(node, &message, "no one column", Some(&hint));
                return None;
            }
        };
        let column = columns.iter().find(|column| column.name == written)?;
        let element = match *column.element.kind(self.db) {
            TypeKind::Optional(element) => element,
            _ => column.element,
        };
        if self.holds_numbers(element) {
            return Some(column.clone());
        }
        let message = format!(
            "`{name}` of a grouping takes a column of numbers, and `{written}` holds `{}`",
            self.show(column.element)
        );
        let hint = if self.quantity_parts(element).is_some() {
            "take its numbers first: `df.assign(a=df[\"a\"].to_value(u.pc))`"
        } else {
            "only numbers are moved inside their groups: a column of numbers that stand for the \
             texts does the work"
        };
        self.lowerer
            .error(node, &message, "not numbers", Some(hint));
        None
    }

    /// Whether every argument of the call `node` of `name` is one that `taken` lists, of its type;
    /// reports the first that is not. `element` is what the column holds.
    pub(super) fn walk_arguments(
        &mut self,
        node: NodeId,
        name: &str,
        taken: &[Taken],
        element: Type<'db>,
        arguments: &Arguments,
    ) -> bool {
        let mut given: Vec<Option<NodeId>> = vec![None; taken.len()];
        let mut fits = arguments.positional.len() <= taken.len();
        for (slot, &value) in given.iter_mut().zip(&arguments.positional) {
            *slot = Some(value);
        }
        for &(keyword, value) in &arguments.keywords {
            let keyword = self.tree.text(keyword, self.text);
            match taken.iter().position(|(name, ..)| *name == keyword) {
                Some(at) if given[at].is_none() => given[at] = Some(value),
                _ => fits = false,
            }
        }
        fits &= taken
            .iter()
            .zip(&given)
            .all(|((_, _, needed), given)| !needed || given.is_some());
        if !fits {
            self.untyped(arguments);
            let names: Vec<String> = taken.iter().map(|(name, ..)| format!("`{name}`")).collect();
            let message = match names.split_last() {
                None => format!("`{name}` takes no arguments"),
                Some((last, [])) => format!("`{name}` takes {last} alone"),
                Some((last, rest)) => format!("`{name}` takes {} and {last}", rest.join(", ")),
            };
            self.lowerer.error(node, &message, "wrong arguments", None);
            return false;
        }
        let mut right = true;
        for (&(parameter, takes, _), value) in taken.iter().zip(given) {
            if let Some(value) = value {
                right &= self.walk_argument(value, (name, parameter), takes, element);
            }
        }
        right
    }

    /// Whether `value`, given to the parameter `parameter` of the method `name`, is what it
    /// `takes`; reports it when it is not.
    fn walk_argument(
        &mut self,
        value: NodeId,
        (name, parameter): (&str, &str),
        takes: Takes,
        element: Type<'db>,
    ) -> bool {
        let written = self.tree.text(value, self.text).to_owned();
        let wanted = match takes {
            Takes::Flag => {
                self.expression(value, None);
                if matches!(written.as_str(), "True" | "False") {
                    return true;
                }
                "`True` or `False`, written out".to_owned()
            }
            Takes::Word(words) => {
                self.expression(value, None);
                let word = self.string_word(value);
                if word.is_some_and(|word| words.contains(&word)) {
                    return true;
                }
                let words: Vec<String> = words.iter().map(|word| format!("`\"{word}\"`")).collect();
                match words.split_last() {
                    Some((last, [])) => format!("{last}, written out"),
                    Some((last, rest)) => format!("{} or {last}, written out", rest.join(", ")),
                    None => String::new(),
                }
            }
            Takes::Column => {
                let found = self.expression(value, None);
                let holds = match *found.kind(self.db) {
                    TypeKind::Array { element, rank: 1 } | TypeKind::OptionalArray(element) => {
                        self.holds_numbers(element)
                    }
                    _ => false,
                };
                if holds {
                    return true;
                }
                if relations::is_open(self.db, found) {
                    return false;
                }
                "another column of numbers".to_owned()
            }
            Takes::Whole | Takes::Real | Takes::Element => {
                let float = self.wide_float();
                let wide = match takes {
                    Takes::Whole => self.int_type(),
                    Takes::Real => float,
                    _ => element,
                };
                let found = self.expression(value, Some(wide));
                let fits = match takes {
                    Takes::Whole => self.is_whole(found),
                    Takes::Element if matches!(element.kind(self.db), TypeKind::Str) => {
                        matches!(found.kind(self.db), TypeKind::Str)
                    }
                    _ => self.holds_numbers(found),
                };
                if fits {
                    return true;
                }
                if relations::is_open(self.db, found) {
                    return false;
                }
                match takes {
                    Takes::Whole if parameter == "window" => {
                        "a number of rows; windows of time are not built yet".to_owned()
                    }
                    Takes::Whole => "a whole number".to_owned(),
                    Takes::Element => {
                        format!("a value like the column's, `{}`", self.show(element))
                    }
                    _ => "a number".to_owned(),
                }
            }
        };
        let message = format!("`{parameter}` of `{name}` is {wanted}");
        self.lowerer.error(value, &message, "of another kind", None);
        false
    }

    /// The word given to the parameter `name`, the one at `position`, in `arguments`.
    fn walk_word(&self, arguments: &Arguments, position: usize, name: &str) -> Option<String> {
        let keyword = arguments
            .keywords
            .iter()
            .find(|(keyword, _)| self.tree.text(*keyword, self.text) == name)
            .map(|&(_, value)| value);
        let value = arguments.positional.get(position).copied().or(keyword)?;
        self.string_word(value).map(str::to_owned)
    }

    /// The text of the string literal `node`, without its quotes. `None` for anything else.
    fn string_word(&self, node: NodeId) -> Option<&str> {
        let text = self.tree.text(node, self.text);
        (self.tree.kind(node) == SyntaxKind::StringLiteral)
            .then(|| text.get(1..text.len().saturating_sub(1)))
            .flatten()
    }

    /// Records the call `node` as one of the builtin `name` on the array or frame `read`. Lowering
    /// reads the other arguments from the syntax.
    pub(super) fn walk_recorded(&mut self, node: NodeId, name: &str, read: NodeId) {
        let call = Call {
            callee: Callee::Builtin(name.to_owned()),
            type_arguments: Vec::new(),
            arguments: vec![Some(Key(read))],
        };
        self.typed.calls.insert(Key(node), call);
    }

    /// The type `f64`.
    pub(super) fn wide_float(&self) -> Type<'db> {
        Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)))
    }

    /// Whether `ty` is a whole number of any width.
    pub(super) fn is_whole(&self, ty: Type<'db>) -> bool {
        matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Integer(_)))
    }

    /// Whether `ty` is a whole number or a float.
    pub(super) fn holds_numbers(&self, ty: Type<'db>) -> bool {
        matches!(
            ty.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(_) | Primitive::Float(_))
        )
    }

    /// Whether a column of `element`s may have a missing value: `None`, or the NaN of floats.
    fn may_be_missing(&self, element: Type<'db>) -> bool {
        matches!(
            element.kind(self.db),
            TypeKind::Optional(_) | TypeKind::Primitive(Primitive::Float(_))
        )
    }

    /// The type of an array of rank 1 of `element`s.
    pub(super) fn line_of(&self, element: Type<'db>) -> Type<'db> {
        Type::new(self.db, TypeKind::Array { element, rank: 1 })
    }
}
