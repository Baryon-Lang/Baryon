//! Tests of type display and layout, over a small database.

use crate::{
    Declared, Layout, LayoutError, Nominal, Primitive, Shape, Type, TypeKind, holds_itself, layout,
};
use database::{Db, File, Package, ParsedFile, Resolution};
use source::{FileId, SourceFile};
use syntax::{NodeId, Role, SyntaxKind, TreeBuilder};

mod frames;
mod lambdas;

/// The `Name` node of a one-name file.
fn name_node(database: &Database, file: File) -> NodeId {
    let tree = database.parse(file).tree();
    let statement = tree.children(tree.root()).next().unwrap();
    tree.children(statement).next().unwrap()
}

/// A database whose files each hold one name, such as `Particle`, standing for a class.
#[salsa::db]
#[derive(Clone, Default)]
pub(crate) struct Database {
    /// Salsa's inputs and caches.
    storage: salsa::Storage<Self>,
}

#[salsa::db]
impl salsa::Database for Database {}

#[salsa::db]
impl Db for Database {
    fn parse(&self, file: File) -> &ParsedFile {
        one_name(self, file)
    }

    fn resolve(&self, _: Package, _: File) -> &Resolution {
        unreachable!("type tests never resolve names")
    }
}

/// The tree of a file that is one name: a module holding an expression statement.
#[salsa::tracked(returns(ref), no_eq)]
fn one_name(db: &dyn Db, file: File) -> ParsedFile {
    let end = u32::try_from(file.source(db).text().len()).unwrap();
    let mut builder = TreeBuilder::new(file.id(db));
    builder.open(SyntaxKind::Module, Role::Root, 0, end);
    builder.open(SyntaxKind::ExpressionStatement, Role::Body, 0, end);
    builder.leaf(SyntaxKind::Name, Role::Value, 0, end);
    builder.close();
    builder.close();
    ParsedFile::new(builder.finish(), Vec::new())
}

/// A class type named `name`, declared in a file of its own.
fn class<'db>(database: &'db Database, name: &str, enumeration: bool) -> Type<'db> {
    let file = File::new(
        database,
        FileId::from_index(0),
        SourceFile::new("a.byn", name).unwrap(),
    );
    let nominal = Nominal {
        file,
        name: name_node(database, file),
        arguments: Vec::new(),
    };
    let kind = if enumeration {
        TypeKind::Enum(nominal)
    } else {
        TypeKind::Struct(nominal)
    };
    Type::new(database, kind)
}

pub(crate) fn primitive<'db>(database: &'db Database, name: &str) -> Type<'db> {
    Type::new(
        database,
        TypeKind::Primitive(Primitive::from_name(name).unwrap()),
    )
}

fn fixed<'db>(database: &'db Database, element: Type<'db>, lengths: Vec<u64>) -> Type<'db> {
    Type::new(
        database,
        TypeKind::Fixed {
            element,
            shape: Shape::new(lengths).unwrap(),
        },
    )
}

#[test]
fn types_display_as_programs_spell_them() {
    let database = Database::default();
    let f64 = primitive(&database, "f64");
    let int = primitive(&database, "int");
    let shown = |kind| Type::new(&database, kind).display(&database).to_string();
    assert_eq!(
        shown(TypeKind::Array {
            element: f64,
            rank: 3
        }),
        "Array[f64, 3]"
    );
    assert_eq!(
        shown(TypeKind::DeviceArray {
            element: f64,
            rank: 2
        }),
        "DeviceArray[f64, 2]"
    );
    assert_eq!(
        fixed(&database, f64, vec![3, 3])
            .display(&database)
            .to_string(),
        "Fixed[f64, (3, 3)]"
    );
    assert_eq!(shown(TypeKind::List(int)), "list[i64]");
    assert_eq!(
        shown(TypeKind::Dict {
            key: int,
            value: f64
        }),
        "dict[i64, f64]"
    );
    assert_eq!(shown(TypeKind::Tuple(vec![int, f64])), "tuple[i64, f64]");
    assert_eq!(shown(TypeKind::Optional(f64)), "f64 | None");
    // An optional of a union, a generic's `T | None` with `T` fixed to one (roadmap 1.9.314),
    // keeps the union in parentheses, since it is not the union with `None` added.
    let union = Type::new(&database, TypeKind::Union(vec![int, f64]));
    assert_eq!(shown(TypeKind::Optional(union)), "(i64 | f64) | None");
    assert_eq!(
        shown(crate::borrowing_callable(vec![f64, int], f64)),
        "Callable[[f64, i64], f64]"
    );
    let error = class(&database, "SolverError", false);
    assert_eq!(
        shown(TypeKind::Fallible {
            value: f64,
            errors: vec![error]
        }),
        "Raises[f64, SolverError]"
    );
    assert_eq!(
        class(&database, "Particle", false)
            .display(&database)
            .to_string(),
        "Particle"
    );
}

