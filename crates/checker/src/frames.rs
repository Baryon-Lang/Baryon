//! The `DataFrame[S]` type form (decision 0045): the struct `S` lists the frame's columns, one
//! field for each, and a row of the frame is an `S`.

use crate::embed;
use crate::lower::Lowerer;
use syntax::NodeId;
use types::{Column, Float, Nominal, Primitive, Type, TypeDb, TypeKind};

impl<'db> Lowerer<'db> {
    /// `DataFrame[schema]`, written at `node` with the type arguments of `subscript`: a frame
    /// with one column for each field of the struct `schema` names, in the order the struct
    /// declares them.
    pub(crate) fn frame(&mut self, node: NodeId, subscript: Option<NodeId>) -> Type<'db> {
        let Some(subscript) = subscript else {
            return self.error(
                node,
                "`DataFrame` needs type arguments",
                "no type arguments",
                Some(
                    "name the struct whose fields are the columns, for example `DataFrame[Trade]`",
                ),
            );
        };
        let &[schema] = self.arguments(subscript).as_slice() else {
            let found = self.arguments(subscript).len();
            return self.arity(node, "DataFrame", 1, found);
        };
        let row = self.lower(schema);
        self.frame_of(schema, row)
    }

    /// The frame type whose rows are the struct `row`: one column for each of its fields. An
    /// error, reported at `schema`, when `row` is not a struct of columns.
    pub(crate) fn frame_of(&mut self, schema: NodeId, row: Type<'db>) -> Type<'db> {
        let TypeKind::Struct(nominal) = row.kind(self.db) else {
            if matches!(row.kind(self.db), TypeKind::Unknown) {
                return row;
            }
            let message = format!(
                "a `DataFrame`'s schema is a struct that lists its columns, found `{}`",
                row.display(self.db)
            );
            return self.error(
                schema,
                &message,
                "not a struct",
                Some(
                    "declare the columns as the fields of a struct, `class Trade(Struct):` with \
                     `price: f64` and `volume: i64`, then write `DataFrame[Trade]`",
                ),
            );
        };
        let fields = embed::fields(self.db, self.package, nominal);
        if fields.is_empty() {
            let message = format!(
                "`{}` has no fields, so a `DataFrame` of it would have no columns",
                row.display(self.db)
            );
            return self.error(schema, &message, "no columns", None);
        }
        let mut columns = Vec::new();
        for (name, element) in fields {
            if matches!(element.kind(self.db), TypeKind::Unknown) {
                return element;
            }
            if !is_column(self.db, element) {
                let message = format!(
                    "a column of a `DataFrame` cannot hold `{}` yet",
                    element.display(self.db)
                );
                let label = format!("the field `{name}` would be such a column");
                return self.error(schema, &message, &label, Some(COLUMN_TYPES));
            }
            columns.push(Column { name, element });
        }
        let row = Some(row);
        Type::new(self.db, TypeKind::DataFrame { columns, row })
    }

    /// `ty`, the type of a struct field written at `annotation`, or the unknown type after an
    /// error when it is or holds a `DataFrame` or a text array, `Array[str, 1]`. Lowering
    /// stores each as a tuple of arrays in every body it builds, but a struct's declaration is
    /// read by the stages after it too, so a field cannot hold one until they learn that.
    pub(crate) fn without_frame(&mut self, annotation: NodeId, ty: Type<'db>) -> Type<'db> {
        if crate::body::relations::holds_text_array(self.db, ty) {
            return self.error(
                annotation,
                "a struct field cannot hold an array of `str` yet",
                "holds an array of `str`",
                Some(
                    "keep the array in a variable and pass it beside the struct, or hold a \
                     `list[str]`; like a frame in a struct field, this is roadmap idea I.49",
                ),
            );
        }
        if crate::body::relations::holds_optional_array(self.db, ty) {
            return self.error(
                annotation,
                "a struct field cannot hold an array with missing values yet",
                "holds an array that may hold `None`",
                Some(
                    "keep the array in a variable and pass it beside the struct; like a frame \
                     in a struct field, this is roadmap idea I.49",
                ),
            );
        }
        if !crate::body::relations::holds_frame(self.db, ty) {
            return ty;
        }
        self.error(
            annotation,
            "a struct field cannot hold a `DataFrame` yet",
            "holds a frame",
            Some(
                "keep the frame in a variable and pass it beside the struct; frames in struct \
                 fields are roadmap idea I.49",
            ),
        )
    }
}

/// The library's file that defines `Time`.
const TIME_FILE: &str = "<std>/astrobaryon.time.byn";
/// The library's file that defines `SkyCoord`.
const SKY_FILE: &str = "<std>/coordinates_sky.byn";
/// The library's file that defines `datetime`.
const MOMENT_FILE: &str = "<std>/datetime.byn";
/// The library's file that defines `timedelta`.
const SPAN_FILE: &str = "<std>/datetime_spans.byn";

/// What a column may hold today, for the note of an error about one that holds something else.
pub(crate) const COLUMN_TYPES: &str = "a column holds numbers, `bool` or `str` today, any \
    of which may be `None`, or floats with a unit, `Quantity[u.pc]`, `datetime`s, `timedelta`s, \
     `Time`s or `SkyCoord`s, which may not";

/// A class whose values a frame's column may hold (decision 0100): the column is one value of the
/// class, of many times or positions, or for Python's dates and spans an array of them.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ColumnClass {
    /// `Time` of the library's `astrobaryon.time`.
    Time,
    /// `SkyCoord` of the library's `astrobaryon.coordinates`.
    SkyCoord,
    /// `datetime` of the library's `datetime`.
    Moment,
    /// `timedelta` of the library's `datetime`.
    Span,
}

