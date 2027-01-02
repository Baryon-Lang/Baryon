//! Arrays: a new array's header, its lengths, reading and writing elements, and freeing it.

use super::{Database, assign, build, end, parameter, primitive, run, span};
use mir::{Body, Local, Operand, Place, Projection, Rvalue, StatementKind, TerminatorKind};
use types::{Float, Integer, Mode, Primitive, Type, TypeKind};

/// The types the tests use: `i64`, `f64`, `Array[f64, 2]` and `None`.
struct Types<'db> {
    /// `i64`.
    i64: Type<'db>,
    /// `f64`.
    f64: Type<'db>,
    /// `Array[f64, 2]`.
    grid: Type<'db>,
    /// `None`.
    none: Type<'db>,
}

impl<'db> Types<'db> {
    /// The types, interned in `database`.
    fn new(database: &'db Database) -> Self {
        let f64 = primitive(database, Primitive::Float(Float::F64));
        Self {
            i64: primitive(database, Primitive::Integer(Integer::I64)),
            f64,
            grid: Type::new(
                database,
                TypeKind::Array {
                    element: f64,
                    rank: 2,
                },
            ),
            none: Type::new(database, TypeKind::None),
        }
    }
}

/// A body returning `returns` whose parameters are `parameters`, each a type and mode, and
/// whose one block runs `statements` then returns.
fn body<'db>(
    returns: Type<'db>,
    parameters: &[(Type<'db>, Mode)],
    statements: Vec<mir::Statement<'db>>,
) -> Body<'db> {
    let mut body = Body::new(returns, span());
    for (index, &(ty, mode)) in parameters.iter().enumerate() {
        body.push_local(ty, parameter(&format!("p{index}"), mode), span());
    }
    let block = body.push_block(end(TerminatorKind::Return));
    body.blocks[block.index()].statements = statements;
    body
}

/// `grid[i, j]`, where `grid`, `i` and `j` are the first three parameters.
fn element() -> Place {
    Place::from(Local::new(1)).project(Projection::Index(vec![Local::new(2), Local::new(3)]))
}

/// The functions of the test module.
fn functions<'db>(types: &Types<'db>) -> Vec<(&'static str, Body<'db>)> {
    let Types {
        i64,
        f64,
        grid,
        none,
    } = *types;
    let length = |dimension| {
        body(
            i64,
            &[(grid, Mode::Borrow)],
            vec![assign(
                Local::RETURN,
                Rvalue::Length(Local::new(1).into(), dimension),
            )],
        )
    };
    vec![
        // def make(grid: InOut[Array[f64, 2]], n: i64, m: i64): grid = Array[f64, 2](n, m)
        (
            "make",
            body(
                none,
                &[
                    (grid, Mode::InOut),
                    (i64, Mode::Borrow),
                    (i64, Mode::Borrow),
                ],
                vec![assign(
                    Local::new(1),
                    Rvalue::NewArray(
                        grid,
                        vec![
                            Operand::Copy(Local::new(2).into()),
                            Operand::Copy(Local::new(3).into()),
                        ],
                    ),
                )],
            ),
        ),
        ("rows", length(0)),
        ("columns", length(1)),
        // def get(grid: Array[f64, 2], i: i64, j: i64) -> f64: return grid[i, j]
        (
            "get",
            body(
                f64,
                &[
                    (grid, Mode::Borrow),
                    (i64, Mode::Borrow),
                    (i64, Mode::Borrow),
                ],
                vec![assign(Local::RETURN, Rvalue::Use(Operand::Copy(element())))],
            ),
        ),
        // def set(grid: InOut[Array[f64, 2]], i: i64, j: i64, x: f64): grid[i, j] = x
        (
            "set",
            body(
                none,
                &[
                    (grid, Mode::InOut),
                    (i64, Mode::Borrow),
                    (i64, Mode::Borrow),
                    (f64, Mode::Borrow),
                ],
                vec![assign(
                    element(),
                    Rvalue::Use(Operand::Copy(Local::new(4).into())),
                )],
            ),
        ),
        // Drops the array its caller passes, as the end of its owner's scope does.
        (
            "release",
            body(
                none,
                &[(grid, Mode::InOut)],
                vec![mir::Statement {
                    kind: StatementKind::Drop(Local::new(1).into()),
                    span: span(),
                }],
            ),
        ),
    ]
}

