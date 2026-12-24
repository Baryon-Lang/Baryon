//! Exhaustiveness: whether the cases of a `match` cover every value of its subject, and if not,
//! an example of a value none of them covers.
//!
//! This is the usefulness algorithm of Maranget, "Warnings for pattern matching" (2007), cut
//! down to the patterns version 0 has. The cases form a matrix with one row per case and one
//! column per value still to match, starting with one column for the subject. The algorithm
//! looks for a value that no row matches, one column at a time:
//!
//! - When the column's type has finitely many shapes (an enum's members, `True` and `False`,
//!   `None` or a value for `T | None`, a union's members, or the one shape of a tuple or a
//!   struct), it tries each shape in turn,
//!   keeping the rows that match it and replacing the column by the shape's parts.
//! - Otherwise (numbers and strings) only a wildcard covers the column, so it keeps the rows
//!   with a wildcard there and drops the column.
//! - When every row has a wildcard in the column, no shape can make a difference, so it drops
//!   the column without trying them, whatever its type.
//!
//! A list has a shape for each length its cases tell apart, and one for every longer list: a
//! pattern with a `*rest` looks at the first and the last items only. That last shape has room for
//! the most first items any case names and the most last ones side by side, so that no item is
//! both, as in `case [False, *_, _]:` beside `case [*_, True, _]:` (roadmap 1.7.121.8).
//!
//! A case with an `if` guard may not match, so it is left out of the matrix. The cost grows with
//! the product of the shapes of the parts that some case takes apart, which is small for the
//! tuples of enums and `bool`s that real `match` statements take apart. The last rule keeps the
//! fields no case names out of that product: a union of structs with many `T | None` fields
//! would otherwise cost two to the power of their number.

/// What a column's values can look like, for exhaustiveness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Space {
    /// An enum, with each member's name as a program writes it, such as `Boundary.PERIODIC`.
    Enum(Vec<String>),
    /// `bool`.
    Bool,
    /// `T | None`, with the space of `T`.
    Optional(Box<Space>),
    /// A tuple, with the space of each item.
    Tuple(Vec<Space>),
    /// A list, with the space of an item.
    List(Box<Space>),
    /// A union of structs, enums and `None` (decision 0032), with the space of each member in
    /// the union's order.
    Union(Vec<Space>),
    /// A struct, taken apart by a class pattern: its name as a program writes it, and the space
    /// of each field in declaration order. `None` as a union member is a struct space with no
    /// name, since `case None:` covers it whole.
    Struct {
        /// The struct's name, such as `Dirichlet`, or empty for `None`.
        name: String,
        /// The space of each field.
        fields: Vec<Space>,
    },
    /// Numbers, strings and everything else that only a wildcard covers.
    Open,
}

/// A case's pattern, reduced to what exhaustiveness needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Pattern {
    /// `_`, a capture such as `x`, or a pattern with an error already reported.
    Wild,
    /// An enum member, by its index in the enum's members.
    Member(usize),
    /// `True` or `False`.
    Bool(bool),
    /// `None`.
    None,
    /// A tuple pattern, one pattern per item.
    Tuple(Vec<Pattern>),
    /// A list pattern such as `[first, *rest]`.
    List {
        /// One pattern per item before the `*rest`, or every item when there is none.
        front: Vec<Pattern>,
        /// One pattern per item after the `*rest`; `None` for a pattern without one, which
        /// matches lists of one length only.
        back: Option<Vec<Pattern>>,
    },
    /// A pattern that matches one member of a union, by the member's position, and what it
    /// matches of that member.
    Variant(usize, Box<Pattern>),
    /// A class pattern, such as `Dirichlet(value=v)`: one pattern per field in declaration
    /// order, a wildcard for each field it does not name.
    Class(Vec<Pattern>),
    /// A number or string literal, which covers one value of an open space.
    Literal,
    /// `a | b`: each alternative.
    Or(Vec<Pattern>),
}

