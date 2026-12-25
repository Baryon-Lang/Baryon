//! Views: the header a `Slice`, `Transpose` or `Reshape` step builds, elements read through it,
//! its length, and the panics of a range out of bounds and of a reshape of the wrong size.

use super::{Database, assign, build, end, parameter, primitive, run, span};
use mir::{Body, Check, Local, Operand, Place, Projection, Rvalue, SliceIndex, TerminatorKind};
use types::{Float, Integer, Mode, Primitive, Type, TypeKind};

/// The parameters every function takes: `grid: Array[f64, 2]`, then the `i64`s `start`,
/// `length`, `step`, `column` and `k`.
fn parameters(database: &Database) -> Vec<(Type<'_>, Mode)> {
    let f64 = primitive(database, Primitive::Float(Float::F64));
    let i64 = primitive(database, Primitive::Integer(Integer::I64));
    let grid = Type::new(
        database,
        TypeKind::Array {
            element: f64,
            rank: 2,
        },
    );
    vec![
        (grid, Mode::Borrow),
        (i64, Mode::Borrow),
        (i64, Mode::Borrow),
        (i64, Mode::Borrow),
        (i64, Mode::Borrow),
        (i64, Mode::Borrow),
    ]
}

/// A body returning `returns` with [`parameters`], one `bool` local, and one block that
/// first asserts `check` on that local when there is one, then assigns `rvalue` to the return
/// value.
fn body<'db>(
    database: &'db Database,
    returns: Type<'db>,
    rvalue: Rvalue<'db>,
    check: Option<Check<'db>>,
) -> Body<'db> {
    let mut body = Body::new(returns, span());
    for (index, (ty, mode)) in parameters(database).into_iter().enumerate() {
        body.push_local(ty, parameter(&format!("p{index}"), mode), span());
    }
    let flag = body.push_local(
        primitive(database, Primitive::Bool),
        mir::LocalKind::Temporary,
        span(),
    );
    let statements = vec![assign(Local::RETURN, rvalue)];
    if let Some(check) = check {
        let entry = body.push_block(end(TerminatorKind::Assert {
            condition: Operand::Copy(flag.into()),
            check,
            target: mir::BlockId::new(1),
        }));
        body.blocks[entry.index()].statements = vec![assign(
            flag,
            Rvalue::Use(Operand::Constant(mir::Constant {
                ty: primitive(database, Primitive::Bool),
                value: mir::ConstantValue::Bool(false),
            })),
        )];
    }
    let block = body.push_block(end(TerminatorKind::Return));
    body.blocks[block.index()].statements = statements;
    body
}

/// `grid[start for length by step, column]`: rows from `start`, of one column.
fn column() -> Place {
    Place::from(Local::new(1)).project(Projection::Slice(vec![
        SliceIndex::Range {
            start: Local::new(2),
            length: Local::new(3),
            step: Local::new(4),
        },
        SliceIndex::Index(Local::new(5)),
    ]))
}

/// The C program: a 4 by 3 grid holding `10 * i + j`, read through views of its columns.
const MAIN: &str = r#"
    #include <stdio.h>
    #include <stdint.h>
    typedef struct { double *data; int64_t length[2], stride[2]; } Grid;
    double pick(const Grid *, int64_t, int64_t, int64_t, int64_t, int64_t);
    int64_t count(const Grid *, int64_t, int64_t, int64_t, int64_t, int64_t);
    double fail(const Grid *, int64_t, int64_t, int64_t, int64_t, int64_t);
    int main(void) {
        double data[12];
        for (int i = 0; i < 12; i++) data[i] = 10 * (i / 3) + i % 3;
        Grid grid = { data, { 4, 3 }, { 3, 1 } };
        printf("%g %g %g\n", pick(&grid, 1, 2, 2, 2, 1), pick(&grid, 3, 4, -1, 0, 3),
               pick(&grid, 0, 4, 1, 1, 0));
        printf("%lld\n", (long long)count(&grid, 0, 2, 2, 1, 0));
        fail(&grid, 0, 0, 1, 0, 0);
        return 0;
    }
"#;

