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
                Some("for example `DataFrame[Trade]`"),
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

/// What a column may hold today, for the note of an error about one that holds something else.
pub(crate) const COLUMN_TYPES: &str = "a column holds numbers, `bool` or `str` today, any \
    of which may be `None`, or floats with a unit, `Quantity[u.pc]`, or `Time`s, which may not";

/// The note of an error about something a column of times does not do, for which numbers made from
/// the times do.
pub(crate) const TIMES_AS_NUMBERS: &str =
    "make a column of numbers from the times, `df.assign(day=df.when.mjd)`, and use that";

/// Whether `ty` is one time, `Time[f64]` of the library's `astrobaryon.time`.
pub(crate) fn is_time<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> bool {
    let TypeKind::Struct(class) = ty.kind(db) else {
        return false;
    };
    let float = TypeKind::Primitive(Primitive::Float(Float::F64));
    let source = class.file.source(db);
    source.name() == TIME_FILE
        && db.parse(class.file).tree().text(class.name, source.text()) == "Time"
        && matches!(class.arguments.as_slice(), [argument] if *argument.kind(db) == float)
}

/// Whether a column of a frame may hold elements of type `ty` today: a number, a `bool`, a
/// `str`, whose column is a text array, one of those that may be `None`, whose column is an
/// array with missing values, or a float with a unit, whose column is an array with that unit, or
/// a `Time`, whose column is a `Time` of many (decision 0100).
pub(crate) fn is_column<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> bool {
    match ty.kind(db) {
        TypeKind::Primitive(_) | TypeKind::Str => true,
        TypeKind::Quantity { value, .. } => {
            matches!(value.kind(db), TypeKind::Primitive(Primitive::Float(_)))
        }
        TypeKind::Optional(element) => {
            matches!(element.kind(db), TypeKind::Primitive(_) | TypeKind::Str)
        }
        TypeKind::Struct(_) => is_time(db, ty),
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