/// The C program: makes an `n` by `m` grid, prints its lengths and strides, writes and reads
/// one element, and frees it.
const MAIN: &str = r#"
    #include <stdio.h>
    #include <stdint.h>
    #include <stdlib.h>
    typedef struct { double *data; int64_t length[2], stride[2]; } Grid;
    void make(Grid *, int64_t, int64_t);
    int64_t rows(const Grid *);
    int64_t columns(const Grid *);
    double get(const Grid *, int64_t, int64_t);
    void set(Grid *, int64_t, int64_t, double);
    void release(Grid *);
    int main(int count, char **arguments) {
        (void)count;
        Grid grid;
        make(&grid, strtoll(arguments[1], NULL, 10), strtoll(arguments[2], NULL, 10));
        printf("%lld x %lld, strides %lld %lld\n", (long long)rows(&grid),
               (long long)columns(&grid), (long long)grid.stride[0], (long long)grid.stride[1]);
        set(&grid, 2, 3, 7.5);
        printf("%g %g\n", get(&grid, 2, 3), grid.data[2 * grid.stride[0] + 3]);
        release(&grid);
        return 0;
    }
"#;

/// A new array is row-major, its elements are where its strides say, and dropping it frees
/// the size it was allocated with.
#[test]
fn arrays_are_made_indexed_and_freed() {
    let database = Database::default();
    let types = Types::new(&database);
    let text = super::module(&database, &functions(&types));
    let executable = build("arrays", &text, MAIN);
    assert_eq!(
        run(&executable, &["3", "4"]).as_deref(),
        Ok("3 x 4, strides 4 1\n7.5 7.5\nfreed 96 bytes aligned to 8\n")
    );
}

/// A shape whose element count does not fit in an `i64` panics before allocating.
#[test]
fn shapes_too_large_for_memory_panic() {
    let database = Database::default();
    let types = Types::new(&database);
    let text = super::module(&database, &functions(&types));
    let executable = build("huge", &text, MAIN);
    assert_eq!(
        run(&executable, &["4294967296", "4294967296"]),
        Err(
            "panic: the array's shape has too many elements for memory\n  --> heat.byn:1:1\n"
                .to_owned()
        )
    );
}

/// `grid[i, j]` loads the data pointer and the strides from the header and adds the scaled
/// indices.
#[test]
fn element_addresses_use_the_strides() {
    let database = Database::default();
    let types = Types::new(&database);
    let get = functions(&types).swap_remove(3);
    let text = super::module(&database, &[get]);
    assert_eq!(
        text,
        "\
define double @get(ptr noalias nocapture readonly align 8 dereferenceable(40) %a1, i64 %a2, i64 %a3) {
start:
  br label %bb0
bb0:
  %t0 = load ptr, ptr %a1
  %t1 = getelementptr inbounds { ptr, [2 x i64], [2 x i64] }, ptr %a1, i32 0, i32 2, i32 0
  %t2 = load i64, ptr %t1
  %t3 = mul i64 %a2, %t2
  %t4 = getelementptr inbounds { ptr, [2 x i64], [2 x i64] }, ptr %a1, i32 0, i32 2, i32 1
  %t5 = load i64, ptr %t4
  %t6 = mul i64 %a3, %t5
  %t7 = add i64 %t3, %t6
  %t8 = getelementptr inbounds double, ptr %t0, i64 %t7
  %t9 = load double, ptr %t8
  ret double %t9
}
"
    );
}

/// A `Fixed` array of more than 256 numbers is stored one number at a time and returned through a
/// pointer: a value of the whole array for each number, or one returned in registers, took
/// `clang` minutes (issue #2708).
#[test]
fn a_long_fixed_array_stays_in_memory() {
    let database = Database::default();
    let types = Types::new(&database);
    let long = Type::new(
        &database,
        TypeKind::Fixed {
            element: types.f64,
            shape: types::Shape::new(vec![257]).unwrap(),
        },
    );
    let mut filled = body(long, &[(types.f64, Mode::Borrow)], Vec::new());
    let value = Operand::Copy(Place::from(Local::new(1)));
    filled.blocks[0].statements = vec![assign(
        Local::RETURN,
        Rvalue::Aggregate(long, vec![value; 257]),
    )];
    let text = super::module(&database, &[("filled", filled)]);
    assert!(text.contains("define void @filled(ptr noalias"), "{text}");
    assert_eq!(text.matches("store double %a1, ptr ").count(), 257);
    assert!(text.contains(", i64 2056, i1 false)"), "{text}");
    assert!(!text.contains("insertvalue"), "{text}");
    assert!(!text.contains("load [257 x double]"), "{text}");
}