/// A view's header points at its first element with the base's strides times its steps, so
/// an element read through it is the base's element there, forwards or backwards; its length
/// is the range's; and a failed `SliceInBounds` check calls the runtime's slice panic with the
/// start, stop, dimension and length.
#[test]
fn views_read_through_their_strides() {
    let database = Database::default();
    let f64 = primitive(&database, Primitive::Float(Float::F64));
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let element = column().project(Projection::Index(vec![Local::new(6)]));
    let check = Check::SliceInBounds {
        dimension: 0,
        start: Operand::Constant(mir::Constant::integer(i64, 2)),
        stop: Operand::Constant(mir::Constant::integer(i64, 12)),
        length: Operand::Constant(mir::Constant::integer(i64, 10)),
    };
    let functions = [
        (
            "pick",
            body(&database, f64, Rvalue::Use(Operand::Copy(element)), None),
        ),
        (
            "count",
            body(&database, i64, Rvalue::Length(column(), 0), None),
        ),
        (
            "fail",
            body(
                &database,
                f64,
                Rvalue::Use(Operand::Constant(mir::Constant::float(f64, 0.0))),
                Some(check),
            ),
        ),
    ];
    let text = super::module(&database, &functions);
    assert!(
        text.contains("alloca { ptr, [1 x i64], [1 x i64] }"),
        "{text}"
    );
    let executable = build("views", &text, MAIN);
    assert_eq!(
        run(&executable, &[]),
        Err("32 0 1\n2\npanic: slice 2:12 is out of range for dimension 0 of length 10\n  --> heat.byn:1:1\n".to_owned())
    );
}

/// `grid[start for length by step, None, column]`: a column of rows with a new axis between,
/// a view of rank 2 whose second dimension has length 1 and uses up none of the grid's.
fn with_new_axis() -> Place {
    Place::from(Local::new(1)).project(Projection::Slice(vec![
        SliceIndex::Range {
            start: Local::new(2),
            length: Local::new(3),
            step: Local::new(4),
        },
        SliceIndex::NewAxis,
        SliceIndex::Index(Local::new(5)),
    ]))
}

/// The C program for [`a_new_axis_has_length_one_and_takes_no_dimension`]: the same grid.
const NEW_AXIS_MAIN: &str = r#"
    #include <stdio.h>
    #include <stdint.h>
    typedef struct { double *data; int64_t length[2], stride[2]; } Grid;
    double pick(const Grid *, int64_t, int64_t, int64_t, int64_t, int64_t);
    int64_t axis(const Grid *, int64_t, int64_t, int64_t, int64_t, int64_t);
    int main(void) {
        double data[12];
        for (int i = 0; i < 12; i++) data[i] = 10 * (i / 3) + i % 3;
        Grid grid = { data, { 4, 3 }, { 3, 1 } };
        printf("%g %lld\n", pick(&grid, 1, 2, 2, 2, 0), (long long)axis(&grid, 0, 4, 1, 1, 0));
        return 0;
    }
"#;

/// A new axis adds a dimension of length 1 to the view's header and moves its data pointer by
/// nothing, so `view[k, k]` with `k` 0 reads the grid at the range's start, and the view's
/// dimension 1 has length 1.
#[test]
fn a_new_axis_has_length_one_and_takes_no_dimension() {
    let database = Database::default();
    let f64 = primitive(&database, Primitive::Float(Float::F64));
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let element = with_new_axis().project(Projection::Index(vec![Local::new(6), Local::new(6)]));
    let functions = [
        (
            "pick",
            body(&database, f64, Rvalue::Use(Operand::Copy(element)), None),
        ),
        (
            "axis",
            body(&database, i64, Rvalue::Length(with_new_axis(), 1), None),
        ),
    ];
    let text = super::module(&database, &functions);
    assert!(
        text.contains("alloca { ptr, [2 x i64], [2 x i64] }"),
        "{text}"
    );
    let executable = build("new-axis", &text, NEW_AXIS_MAIN);
    assert_eq!(run(&executable, &[]), Ok("12 1\n".to_owned()));
}

/// The C program for [`transposes_and_reshapes_read_the_same_elements`]: the same grid.
const TRANSPOSE_MAIN: &str = r#"
    #include <stdio.h>
    #include <stdint.h>
    typedef struct { double *data; int64_t length[2], stride[2]; } Grid;
    double turned(const Grid *, int64_t, int64_t, int64_t, int64_t, int64_t);
    int64_t rows(const Grid *, int64_t, int64_t, int64_t, int64_t, int64_t);
    double flat(const Grid *, int64_t, int64_t, int64_t, int64_t, int64_t);
    double fail(const Grid *, int64_t, int64_t, int64_t, int64_t, int64_t);
    int main(void) {
        double data[12];
        for (int i = 0; i < 12; i++) data[i] = 10 * (i / 3) + i % 3;
        Grid grid = { data, { 4, 3 }, { 3, 1 } };
        printf("%g %lld\n", turned(&grid, 2, 0, 0, 0, 1), (long long)rows(&grid, 0, 0, 0, 0, 0));
        printf("%g %g\n", flat(&grid, 2, 6, 0, 0, 1), flat(&grid, 6, 2, 2, 0, 1));
        fail(&grid, 0, 0, 0, 0, 0);
        return 0;
    }