impl ColumnClass {
    /// The class of `ty` when it is one time or one position, `Time[f64]` or `SkyCoord[f64]`, or a
    /// `datetime` or a `timedelta`, and `None` for any other type.
    pub(crate) fn of<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> Option<Self> {
        let TypeKind::Struct(class) = ty.kind(db) else {
            return None;
        };
        let float = TypeKind::Primitive(Primitive::Float(Float::F64));
        let one = match class.arguments.as_slice() {
            [] => false,
            [argument] if *argument.kind(db) == float => true,
            _ => return None,
        };
        let source = class.file.source(db);
        let name = db.parse(class.file).tree().text(class.name, source.text());
        match (source.name(), name, one) {
            (TIME_FILE, "Time", true) => Some(Self::Time),
            (SKY_FILE, "SkyCoord", true) => Some(Self::SkyCoord),
            (MOMENT_FILE, "datetime", false) => Some(Self::Moment),
            (SPAN_FILE, "timedelta", false) => Some(Self::Span),
            _ => None,
        }
    }

    /// Whether a column of the class is an array of its values, as one of Python's dates is, and
    /// not one value of the class that holds many.
    pub(crate) fn is_plain(self) -> bool {
        matches!(self, Self::Moment | Self::Span)
    }

    /// Whether the values of the class have an order, so a column of them can be a key of
    /// `groupby` and `merge` and its rows can be compared: any but positions on the sky.
    pub(crate) fn is_ordered(self) -> bool {
        self != Self::SkyCoord
    }

    /// What a column of the class holds, for the label of an error.
    pub(crate) fn values(self) -> &'static str {
        match self {
            Self::Time => "times",
            Self::SkyCoord => "positions",
            Self::Moment => "dates",
            Self::Span => "spans of time",
        }
    }

    /// The note of an error about something a column of the class does not do, for which numbers
    /// made from its values do.
    pub(crate) fn as_numbers(self) -> &'static str {
        match self {
            Self::Time => {
                "make a column of numbers from the times, `df.assign(day=df.when.mjd)`, and use \
                 that"
            }
            Self::SkyCoord => {
                "make a column of numbers from the positions, `df.assign(ra=df.place.ra.degree)`, \
                 and use that"
            }
            Self::Moment => {
                "make a column of numbers from the dates, \
                 `df.assign(day=Array([t.toordinal() for t in df.when]))`, and use that"
            }
            Self::Span => {
                "make a column of numbers from the spans, \
                 `df.assign(hours=df.gap / timedelta(hours=1))`, and use that"
            }
        }
    }
}

/// Whether a column of a frame may hold elements of type `ty` today: a number, a `bool`, a
/// `str`, whose column is a text array, one of those that may be `None`, whose column is an
/// array with missing values, or a float with a unit, whose column is an array with that unit, or
/// a `Time` or a `SkyCoord`, whose column is one of many (decision 0100), or a `datetime` or a
/// `timedelta`, whose column is an array of them.
pub(crate) fn is_column<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> bool {
    match ty.kind(db) {
        TypeKind::Primitive(_) | TypeKind::Str => true,
        TypeKind::Quantity { value, .. } => {
            matches!(value.kind(db), TypeKind::Primitive(Primitive::Float(_)))
        }
        TypeKind::Optional(element) => {
            matches!(element.kind(db), TypeKind::Primitive(_) | TypeKind::Str)
        }
        TypeKind::Struct(_) => ColumnClass::of(db, ty).is_some(),
        _ => false,
    }
}

/// The type of the elements of the column that `values` becomes when a frame takes it, the
/// inverse of [`Column::array`]: `f64` for an `Array[f64, 1]`, and that float with its unit for
/// a `Quantity[Array[f64, 1], u.pc]`, and `Time[f64]` for a `Time[Array[f64, 1]]`. `None` when
/// `values` is not an array of rank 1; whether a column may hold the elements is [`is_column`]'s
/// to say.
pub(crate) fn column_element<'db>(db: &'db dyn TypeDb, values: Type<'db>) -> Option<Type<'db>> {
    match values.kind(db) {
        TypeKind::Array { element, rank: 1 } => Some(*element),
        TypeKind::TextArray => Some(Type::new(db, TypeKind::Str)),
        TypeKind::OptionalArray(element) => Some(Type::new(db, TypeKind::Optional(*element))),
        TypeKind::Quantity { value, unit } => {
            let TypeKind::Array { element, rank: 1 } = value.kind(db) else {
                return None;
            };
            let kind = TypeKind::Quantity {
                value: *element,
                unit: unit.clone(),
            };
            Some(Type::new(db, kind))
        }
        TypeKind::Struct(class) => {
            let &[many] = class.arguments.as_slice() else {
                return None;
            };
            let TypeKind::Array { element, rank: 1 } = many.kind(db) else {
                return None;
            };
            let arguments = vec![*element];
            Some(Type::new(
                db,
                TypeKind::Struct(Nominal {
                    arguments,
                    ..class.clone()
                }),
            ))
        }
        _ => None,
    }
}