/// A tuple of more than 16 numbers is passed on as memory: loaded and stored as one value, a debug
/// build moved it number by number. One of 16 stays a value.
#[test]
fn a_tuple_of_many_parts_stays_in_memory() {
    let database = Database::default();
    let types = Types::new(&database);
    for (parts, in_memory) in [(17, true), (16, false)] {
        let many = Type::new(&database, TypeKind::Tuple(vec![types.f64; parts]));
        let mut filled = body(many, &[(types.f64, Mode::Borrow)], Vec::new());
        let value = Operand::Copy(Place::from(Local::new(1)));
        filled.blocks[0].statements = vec![assign(
            Local::RETURN,
            Rvalue::Aggregate(many, vec![value; parts]),
        )];
        let text = super::module(&database, &[("filled", filled)]);
        let returned = text.contains("define void @filled(ptr noalias");
        assert_eq!(returned, in_memory, "{text}");
        assert_eq!(text.contains("insertvalue"), !in_memory, "{text}");
    }
}

/// `def corner(i: i64, j: i64) -> f64: m = Mat2(1.0, 2.0, 3.0, 4.0); return m[i, j]`: a `Fixed`
/// array is nested LLVM arrays, built element by element in row-major order and indexed in
/// place with one `getelementptr`.
#[test]
fn fixed_arrays_are_nested_arrays() {
    let database = Database::default();
    let types = Types::new(&database);
    let matrix = Type::new(
        &database,
        TypeKind::Fixed {
            element: types.f64,
            shape: types::Shape::new(vec![2, 2]).unwrap(),
        },
    );
    let mut corner = body(
        types.f64,
        &[(types.i64, Mode::Borrow), (types.i64, Mode::Borrow)],
        Vec::new(),
    );
    let m = corner.push_local(matrix, mir::LocalKind::Temporary, span());
    let element = |value: f64| Operand::Constant(mir::Constant::float(types.f64, value));
    corner.blocks[0].statements = vec![
        assign(
            m,
            Rvalue::Aggregate(
                matrix,
                vec![element(1.0), element(2.0), element(3.0), element(4.0)],
            ),
        ),
        assign(
            Local::RETURN,
            Rvalue::Use(Operand::Copy(
                Place::from(m).project(Projection::Index(vec![Local::new(1), Local::new(2)])),
            )),
        ),
    ];
    let text = super::module(&database, &[("corner", corner)]);
    let main = r#"
        #include <stdio.h>
        #include <stdint.h>
        double corner(int64_t, int64_t);
        int main(void) {
            printf("%g %g %g %g\n", corner(0, 0), corner(0, 1), corner(1, 0), corner(1, 1));
            return 0;
        }
    "#;
    assert!(
        text.contains("insertvalue [2 x [2 x double]] %t1, double 0x4008000000000000, 1, 0"),
        "{text}"
    );
    let executable = build("fixed", &text, main);
    assert_eq!(run(&executable, &[]).as_deref(), Ok("1 2 3 4\n"));
}