"#;

/// The C program for [`a_transpose_takes_any_order_of_axes`]: the grid of 4 by 3, read as 2 by 3
/// by 2.
const ORDER_MAIN: &str = r#"
    #include <stdio.h>
    #include <stdint.h>
    typedef struct { double *data; int64_t length[2], stride[2]; } Grid;
    double turned(const Grid *, int64_t, int64_t, int64_t, int64_t, int64_t);
    int64_t first(const Grid *, int64_t, int64_t, int64_t, int64_t, int64_t);
    int main(void) {
        double data[12];
        for (int i = 0; i < 12; i++) data[i] = i;
        Grid grid = { data, { 4, 3 }, { 3, 1 } };
        printf("%g %lld\n", turned(&grid, 2, 2, 3, 2, 1), (long long)first(&grid, 2, 2, 3, 2, 1));
        return 0;
    }
"#;

/// With the order `[1, 2, 0]`, element `[i, j, k]` of the view is element `[k, i, j]` of the
/// base, and the view's first length is the base's second: of the grid read as 2 by 3 by 2,
/// `[2, 1, 1]` is `[1, 2, 1]`, the grid's element 11.
#[test]
fn a_transpose_takes_any_order_of_axes() {
    let database = Database::default();
    let f64 = primitive(&database, Primitive::Float(Float::F64));
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let turned = Place::from(Local::new(1))
        .project(Projection::Reshape(vec![
            Local::new(3),
            Local::new(4),
            Local::new(5),
        ]))
        .project(Projection::Transpose(vec![1, 2, 0]));
    let element = turned.clone().project(Projection::Index(vec![
        Local::new(2),
        Local::new(6),
        Local::new(6),
    ]));
    let functions = [
        (
            "turned",
            body(&database, f64, Rvalue::Use(Operand::Copy(element)), None),
        ),
        (
            "first",
            body(&database, i64, Rvalue::Length(turned, 0), None),
        ),
    ];
    let text = super::module(&database, &functions);
    let executable = build("transpose-order", &text, ORDER_MAIN);
    assert_eq!(run(&executable, &[]), Ok("11 3\n".to_owned()));
}

/// `grid.T[k, j]` is `grid[j, k]`, and the transpose has the grid's lengths swapped;
/// `grid.reshape(n, m)[i, k]` is the grid's element `i * m + k` in row-major order; and a
/// failed `ReshapeSize` check calls the runtime's reshape panic with both sizes.
#[test]
fn transposes_and_reshapes_read_the_same_elements() {
    let database = Database::default();
    let f64 = primitive(&database, Primitive::Float(Float::F64));
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let transpose = Place::from(Local::new(1)).project(Projection::Transpose(vec![1, 0]));
    let reshape =
        Place::from(Local::new(1)).project(Projection::Reshape(vec![Local::new(2), Local::new(3)]));
    // `k` is local 6; `start`, local 2, is the index into the other dimension.
    let turned = transpose
        .clone()
        .project(Projection::Index(vec![Local::new(6), Local::new(2)]));
    let flat = reshape.project(Projection::Index(vec![Local::new(4), Local::new(6)]));
    let check = Check::ReshapeSize {
        size: Operand::Constant(mir::Constant::integer(i64, 12)),
        elements: Operand::Constant(mir::Constant::integer(i64, 10)),
    };
    let functions = [
        (
            "turned",
            body(&database, f64, Rvalue::Use(Operand::Copy(turned)), None),
        ),
        (
            "rows",
            body(&database, i64, Rvalue::Length(transpose, 0), None),
        ),
        (
            "flat",
            body(&database, f64, Rvalue::Use(Operand::Copy(flat)), None),
        ),
        (
            "fail",
            body(
                &database,
                f64,
                Rvalue::Use(Operand::Constant(mir::Constant::float(f64, 0.0))),
                Some(check),
            ),
        ),
    ];
    let text = super::module(&database, &functions);
    let executable = build("transposes", &text, TRANSPOSE_MAIN);
    assert_eq!(
        run(&executable, &[]),
        Err("21 3\n1 12\npanic: cannot reshape an array of size 12 into a shape of 10 elements\n  --> heat.byn:1:1\n".to_owned())
    );
}