#[test]
fn equal_types_are_one_id() {
    let database = Database::default();
    let f64 = primitive(&database, "f64");
    assert_eq!(f64, primitive(&database, "float"));
    assert_ne!(f64, primitive(&database, "f32"));
    assert_eq!(
        fixed(&database, f64, vec![3]),
        fixed(&database, f64, vec![3])
    );
}

/// The layout of `ty`, where the class `Boundary` is an enum of 3 variants and every other class
/// is a struct of a `u8` then an `f64`.
fn layout_of<'db>(database: &'db Database, ty: Type<'db>) -> Result<(u64, u64), LayoutError> {
    let byte = primitive(database, "u8");
    let double = primitive(database, "f64");
    let declared = |nominal: &Nominal<'db>| {
        if nominal.file.source(database).text() == "Boundary" {
            Declared::Enum { variants: 3 }
        } else {
            Declared::Struct(vec![byte, double])
        }
    };
    layout(database, ty, &declared).map(|layout| (layout.size(), layout.align()))
}

#[test]
fn layouts_follow_the_documented_rules() {
    let database = Database::default();
    let f64 = primitive(&database, "f64");
    let f32 = primitive(&database, "f32");
    let byte = primitive(&database, "u8");
    let of = |kind| layout_of(&database, Type::new(&database, kind));
    assert_eq!(
        layout_of(&database, primitive(&database, "complex128")),
        Ok((16, 8))
    );
    assert_eq!(
        layout_of(&database, fixed(&database, f32, vec![3, 3])),
        Ok((36, 4))
    );
    assert_eq!(
        of(TypeKind::Array {
            element: f64,
            rank: 3
        }),
        Ok((56, 8))
    );
    assert_eq!(
        of(TypeKind::DeviceArray {
            element: f64,
            rank: 3
        }),
        Ok((64, 8))
    );
    assert_eq!(of(TypeKind::List(f64)), Ok((24, 8)));
    assert_eq!(
        of(TypeKind::Dict {
            key: f64,
            value: f64
        }),
        Ok((8, 8))
    );
    assert_eq!(of(TypeKind::Str), Ok((16, 8)));
    assert_eq!(of(TypeKind::Tuple(vec![byte, f64, byte])), Ok((24, 8)));
    assert_eq!(of(TypeKind::Optional(f64)), Ok((16, 8)));
    assert_eq!(of(TypeKind::None), Ok((0, 1)));
    assert_eq!(of(crate::borrowing_callable(vec![f64], f64)), Ok((0, 1)));
    let particle = class(&database, "Particle", false);
    assert_eq!(layout_of(&database, particle), Ok((16, 8)));
    assert_eq!(
        of(TypeKind::Fallible {
            value: f32,
            errors: vec![particle]
        }),
        Ok((24, 8))
    );
    assert_eq!(
        layout_of(&database, class(&database, "Boundary", true)),
        Ok((1, 1))
    );
}

#[test]
fn types_without_a_layout_say_why() {
    let database = Database::default();
    let file = File::new(
        &database,
        FileId::from_index(0),
        SourceFile::new("a.byn", "T").unwrap(),
    );
    let name = name_node(&database, file);
    let parameter = Type::new(&database, TypeKind::Parameter { file, name });
    assert_eq!(layout_of(&database, parameter), Err(LayoutError::Generic));
    let unknown = Type::new(&database, TypeKind::Unknown);
    assert_eq!(
        layout_of(&database, Type::new(&database, TypeKind::List(unknown))),
        Ok((24, 8))
    );
    assert_eq!(
        layout_of(
            &database,
            Type::new(&database, TypeKind::Tuple(vec![unknown]))
        ),
        Err(LayoutError::Unknown)
    );
    let huge = fixed(&database, primitive(&database, "f64"), vec![u64::MAX / 2]);
    assert_eq!(layout_of(&database, huge), Err(LayoutError::TooLarge));
}

#[test]
fn a_struct_that_contains_itself_has_no_layout() {
    let database = Database::default();
    let node = class(&database, "Node", false);
    let declared = |_: &Nominal<'_>| Declared::Struct(vec![node]);
    assert_eq!(
        layout(&database, node, &declared),
        Err(LayoutError::Recursive)
    );
}

