//! What to write instead of a pandas name that a `DataFrame` does not have (roadmap 1.7.99).
//!
//! A frame here has typed columns and no index, so what pandas does through `loc`, `iloc` or an
//! index is written with the column's name, a mask or a slice. As in
//! [`numpy_names`](super::numpy_names), a name is listed only while it is missing.

use super::Body;
use super::calls::Arguments;
use super::relations::is_unknown;
use syntax::{NodeId, Role};
use types::{Type, TypeKind};

/// Names, and the note each of them gets.
type Notes = [(&'static [&'static str], &'static str)];

/// What to write for a matrix of the columns' numbers.
const MATRIX: &str = "put the columns you need in a matrix: \
                      `Array.stack([df[\"a\"], df[\"b\"]], axis=1)`";

/// Why there is no index to set, reset or sort by.
const NO_INDEX: &str = "a frame has no index: rows are numbered from 0, and a column takes the \
                        index's place, as in `df.sort_values(\"date\")` and \
                        `df[df[\"date\"] == day]`";

/// How to draw a frame, for `df.plot()`, `df.plot.scatter()` and `df.hist()`.
const PLOT: &str = "draw the columns with `byplot`: `import byplot as plt`, `ax = plt.axes()`, \
                    then `ax.plot(df[\"x\"], df[\"y\"])`";

/// `DataFrame.read_csv(..., name=...)`.
const READ_CSV: &Notes = &[
    (
        &["usecols", "dtype"],
        "the frame's struct says which columns are read, and as what: a field for each",
    ),
    (
        &["index_col"],
        "a frame has no index: give the column a field in the frame's struct",
    ),
    (
        &["parse_dates", "date_format", "dayfirst"],
        "the frame's struct says which columns hold dates, `when: datetime`, in ISO 8601; read \
         others as `str` and convert each with `datetime.strptime`",
    ),
    (
        &["delimiter"],
        "write `sep=`: `DataFrame.read_csv(path, sep=\";\")`",
    ),
    (
        &["names"],
        "to read a column under another name, write `columns={\"b_v\": \"B-V\"}`, for a field \
         `b_v`; a file with no header row is not read yet",
    ),
];

/// `df.name`, read without a call.
const ATTRIBUTES: &Notes = &[
    (
        &["loc"],
        "rows are chosen by a mask, `df[df[\"a\"] > 1.0]`, columns by a list, \
         `df[[\"a\", \"b\"]]`, one column of some rows by both, `df[\"b\"][df[\"a\"] > 1.0]`, and \
         one value by its column and row: `df[\"a\"][0]`",
    ),
    (
        &["iloc"],
        "rows are chosen by a slice, `df[1:3]`, with some columns `df[[\"a\", \"b\"]][1:3]`, and \
         one value by its column and row: `df[\"a\"][0]`",
    ),
    (
        &["at", "iat"],
        "read one value by its column and row: `df[\"a\"][0]`",
    ),
    (
        &["dtypes"],
        "each column's type is part of the frame's, which the compiler knows; `df.columns` lists \
         the names",
    ),
    (&["index"], NO_INDEX),
    (&["plot"], PLOT),
    (&["T", "values"], MATRIX),
    (&["empty"], "write `len(df) == 0`"),
    (&["size"], "write `len(df) * len(df.columns)`"),
];

/// `df.name(...)`.
const METHODS: &Notes = &[
    (&["to_numpy", "transpose"], MATRIX),
    (&["set_index", "sort_index", "reindex"], NO_INDEX),
    (
        &["isna", "isnull", "notna"],
        "`df.count()` gives how many values each column has; to ask one column, write \
         `df[\"a\"].isna()`: one of floats, or one that may hold `None`",
    ),
    (
        &["memory_usage"],
        "a column of numbers takes the size of its type for each row, 8 bytes for an `f64`",
    ),
    (&["plot", "hist"], PLOT),
    (
        &["agg", "aggregate"],
        "reduce one column, `df[\"a\"].min()`, every column, `df.min()`, or every column in \
         eight ways, `df.describe()`; `agg` is for groups: `df.groupby(\"key\").agg(...)`",
    ),
    (
        &["query", "where"],
        "choose rows with a mask: `df[df[\"a\"] > 1.0]`",
    ),
    (
        &[
            "rolling",
            "expanding",
            "shift",
            "diff",
            "pct_change",
            "rank",
            "ffill",
            "bfill",
        ],
        "choose a column, and give the result a name: `df.assign(b=df[\"a\"].shift(1))` or \
         `df.assign(b=df[\"a\"].rolling(7).mean())`",
    ),
    (
        &["resample"],
        "group by a column that holds the day or the month, as in \
         `df.assign(month=df.when.dt.month).groupby(\"month\")[\"a\"].max()`",
    ),
    (
        &["stack", "wide_to_long"],
        "to turn columns into rows, write `df.melt(id_vars=[\"a\"], value_vars=[\"b\", \"c\"])`",
    ),
    (
        &["unstack"],
        "group by both keys, which gives one row for each pair: \
         `df.groupby([\"a\", \"b\"])[\"c\"].mean()`",
    ),
    (
        &["apply", "map", "applymap", "transform", "pipe"],
        "work on a column and put the result in a new frame: `df.assign(b=sqrt(df[\"a\"]))`",
    ),
    (
        &["to_excel", "to_json"],
        "write a CSV file: `df.to_csv(path)`",
    ),
    (&["join"], "join on a column: `df.merge(other, on=\"key\")`"),
    (&["append"], "`concat` is built in: `concat([df, other])`"),
    (
        &["iterrows"],
        "loop over `df.itertuples()`, whose rows have the columns as fields",
    ),
    (
        &["astype"],
        "convert one column: `df.assign(a=df[\"a\"].astype(f64))`",
    ),
    (&["corr"], "take two columns: `df[\"a\"].corr(df[\"b\"])`"),
    (
        &["cov"],
        "take two columns: `cov(df[\"a\"], df[\"b\"])`, after `from stats import cov`",
    ),
    (
        &["insert"],
        "a new column makes a new frame: `df.assign(c=df[\"a\"] * 2.0)`, whose columns \
         `df[[\"c\", \"a\", \"b\"]]` puts in another order",
    ),
    (
        &["sample"],
        "take rows by their numbers, drawn with `random`: `df.take([4, 0, 2])`",
    ),
    (
        &["to_dict"],
        "read a column, `df[\"a\"]`, or loop over the rows, `for row in df.itertuples():`, whose \
         fields are the columns",
    ),
];

/// `DataFrame.name(...)`, pandas's `pd.name(...)`.
const FUNCTIONS: &Notes = &[
    (
        &["concat"],
        "it is built in, with no prefix: `concat([a, b])`",
    ),
    (
        &["merge"],
        "it is a method: `left.merge(right, on=\"key\")`",
    ),
    (
        &["from_dict"],
        "give it the columns: `DataFrame({\"a\": Array([1.0, 2.0])})`",
    ),
    (
        &["read_excel", "read_json"],
        "save the data as a CSV file and read that: `DataFrame.read_csv(path)`",
    ),
    (
        &["read_table"],
        "say what separates the values: `DataFrame.read_csv(path, sep=\"\\t\")`",
    ),
];

/// `DataFrame.name(...)` again, and `name(...)` with no prefix: pandas's functions that make or
/// convert a column.
const CONVERTERS: &Notes = &[
    (
        &["to_datetime", "date_range", "Timestamp"],
        "a date is a `datetime` of the module `datetime`: \
         `Array([datetime.fromisoformat(day) for day in days])`, or `when: datetime` in the struct \
         that `read_csv` reads",
    ),
    (
        &["to_numeric"],
        "read each text as a number: `Array([float(text) for text in texts])`; `read_csv` does it \
         for a field of a number type",
    ),
    (
        &["cut", "qcut"],
        "it is built in, with no prefix: `cut(df[\"age\"], [0, 18, 120], labels=False)`",
    ),
    (
        &["get_dummies"],
        "write one column for each value: `df.assign(is_x=df[\"b\"] == \"x\")`",
    ),
    (
        &["crosstab"],
        "count the rows of each pair: `df.groupby([\"a\", \"b\"]).size()`",
    ),
];

/// `df.groupby(...).name(...)`, what a grouping does not have.
const GROUPS: &Notes = &[
    (
        &["apply", "pipe"],
        "loop over the groups, `for key, rows in df.groupby(\"b\"):`, with `rows` a frame of one \
         group; a sum or a mean of a column needs no loop: `df.groupby(\"b\")[\"a\"].sum()`",
    ),
    (
        &["filter"],
        "keep the rows by a value of their group: \
         `df[df.groupby(\"b\")[\"a\"].transform(\"count\") > 1]`",
    ),
    (
        &["describe"],
        "name each column of the result: \
         `df.groupby(\"b\").agg(low=(\"a\", \"min\"), high=(\"a\", \"max\"))`",
    ),
    (
        &["rolling", "expanding", "ewm", "interpolate"],
        "work on the values of each group by a function: \
         `df.groupby(\"b\")[\"a\"].transform(lambda s: s.rolling(3).mean())`",
    ),
    (
        &["nlargest", "nsmallest", "resample"],
        "not built for groups yet: loop over them, `for key, rows in df.groupby(\"b\"):`, and \
         work on a column of each, `rows[\"a\"].quantile(0.9)`",
    ),
];

/// The note of `name` in `notes`.
fn listed(notes: &Notes, name: &str) -> Option<&'static str> {
    let (_, note) = notes.iter().find(|(names, _)| names.contains(&name))?;
    Some(note)
}