/// One of the finitely many shapes of a value in a space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    /// The enum member with this index.
    Member(usize),
    /// `True` or `False`.
    Bool(bool),
    /// `None`, in an optional space.
    None,
    /// A value of the optional's type.
    Some,
    /// A tuple.
    Tuple,
    /// A list of this many items, or of more when it says where the `*_` for them stands.
    List(usize, Option<usize>),
    /// The union member with this position.
    Variant(usize),
    /// A struct.
    Struct,
}

/// An example of a value of `space` that no row of `rows` matches, written as a program
/// writes it, or `None` when the rows cover every value.
pub(crate) fn missing(rows: &[Pattern], space: &Space) -> Option<String> {
    let rows: Vec<Vec<Pattern>> = rows.iter().map(|row| vec![row.clone()]).collect();
    uncovered(&rows, std::slice::from_ref(space)).map(|mut witness| witness.remove(0))
}

/// The core of [`missing`]: an example, one entry per column, of values in `spaces` that no row
/// of `rows` matches.
fn uncovered(rows: &[Vec<Pattern>], spaces: &[Space]) -> Option<Vec<String>> {
    let Some((space, rest)) = spaces.split_first() else {
        return rows.is_empty().then(Vec::new);
    };
    let rows = expand_alternatives(rows);
    if rows.iter().all(|row| row[0] == Pattern::Wild) {
        let any = example(space, rows.is_empty())?;
        let rows: Vec<Vec<Pattern>> = rows.iter().map(|row| row[1..].to_vec()).collect();
        let mut witness = uncovered(&rows, rest)?;
        witness.insert(0, any);
        return Some(witness);
    }
    let Some(shapes) = shapes(space, &rows) else {
        let defaults: Vec<Vec<Pattern>> = rows
            .iter()
            .filter(|row| row[0] == Pattern::Wild)
            .map(|row| row[1..].to_vec())
            .collect();
        let mut witness = uncovered(&defaults, rest)?;
        witness.insert(0, "_".to_owned());
        return Some(witness);
    };
    for shape in shapes {
        let parts = parts(space, shape);
        let specialized: Vec<Vec<Pattern>> = rows
            .iter()
            .filter_map(|row| specialize(row, shape, parts.len()))
            .collect();
        let columns: Vec<Space> = parts.iter().chain(rest).cloned().collect();
        if let Some(mut witness) = uncovered(&specialized, &columns) {
            let tail = witness.split_off(parts.len());
            // No case comes near a list of this length, so any items will do.
            if matches!(shape, Shape::List(..)) && specialized.is_empty() {
                witness.fill("_".to_owned());
            }
            let mut result = vec![render(space, shape, witness)];
            result.extend(tail);
            return Some(result);
        }
    }
    None
}

/// A value of `space`, one of its first shape with a value of each part, as a program writes it;
/// `None` for a type without values, such as an enum without members. With `whole`, for a value
/// no case comes near, a struct is given without its fields: `Robin()`, not `Robin(True)`.
fn example(space: &Space, whole: bool) -> Option<String> {
    // Any list will do, so it is left open.
    if matches!(space, Space::List(_)) {
        return Some("_".to_owned());
    }
    let Some(shapes) = shapes(space, &[]) else {
        return Some("_".to_owned());
    };
    shapes.into_iter().find_map(|shape| {
        let values = parts(space, shape)
            .iter()
            .map(|part| {
                if whole && shape == Shape::Struct {
                    Some("_".to_owned())
                } else {
                    example(part, whole)
                }
            })
            .collect::<Option<Vec<String>>>()?;
        Some(render(space, shape, values))
    })
}