/// The size of `ty`, when it has a layout.
fn size<'db>(
    db: &'db dyn salsa::Database,
    ty: Type<'db>,
    declared: &dyn Fn(&Nominal<'db>) -> Declared<'db>,
) -> Result<u64, LayoutError> {
    layout(db, ty, declared).map(Layout::size)
}

/// A struct holds itself through a `list`, a `dict`, a `T | None` or another struct, and its
/// `T | None` is then one pointer, so the struct has a size (decision 0076). A struct that only
/// holds other structs does not hold itself.
#[test]
fn a_struct_that_holds_itself_through_a_container_has_a_layout() {
    let database = Database::default();
    let db: &dyn salsa::Database = &database;
    let node = class(&database, "Node", false);
    let other = class(&database, "Other", false);
    let word = primitive(&database, "i64");
    let next = Type::new(db, TypeKind::Optional(node));
    let kids = Type::new(db, TypeKind::List(node));
    let named = Type::new(
        db,
        TypeKind::Dict {
            key: Type::new(db, TypeKind::Str),
            value: node,
        },
    );
    for field in [next, kids, named] {
        let declared = |nominal: &Nominal<'_>| {
            if nominal.file.source(&database).text() == "Node" {
                Declared::Struct(vec![word, field])
            } else {
                Declared::Struct(vec![word])
            }
        };
        assert!(holds_itself(db, node, &declared));
        assert!(!holds_itself(db, other, &declared));
        assert!(!holds_itself(db, field, &declared));
        assert_eq!(
            size(db, node, &declared),
            Ok(8 + size(db, field, &declared).unwrap())
        );
    }
    // `Node | None` inside `Node` is a pointer; a `Node` by value is still infinitely large.
    let declared = |_: &Nominal<'_>| Declared::Struct(vec![word, next]);
    assert_eq!(size(db, next, &declared), Ok(8));
    let declared = |_: &Nominal<'_>| Declared::Struct(vec![word, node]);
    assert!(holds_itself(db, node, &declared));
    assert_eq!(layout(db, node, &declared), Err(LayoutError::Recursive));
    // Two structs that hold each other each hold themselves.
    let declared = |nominal: &Nominal<'_>| {
        if nominal.file.source(&database).text() == "Node" {
            Declared::Struct(vec![Type::new(db, TypeKind::List(other))])
        } else {
            Declared::Struct(vec![next])
        }
    };
    assert!(holds_itself(db, node, &declared));
    assert!(holds_itself(db, other, &declared));
    assert_eq!(size(db, other, &declared), Ok(8));
}

#[test]
fn records_pad_between_and_after_fields() {
    let byte = Layout::new(1, 1).unwrap();
    let double = Layout::new(8, 8).unwrap();
    let record = Layout::record([double, byte]).unwrap();
    assert_eq!(record.offsets(), [0, 8]);
    assert_eq!(record.layout().size(), 16);
    assert_eq!(Layout::record([]).unwrap().layout(), Layout::EMPTY);
}

/// A function's own type, `lorenz` read as a value, shows as its signature, which is what a
/// program can spell, and takes no bytes, as a `Callable` does (decision 0026).
#[test]
fn a_function_type_shows_its_signature_and_takes_no_bytes() {
    let database = Database::default();
    let file = File::new(
        &database,
        FileId::from_index(0),
        SourceFile::new("a.byn", "lorenz").unwrap(),
    );
    let package = Package::new(&database, vec![file]);
    let item = crate::Item::new(&database, package, file, name_node(&database, file));
    let f64 = primitive(&database, "f64");
    let callable = Type::new(&database, crate::borrowing_callable(vec![f64], f64));
    let function = Type::new(
        &database,
        TypeKind::Function {
            item,
            type_arguments: Vec::new(),
            callable,
            captures: Vec::new(),
        },
    );
    assert_ne!(function, callable);
    assert_eq!(
        function.display(&database).to_string(),
        "Callable[[f64], f64]"
    );
    assert_eq!(layout_of(&database, function), Ok((0, 1)));
}

/// `random.Philox` shows its name, lays out as 11 words, and is distinct from every other type.
#[test]
fn philox_is_eleven_words() {
    let database = Database::default();
    let philox = Type::new(&database, TypeKind::Standard(crate::StandardType::Philox));
    assert_eq!(philox.display(&database).to_string(), "Philox");
    assert_eq!(layout_of(&database, philox), Ok((88, 8)));
}

/// A `File` shows its name, is one pointer, and owns an open file that a drop releases, which
/// a `Philox` does not.
#[test]
fn file_is_one_word_that_owns_an_open_file() {
    let database = Database::default();
    let file = Type::new(&database, TypeKind::Standard(crate::StandardType::File));
    assert_eq!(file.display(&database).to_string(), "File");
    assert_eq!(layout_of(&database, file), Ok((8, 8)));
    assert!(crate::StandardType::File.owns_resources());
    assert!(!crate::StandardType::Philox.owns_resources());
}

