//! Tests of the type of a lambda, a function's type that also lists what the lambda reads (the
//! decision 0026 amendment of 2026-12-23).

use super::{Database, layout_of, name_node, primitive};
use crate::{Item, Type, TypeKind, borrowing_callable};
use database::{File, Package};
use source::{FileId, SourceFile};

/// A lambda that reads an `i32` and an `f64` shows its signature alone, as a named function
/// does, and is laid out as the tuple of what it reads.
#[test]
fn a_lambda_is_laid_out_as_the_tuple_of_what_it_reads() {
    let database = Database::default();
    let text = SourceFile::new("a.byn", "lorenz").unwrap();
    let file = File::new(&database, FileId::from_index(0), text);
    let package = Package::new(&database, vec![file]);
    let item = Item::new(&database, package, file, name_node(&database, file));
    let f64 = primitive(&database, "f64");
    let captures = vec![primitive(&database, "i32"), f64];
    let lambda = Type::new(
        &database,
        TypeKind::Function {
            item,
            type_arguments: Vec::new(),
            callable: Type::new(&database, borrowing_callable(vec![f64], f64)),
            captures: captures.clone(),
        },
    );
    assert_eq!(
        lambda.display(&database).to_string(),
        "Callable[[f64], f64]"
    );
    let tuple = Type::new(&database, TypeKind::Tuple(captures));
    assert_eq!(layout_of(&database, lambda), layout_of(&database, tuple));
    assert_eq!(layout_of(&database, lambda), Ok((16, 8)));
}