/// `rows` with every row whose first pattern is `a | b` replaced by one row per alternative.
fn expand_alternatives(rows: &[Vec<Pattern>]) -> Vec<Vec<Pattern>> {
    let mut expanded = Vec::with_capacity(rows.len());
    for row in rows {
        match &row[0] {
            Pattern::Or(alternatives) => {
                let alternatives: Vec<Vec<Pattern>> = alternatives
                    .iter()
                    .map(|alternative| {
                        let mut row = row.clone();
                        row[0] = alternative.clone();
                        row
                    })
                    .collect();
                expanded.extend(expand_alternatives(&alternatives));
            }
            _ => expanded.push(row.clone()),
        }
    }
    expanded
}

/// The shapes a value of `space` can take, or `None` when they are too many to list. Those of a
/// list are the lengths that the first patterns of `rows` tell apart.
fn shapes(space: &Space, rows: &[Vec<Pattern>]) -> Option<Vec<Shape>> {
    match space {
        Space::Enum(members) => Some((0..members.len()).map(Shape::Member).collect()),
        Space::Bool => Some(vec![Shape::Bool(true), Shape::Bool(false)]),
        Space::Optional(_) => Some(vec![Shape::None, Shape::Some]),
        Space::Tuple(_) => Some(vec![Shape::Tuple]),
        Space::List(_) => {
            let (mut exact, mut first, mut last) = (0, 0, 0);
            for row in rows {
                if let Pattern::List { front, back } = &row[0] {
                    if let Some(back) = back {
                        first = first.max(front.len());
                        last = last.max(back.len());
                    } else {
                        exact = exact.max(front.len() + 1);
                    }
                }
            }
            // The first items of one case and the last of another must not share a place.
            let longest = exact.max(first + last);
            let shape = |length| {
                let star = (length == longest).then_some(length - last.min(length));
                Shape::List(length, star)
            };
            Some((0..=longest).map(shape).collect())
        }
        Space::Union(members) => Some((0..members.len()).map(Shape::Variant).collect()),
        Space::Struct { .. } => Some(vec![Shape::Struct]),
        Space::Open => None,
    }
}

/// The spaces of the parts of a value of `space` with the shape `shape`.
fn parts(space: &Space, shape: Shape) -> Vec<Space> {
    match (space, shape) {
        (Space::Optional(value), Shape::Some) => vec![(**value).clone()],
        (Space::Tuple(items), Shape::Tuple) => items.clone(),
        (Space::List(item), Shape::List(length, _)) => vec![(**item).clone(); length],
        (Space::Union(members), Shape::Variant(index)) => vec![members[index].clone()],
        (Space::Struct { fields, .. }, Shape::Struct) => fields.clone(),
        _ => Vec::new(),
    }
}

/// The row that `row` becomes when its first value has the shape `shape` with `arity` parts,
/// or `None` when the row's first pattern cannot match that shape.
fn specialize(row: &[Pattern], shape: Shape, arity: usize) -> Option<Vec<Pattern>> {
    let mut first = match (&row[0], shape) {
        (Pattern::Wild, _) => vec![Pattern::Wild; arity],
        (Pattern::Member(a), Shape::Member(b)) if *a == b => Vec::new(),
        (Pattern::Bool(a), Shape::Bool(b)) if *a == b => Vec::new(),
        (Pattern::None, Shape::None) => Vec::new(),
        (Pattern::Tuple(items), Shape::Tuple) if items.len() == arity => items.clone(),
        (Pattern::List { front, back }, Shape::List(..)) => {
            let ends = back.as_deref().unwrap_or_default();
            let between = arity.checked_sub(front.len() + ends.len())?;
            if back.is_none() && between > 0 {
                return None;
            }
            let mut items = front.clone();
            items.resize(front.len() + between, Pattern::Wild);
            items.extend_from_slice(ends);
            items
        }
        (Pattern::Variant(a, inner), Shape::Variant(b)) if *a == b => vec![(**inner).clone()],
        (Pattern::Class(fields), Shape::Struct) if fields.len() == arity => fields.clone(),
        // Any pattern but `None` on a `T | None` matches a value of `T`.
        (Pattern::None, Shape::Some) => return None,
        (pattern, Shape::Some) => vec![pattern.clone()],
        _ => return None,
    };
    first.extend_from_slice(&row[1..]);
    Some(first)
}