#[test]
fn a_union_is_one_type_however_it_is_written() {
    let database = Database::default();
    let periodic = class(&database, "Periodic", false);
    let dirichlet = class(&database, "Dirichlet", false);
    let none = Type::new(&database, TypeKind::None);
    let union = crate::union(&database, [periodic, dirichlet]);
    assert_eq!(union, crate::union(&database, [dirichlet, periodic]));
    assert_eq!(
        union,
        crate::union(&database, [periodic, union, dirichlet, periodic])
    );
    assert_eq!(union.display(&database).to_string(), "Dirichlet | Periodic");
    assert_eq!(
        crate::union(&database, [none, union])
            .display(&database)
            .to_string(),
        "Dirichlet | Periodic | None"
    );
    let optional = crate::union(&database, [periodic, none]);
    assert_eq!(optional, Type::new(&database, TypeKind::Optional(periodic)));
    assert_eq!(
        crate::union(&database, [optional, dirichlet]),
        crate::union(&database, [none, dirichlet, periodic])
    );
    assert_eq!(crate::union(&database, [periodic, periodic]), periodic);
    let unknown = Type::new(&database, TypeKind::Unknown);
    assert_eq!(crate::union(&database, [periodic, unknown]), unknown);
}

#[test]
fn a_union_is_a_tag_then_room_for_its_largest_member() {
    let database = Database::default();
    let particle = class(&database, "Particle", false);
    let boundary = class(&database, "Boundary", true);
    let none = Type::new(&database, TypeKind::None);
    // `Particle` is a `u8` then an `f64`, 16 bytes, after a one-byte tag padded to 8.
    let union = crate::union(&database, [particle, boundary, none]);
    assert_eq!(layout_of(&database, union), Ok((24, 8)));
    let small = crate::union(
        &database,
        [boundary, none, Type::new(&database, TypeKind::Str)],
    );
    assert_eq!(layout_of(&database, small), Ok((24, 8)));
}

#[test]
fn a_union_keeps_one_of_each_member_even_when_two_display_alike() {
    let database = Database::default();
    let periodic = class(&database, "Periodic", false);
    // A second class named `Periodic` in a file of the same path: a redefinition the checker
    // rejects, but `union` must still keep each type once and in one order.
    let file = File::new(
        &database,
        FileId::from_index(1),
        SourceFile::new("a.byn", "Periodic").unwrap(),
    );
    let twin = Type::new(
        &database,
        TypeKind::Struct(Nominal {
            file,
            name: name_node(&database, file),
            arguments: Vec::new(),
        }),
    );
    let union = crate::union(&database, [periodic, twin, periodic]);
    let TypeKind::Union(members) = union.kind(&database) else {
        panic!("two distinct types make a union");
    };
    assert_eq!(members.len(), 2);
    assert_eq!(union, crate::union(&database, [twin, periodic, twin]));
}

/// `*Ts` shows as written, inside a tuple and a `Callable`, has no layout, and splices away once
/// `Ts` is bound to a tuple (the decision 0026 amendment).
#[test]
fn an_unpacked_type_parameter_shows_and_splices() {
    let database = Database::default();
    let file = File::new(
        &database,
        FileId::from_index(0),
        SourceFile::new("a.byn", "Ts").unwrap(),
    );
    let name = name_node(&database, file);
    let pack = Type::new(&database, TypeKind::Parameter { file, name });
    let unpacked = Type::new(&database, TypeKind::Unpacked(pack));
    let float = primitive(&database, "f64");
    let tuple = Type::new(&database, TypeKind::Tuple(vec![unpacked]));
    let callable = Type::new(
        &database,
        crate::borrowing_callable(vec![float, unpacked], float),
    );
    assert_eq!(tuple.display(&database).to_string(), "tuple[*Ts]");
    assert_eq!(
        callable.display(&database).to_string(),
        "Callable[[f64, *Ts], f64]"
    );
    assert_eq!(layout_of(&database, tuple), Err(LayoutError::Generic));
    // Still a parameter: nothing to splice.
    assert_eq!(crate::spliced(&database, vec![unpacked]), vec![unpacked]);
    // Bound to the empty tuple, `*Ts` leaves nothing.
    let empty = Type::new(&database, TypeKind::Tuple(Vec::new()));
    let bound = Type::new(&database, TypeKind::Unpacked(empty));
    assert_eq!(crate::spliced(&database, vec![float, bound]), vec![float]);
}