/// `def nest(): rows = [[1, 2], [3]]` then `rows` dropped: dropping a list whose elements own
/// memory frees each element's buffer, in order, before its own, so a list of lists, strings
/// or arrays leaks nothing.
#[test]
fn dropping_a_list_drops_its_elements() {
    let database = Database::default();
    let types = Types::new(&database);
    let row = Type::new(&database, TypeKind::List(types.i64));
    let rows = Type::new(&database, TypeKind::List(row));
    let mut nest = body(types.none, &[], Vec::new());
    let first = nest.push_local(row, mir::LocalKind::Temporary, span());
    let second = nest.push_local(row, mir::LocalKind::Temporary, span());
    let outer = nest.push_local(rows, mir::LocalKind::Temporary, span());
    let number = |value: i128| Operand::Constant(mir::Constant::integer(types.i64, value));
    nest.blocks[0].statements = vec![
        assign(first, Rvalue::Aggregate(row, vec![number(1), number(2)])),
        assign(second, Rvalue::Aggregate(row, vec![number(3)])),
        assign(
            outer,
            Rvalue::Aggregate(
                rows,
                vec![Operand::Move(first.into()), Operand::Move(second.into())],
            ),
        ),
        mir::Statement {
            kind: StatementKind::Drop(outer.into()),
            span: span(),
        },
    ];
    let text = super::module(&database, &[("nest", nest)]);
    let main = r"
        void nest(void);
        int main(void) {
            nest();
            return 0;
        }
    ";
    let executable = build("nested-lists", &text, main);
    assert_eq!(
        run(&executable, &[]).as_deref(),
        Ok(
            "freed 16 bytes aligned to 8\nfreed 8 bytes aligned to 8\nfreed 48 bytes aligned to 8\n"
        )
    );
}

/// `def many(): a = ([1], ..., [8]); b = ([1], ..., [8])` then both dropped: a tuple of eight
/// lists is dropped by one function, written once and called for each, which frees every list in
/// order. A tuple of seven is dropped in place.
#[test]
fn a_value_that_owns_much_is_dropped_by_a_call() {
    let database = Database::default();
    let types = Types::new(&database);
    let row = Type::new(&database, TypeKind::List(types.i64));
    for (count, calls) in [(7, 0), (8, 2)] {
        let whole = Type::new(&database, TypeKind::Tuple(vec![row; count]));
        let mut many = body(types.none, &[], Vec::new());
        for _ in 0..2 {
            let mut parts = Vec::new();
            for length in 1..=count {
                let part = many.push_local(row, mir::LocalKind::Temporary, span());
                let one = Operand::Constant(mir::Constant::integer(types.i64, 1));
                let elements = Rvalue::Aggregate(row, vec![one; length]);
                many.blocks[0].statements.push(assign(part, elements));
                parts.push(Operand::Move(part.into()));
            }
            let value = many.push_local(whole, mir::LocalKind::Temporary, span());
            many.blocks[0].statements.extend([
                assign(value, Rvalue::Aggregate(whole, parts)),
                mir::Statement {
                    kind: StatementKind::Drop(value.into()),
                    span: span(),
                },
            ]);
        }
        let text = super::module(&database, &[("many", many)]);
        assert_eq!(text.matches("call void @many.drop.0(").count(), calls);
        let main = "void many(void); int main(void) { many(); return 0; }";
        let executable = build(&format!("owns-{count}"), &text, main);
        let freed: Vec<String> = (1..=count)
            .map(|length| format!("freed {} bytes aligned to 8\n", 8 * length))
            .collect();
        let twice = freed.concat().repeat(2);
        assert_eq!(run(&executable, &[]).as_deref(), Ok(&*twice));
    }
}

/// A body returning an `i64` that builds the list `elements` of `i64`s, pops it into the
/// return value, then drops the list.
fn popped<'db>(types: &Types<'db>, list: Type<'db>, elements: &[i128]) -> Body<'db> {
    let mut body = Body::new(types.i64, span());
    let xs = body.push_local(list, mir::LocalKind::Temporary, span());
    let number = |value: i128| Operand::Constant(mir::Constant::integer(types.i64, value));
    let first = body.push_block(end(TerminatorKind::Call {
        callee: mir::Callee::Builtin(mir::Builtin::Pop),
        arguments: vec![mir::Argument::InOut(xs.into())],
        destination: Local::RETURN.into(),
        target: mir::BlockId::new(1),
        error: None,
    }));
    body.blocks[first.index()].statements = vec![assign(
        xs,
        Rvalue::Aggregate(list, elements.iter().copied().map(number).collect()),
    )];
    let end_block = body.push_block(end(TerminatorKind::Return));
    body.blocks[end_block.index()].statements = vec![mir::Statement {
        kind: StatementKind::Drop(xs.into()),
        span: span(),
    }];
    body
}