/// A value of `space` with the shape `shape` and the parts `parts`, as a program writes it.
fn render(space: &Space, shape: Shape, mut parts: Vec<String>) -> String {
    match (space, shape) {
        (Space::Enum(members), Shape::Member(index)) => members[index].clone(),
        (_, Shape::Bool(value)) => if value { "True" } else { "False" }.to_owned(),
        (_, Shape::None) => "None".to_owned(),
        (_, Shape::Some) => parts.pop().unwrap_or_else(|| "_".to_owned()),
        (_, Shape::Variant(_)) => parts.pop().unwrap_or_else(|| "_".to_owned()),
        (Space::Struct { name, .. }, Shape::Struct) if name.is_empty() => "None".to_owned(),
        (Space::Struct { name, .. }, Shape::Struct) => {
            if parts.iter().all(|part| part == "_") {
                format!("{name}()")
            } else {
                format!("{name}({})", parts.join(", "))
            }
        }
        (_, Shape::List(_, star)) => {
            if let Some(place) = star {
                parts.insert(place, "*_".to_owned());
            }
            format!("[{}]", parts.join(", "))
        }
        (_, Shape::Tuple) if parts.len() == 1 => format!("({},)", parts[0]),
        _ => format!("({})", parts.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The space of an enum with three members.
    fn boundary() -> Space {
        Space::Enum(vec![
            "Boundary.PERIODIC".to_owned(),
            "Boundary.REFLECTING".to_owned(),
            "Boundary.ABSORBING".to_owned(),
        ])
    }

    #[test]
    fn enums_need_every_member_or_a_wildcard() {
        let all = [Pattern::Member(0), Pattern::Member(1), Pattern::Member(2)];
        assert_eq!(missing(&all, &boundary()), None);
        let two = [Pattern::Member(0), Pattern::Member(2)];
        assert_eq!(
            missing(&two, &boundary()).as_deref(),
            Some("Boundary.REFLECTING")
        );
        let either = [
            Pattern::Or(vec![Pattern::Member(0), Pattern::Member(1)]),
            Pattern::Wild,
        ];
        assert_eq!(missing(&either, &boundary()), None);
    }

    #[test]
    fn numbers_need_a_wildcard() {
        assert_eq!(
            missing(&[Pattern::Literal], &Space::Open).as_deref(),
            Some("_")
        );
        assert_eq!(
            missing(&[Pattern::Literal, Pattern::Wild], &Space::Open),
            None
        );
    }

    #[test]
    fn unions_need_every_member() {
        let neumann = Space::Struct {
            name: "Neumann".to_owned(),
            fields: vec![Space::Open],
        };
        let mode = Space::Struct {
            name: "Robin".to_owned(),
            fields: vec![Space::Bool],
        };
        let union = Space::Union(vec![neumann, mode]);
        let class = |index, field| Pattern::Variant(index, Box::new(Pattern::Class(vec![field])));
        let rows = [class(0, Pattern::Wild)];
        assert_eq!(missing(&rows, &union).as_deref(), Some("Robin()"));
        let rows = [class(0, Pattern::Wild), class(1, Pattern::Bool(true))];
        assert_eq!(missing(&rows, &union).as_deref(), Some("Robin(False)"));
        let rows = [class(1, Pattern::Wild), Pattern::Wild];
        assert_eq!(missing(&rows, &union), None);
    }

    /// A union of 30 structs of 12 `bool | None` fields each, which no case takes apart: trying
    /// every shape of every field would take 3 to the power of 12 steps a struct, and as many
    /// again for each struct beside it.
    #[test]
    fn fields_no_case_names_cost_nothing() {
        let field = Space::Optional(Box::new(Space::Bool));
        let member = |index: usize| Space::Struct {
            name: format!("Model{index}"),
            fields: vec![field.clone(); 12],
        };
        let union = Space::Union((0..30).map(member).collect());
        let pair = Space::Tuple(vec![union.clone(), union.clone()]);
        let class =
            |index| Pattern::Variant(index, Box::new(Pattern::Class(vec![Pattern::Wild; 12])));
        let rows: Vec<Pattern> = (0..30).map(class).collect();
        assert_eq!(missing(&rows, &union), None);
        assert_eq!(missing(&rows[..29], &union).as_deref(), Some("Model29()"));
        let first = |index| Pattern::Tuple(vec![class(index), Pattern::Wild]);
        let rows: Vec<Pattern> = (0..29).map(first).collect();
        assert_eq!(
            missing(&rows, &pair).as_deref(),
            Some("(Model29(), Model0())")
        );
    }

    /// A list pattern covers one length, or every length from its number of items when it has a
    /// `*rest`, whose items around it are matched from both ends.
    #[test]
    fn lists_need_every_length() {
        let space = Space::List(Box::new(Space::Bool));
        let exact = |items: &[Pattern]| Pattern::List {
            front: items.to_vec(),
            back: None,
        };
        let open = |front: &[Pattern], back: &[Pattern]| Pattern::List {
            front: front.to_vec(),
            back: Some(back.to_vec()),
        };
        let (yes, no, any) = (Pattern::Bool(true), Pattern::Bool(false), Pattern::Wild);
        let one = std::slice::from_ref(&any);
        let missed = |rows: &[Pattern]| missing(rows, &space);
        assert_eq!(missed(&[]).as_deref(), Some("_"));
        assert_eq!(missed(&[exact(&[])]).as_deref(), Some("[_, *_]"));
        assert_eq!(
            missed(&[exact(&[]), exact(one)]).as_deref(),
            Some("[_, _, *_]")
        );
        assert_eq!(missed(&[open(one, &[])]).as_deref(), Some("[]"));
        assert_eq!(missed(&[exact(&[]), open(&[], one)]), None);
        assert_eq!(missed(&[open(&[], &[])]), None);
        assert_eq!(
            missed(&[exact(&[]), open(std::slice::from_ref(&yes), &[])]).as_deref(),
            Some("[False, *_]")
        );
        let ends = [
            exact(&[]),
            exact(one),
            open(std::slice::from_ref(&yes), &[]),
            open(&[], std::slice::from_ref(&no)),
        ];
        assert_eq!(missed(&ends).as_deref(), Some("[False, *_, True]"));
        // The first item of one case is not the last but one of another.
        let apart = [
            exact(&[]),
            exact(one),
            open(&[], &[yes, any.clone()]),
            open(std::slice::from_ref(&no), one),
        ];
        assert_eq!(missed(&apart).as_deref(), Some("[True, *_, False, True]"));
    }

    /// A type without values is covered by no case at all, alone or in a tuple.
    #[test]
    fn a_type_without_values_needs_no_case() {
        let empty = Space::Enum(Vec::new());
        assert_eq!(missing(&[], &empty), None);
        assert_eq!(missing(&[], &Space::Tuple(vec![Space::Bool, empty])), None);
    }

    #[test]
    fn optionals_and_tuples_are_taken_apart() {
        let optional = Space::Optional(Box::new(Space::Bool));
        let rows = [Pattern::None, Pattern::Bool(true)];
        assert_eq!(missing(&rows, &optional).as_deref(), Some("False"));
        let pair = Space::Tuple(vec![Space::Bool, boundary()]);
        let rows = [
            Pattern::Tuple(vec![Pattern::Bool(true), Pattern::Wild]),
            Pattern::Tuple(vec![Pattern::Bool(false), Pattern::Member(0)]),
        ];
        assert_eq!(
            missing(&rows, &pair).as_deref(),
            Some("(False, Boundary.REFLECTING)")
        );
        assert_eq!(
            missing(&[], &Space::Tuple(vec![Space::Open])).as_deref(),
            Some("(_,)")
        );
    }
}