/// The note for `df.name`, which is no column, when it is one of pandas's attributes.
///
/// Cost: a few comparisons, and only when a name has already failed, as for each function here.
pub(super) fn attribute_note(name: &str) -> Option<&'static str> {
    listed(ATTRIBUTES, name)
}

/// The note for the method `df.name(...)`, which frames do not have.
pub(super) fn method_note(name: &str) -> Option<&'static str> {
    listed(METHODS, name)
}

/// The note for `DataFrame.name(...)`, which `DataFrame` does not have.
pub(super) fn function_note(name: &str) -> Option<&'static str> {
    listed(FUNCTIONS, name).or_else(|| converter_note(name))
}

/// The note for `name(...)` or `Array.name(...)`, one of pandas's functions that make a column.
pub(super) fn converter_note(name: &str) -> Option<&'static str> {
    listed(CONVERTERS, name)
}

/// The note for `DataFrame.read_csv(..., name=...)`, a keyword it does not take.
pub(super) fn read_csv_note(name: &str) -> Option<&'static str> {
    listed(READ_CSV, name)
}

/// The names in [`GROUPS`], for [`Body::group_unbuilt`].
const GROUP_NAMES: [&str; 11] = [
    "apply",
    "pipe",
    "filter",
    "describe",
    "rolling",
    "expanding",
    "ewm",
    "interpolate",
    "nlargest",
    "nsmallest",
    "resample",
];