/// A failed `UnpackLength` check calls the runtime's panic with the number of names and the
/// list's length.
#[test]
fn a_failed_unpack_check_names_both_counts() {
    let database = Database::default();
    let f64 = primitive(&database, Primitive::Float(Float::F64));
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let check = Check::UnpackLength {
        expected: 2,
        found: Operand::Constant(mir::Constant::integer(i64, 3)),
    };
    let zero = Rvalue::Use(Operand::Constant(mir::Constant::float(f64, 0.0)));
    let functions = [("fail", body(&database, f64, zero, Some(check)))];
    let text = super::module(&database, &functions);
    assert!(
        text.contains("call void @baryon_rt_panic_unpack(i32 2, i64 3, ptr "),
        "{text}"
    );
}

/// A failed `SteppedSliceLength` check calls the runtime's panic with both counts.
#[test]
fn a_failed_stepped_slice_check_names_both_counts() {
    let database = Database::default();
    let f64 = primitive(&database, Primitive::Float(Float::F64));
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let count = |value| Operand::Constant(mir::Constant::integer(i64, value));
    let check = Check::SteppedSliceLength {
        expected: count(2),
        found: count(3),
    };
    let zero = Rvalue::Use(Operand::Constant(mir::Constant::float(f64, 0.0)));
    let functions = [("fail", body(&database, f64, zero, Some(check)))];
    let text = super::module(&database, &functions);
    assert!(
        text.contains("call void @baryon_rt_panic_stepped_slice(i64 2, i64 3, ptr "),
        "{text}"
    );
}

/// A failed `ItemPresent` check calls the runtime's panic with the text of the value.
#[test]
fn a_failed_item_check_names_the_value() {
    let database = Database::default();
    let f64 = primitive(&database, Primitive::Float(Float::F64));
    let check = Check::ItemPresent {
        value: Operand::Constant(mir::Constant {
            ty: Type::new(&database, TypeKind::Str),
            value: mir::ConstantValue::Str("'Xe'".to_owned()),
        }),
    };
    let zero = Rvalue::Use(Operand::Constant(mir::Constant::float(f64, 0.0)));
    let functions = [("fail", body(&database, f64, zero, Some(check)))];
    let text = super::module(&database, &functions);
    assert!(
        text.contains("call void @baryon_rt_panic_item(ptr "),
        "{text}"
    );
    assert!(text.contains("c\"'Xe'\""), "{text}");
}

/// The C program that calls `kept`: it reshapes 4 rows of 3 into 2 rows of 6, and says whether the
/// new header holds the same memory.
const KEPT_MAIN: &str = r#"
    #include <stdio.h>
    typedef struct { double *data; long long lengths[2]; long long strides[2]; } Grid;
    void kept(Grid *, Grid *, long long, long long);

    int main(void) {
        double data[12];
        Grid grid = { data, { 4, 3 }, { 3, 1 } };
        Grid wide = { 0, { 0, 0 }, { 0, 0 } };
        kept(&grid, &wide, 2, 6);
        printf("%lld x %lld, strides %lld %lld, %s\n", wide.lengths[0], wide.lengths[1],
               wide.strides[0], wide.strides[1], wide.data == data ? "same memory" : "a copy");
        return 0;
    }
"#;

/// A `Reshaped` value holds the memory of the array it moves, with the new lengths and their
/// row-major strides, and allocates nothing.
#[test]
fn a_reshaped_array_keeps_its_memory() {
    let database = Database::default();
    let none = Type::new(&database, TypeKind::None);
    let i64 = primitive(&database, Primitive::Integer(Integer::I64));
    let grid = parameters(&database)[0].0;
    // def kept(grid: InOut[...], wide: InOut[...], n: i64, m: i64): wide = grid.reshape(n, m)
    let mut kept = Body::new(none, span());
    for (index, (ty, mode)) in [
        (grid, Mode::InOut),
        (grid, Mode::InOut),
        (i64, Mode::Borrow),
        (i64, Mode::Borrow),
    ]
    .into_iter()
    .enumerate()
    {
        kept.push_local(ty, parameter(&format!("p{index}"), mode), span());
    }
    let entry = kept.push_block(end(TerminatorKind::Return));
    kept.blocks[entry.index()].statements = vec![assign(
        Local::new(2),
        Rvalue::Reshaped(
            grid,
            vec![
                Operand::Move(Local::new(1).into()),
                Operand::Copy(Local::new(3).into()),
                Operand::Copy(Local::new(4).into()),
            ],
        ),
    )];
    assert_eq!(kept.validate(&database), Vec::new());
    let text = super::module(&database, &[("kept", kept)]);
    assert!(!text.contains("baryon_rt_allocate"), "{text}");
    let executable = build("reshaped", &text, KEPT_MAIN);
    assert_eq!(
        run(&executable, &[]).as_deref(),
        Ok("2 x 6, strides 6 1, same memory\n")
    );
}