/// `xs = [7, 9]; return xs.pop()` returns 9 and keeps the buffer of two, which the drop then
/// frees; popping an empty list panics with Python's message.
#[test]
fn pop_moves_out_the_last_element() {
    let database = Database::default();
    let types = Types::new(&database);
    let list = Type::new(&database, TypeKind::List(types.i64));
    let functions = [
        ("last", popped(&types, list, &[7, 9])),
        ("empty", popped(&types, list, &[])),
    ];
    let text = super::module(&database, &functions);
    let main = r#"
        #include <stdio.h>
        long long last(void);
        long long empty(void);
        int main(int argc, char **argv) {
            (void)argv;
            printf("%lld\n", argc > 1 ? empty() : last());
            return 0;
        }
    "#;
    let executable = build("list-pop", &text, main);
    assert_eq!(
        run(&executable, &[]).as_deref(),
        Ok("freed 16 bytes aligned to 8\n9\n")
    );
    assert_eq!(
        run(&executable, &["empty"]),
        Err("panic: pop from empty list\n  --> heat.byn:1:1\n".to_owned())
    );
}

/// `stride(grid, 1)` loads the second stride from the header's third part.
#[test]
fn a_stride_is_read_from_the_header() {
    let database = Database::default();
    let types = Types::new(&database);
    let stride = body(
        types.i64,
        &[(types.grid, Mode::Borrow)],
        vec![assign(
            Local::RETURN,
            Rvalue::Stride(Local::new(1).into(), 1),
        )],
    );
    let text = super::module(&database, &[("stride", stride)]);
    assert_eq!(
        text,
        "\
define i64 @stride(ptr noalias nocapture readonly align 8 dereferenceable(40) %a1) {
start:
  br label %bb0
bb0:
  %t0 = getelementptr inbounds { ptr, [2 x i64], [2 x i64] }, ptr %a1, i32 0, i32 2, i32 1
  %t1 = load i64, ptr %t0
  ret i64 %t1
}
"
    );
}

/// `grid[i, j]` in a block where `Body::unit_strides` marks `grid` (roadmap 3.3.1): the last
/// index is added as it is, with no stride loaded or multiplied; the first still is.
#[test]
fn a_unit_stride_mark_leaves_out_the_last_multiplication() {
    let database = Database::default();
    let types = Types::new(&database);
    let mut get = functions(&types).swap_remove(3);
    get.1
        .unit_strides
        .push((mir::BlockId::new(0), Local::new(1).into()));
    let text = super::module(&database, &[get]);
    assert_eq!(
        text,
        "\
define double @get(ptr noalias nocapture readonly align 8 dereferenceable(40) %a1, i64 %a2, i64 %a3) {
start:
  br label %bb0
bb0:
  %t0 = load ptr, ptr %a1
  %t1 = getelementptr inbounds { ptr, [2 x i64], [2 x i64] }, ptr %a1, i32 0, i32 2, i32 0
  %t2 = load i64, ptr %t1
  %t3 = mul i64 %a2, %t2
  %t4 = add i64 %t3, %a3
  %t5 = getelementptr inbounds double, ptr %t0, i64 %t4
  %t6 = load double, ptr %t5
  ret double %t6
}
"
    );
}

/// A `ZeroedArray` has the header of any new array and memory the runtime zeroed: the compiled
/// code writes no element, and `get` reads 0 from one that nothing wrote.
#[test]
fn a_zeroed_array_is_zeros_that_nothing_writes() {
    let database = Database::default();
    let types = Types::new(&database);
    let mut functions = functions(&types);
    let StatementKind::Assign(_, value) = &mut functions[0].1.blocks[0].statements[0].kind else {
        panic!("`make` assigns its new array");
    };
    let Rvalue::NewArray(ty, lengths) = value.clone() else {
        panic!("`make` makes a new array");
    };
    *value = Rvalue::ZeroedArray(ty, lengths);
    let text = super::module(&database, &functions);
    assert!(
        text.contains("call ptr @baryon_rt_allocate_zeroed_array(i64"),
        "{text}"
    );
    let main = MAIN.replace("set(&grid, 2, 3, 7.5);", "");
    let executable = build("zeroed", &text, &main);
    assert_eq!(
        run(&executable, &["3", "4"]).as_deref(),
        Ok("3 x 4, strides 4 1\n0 0\nfreed 96 bytes aligned to 8\n")
    );
}