impl<'db> Body<'db> {
    /// Reports the call of `function` with `arguments` when it is one of pandas's methods of a
    /// grouping that is not built, `df.groupby("k").apply(...)`, with what to write instead.
    /// `None` for any other call, one on another type's own `groupby` included.
    pub(super) fn group_unbuilt(
        &mut self,
        function: NodeId,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let (frame, ..) = self.grouped_method(function, &GROUP_NAMES)?;
        let base = self.check_early(frame, None);
        if !matches!(base.kind(self.db), TypeKind::DataFrame { .. }) {
            return None;
        }
        let method = self.tree.child(function, Role::Attribute)?;
        let name = self.tree.text(method, self.text);
        let message = format!("`{name}` of the groups of a `DataFrame` is not built yet");
        let hint = listed(GROUPS, name);
        self.untyped(arguments);
        Some(
            self.lowerer
                .error(method, &message, "not a reduction", hint),
        )
    }

    /// Reports `left symbol right` at `node` when either side is a `DataFrame`, such as
    /// `df * 2.0` or `df > 0.0`, which pandas works out for every column: a frame's columns have
    /// their own types, so it has no operators (roadmap 1.7.99). `None` for other values.
    pub(super) fn frame_operator(
        &mut self,
        node: NodeId,
        symbol: &str,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Option<Type<'db>> {
        let is_frame = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::DataFrame { .. });
        if !is_frame(left) && !is_frame(right) {
            return None;
        }
        let message = format!("`{symbol}` does not work on a whole `DataFrame`");
        let hint = if matches!(symbol, "in" | "not in") {
            "ask for a column's name with `\"a\" in df.columns`, or for a value in one column \
             with `1.5 in df[\"a\"]`"
        } else {
            "work on a column: `df[\"a\"] * 2.0`, `df[df[\"a\"] > 1.0]` for some rows, or \
             `df.assign(a=df[\"a\"] * 2.0)` for a new frame"
        };
        Some(self.lowerer.error(node, &message, "a frame", Some(hint)))
    }

    /// Whether `value`, one number of type `found`, is assigned to `target`, a frame's column of
    /// type `held`, as pandas's `df["a"] = 5.0` does to set every row; reports it when so, with
    /// the slice that does it here.
    pub(super) fn one_value_for_all(
        &mut self,
        (value, found): (NodeId, Type<'db>),
        (target, held): (NodeId, Type<'db>),
    ) -> bool {
        let of_frame = self
            .tree
            .child(target, Role::Value)
            .and_then(|frame| self.typed.expression(frame))
            .is_some_and(|ty| matches!(ty.kind(self.db), TypeKind::DataFrame { .. }));
        if !of_frame || !self.is_scalar(found) {
            return false;
        }
        // The frame has no such column, which is already reported.
        if is_unknown(self.db, held) {
            return true;
        }
        let message = format!(
            "a column holds `{}`, found `{}`",
            self.show(held),
            self.show(found)
        );
        let column = self.tree.text(target, self.text);
        let given = self.quoted(value);
        let hint =
            format!("to set every row, assign to a slice of the column: `{column}[:] = {given}`");
        self.lowerer
            .error(value, &message, "one value", Some(&hint));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No name is in a list twice, where the second note would never be seen, and an unknown
    /// name has none.
    #[test]
    fn a_name_has_one_note() {
        for notes in [ATTRIBUTES, METHODS, FUNCTIONS, READ_CSV, CONVERTERS, GROUPS] {
            let mut names: Vec<&str> = notes
                .iter()
                .flat_map(|(names, _)| *names)
                .copied()
                .collect();
            let count = names.len();
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), count);
        }
        assert_eq!(method_note("velocity"), None);
    }

    /// Every method of a grouping with a note is one the checker looks for, and the reverse.
    #[test]
    fn a_grouping_has_a_note_for_each_name() {
        let names: Vec<&str> = GROUPS
            .iter()
            .flat_map(|(names, _)| *names)
            .copied()
            .collect();
        assert_eq!(names, GROUP_NAMES);
    }
}
