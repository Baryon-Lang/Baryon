//! The address of a first field, which is its struct's (roadmap 2.82).

use super::{Database, assign, build, end, module, parameter, primitive, run, span};
use mir::{Body, Operand, Place, Projection, Rvalue, TerminatorKind};
use types::{Integer, Mode, Primitive, Type, TypeKind};

/// `def moved(nested: InOut[tuple[tuple[tuple[i64, i64], i64], i64]])`: writes the second number of
/// the innermost tuple over the first.
fn moved(database: &Database) -> Body<'_> {
    let i64 = primitive(database, Primitive::Integer(Integer::I64));
    let pair = |first| Type::new(database, TypeKind::Tuple(vec![first, i64]));
    let mut body = Body::new(Type::new(database, TypeKind::None), span());
    let nested = body.push_local(
        pair(pair(pair(i64))),
        parameter("nested", Mode::InOut),
        span(),
    );
    let number = |position| Place {
        local: nested,
        projections: [0, 0, position].map(Projection::Field).to_vec(),
    };
    let block = body.push_block(end(TerminatorKind::Return));
    body.blocks[block.index()].statements =
        vec![assign(number(0), Rvalue::Use(Operand::Copy(number(1))))];
    body
}

/// A field that is the first at every depth is read and written at the address of the whole value,
/// however deep it is, and one that is not takes a step for its own depth alone.
#[test]
fn a_first_field_takes_no_step() {
    let database = Database::default();
    let text = module(&database, &[("moved", moved(&database))]);
    let start = text.find("bb0:").unwrap_or_default();
    let end = text.find("  ret void").unwrap_or_default();
    assert_eq!(
        &text[start..end],
        "\
bb0:
  %t0 = getelementptr inbounds { i64, i64 }, ptr %a1, i32 0, i32 1
  %t1 = load i64, ptr %t0
  store i64 %t1, ptr %a1
"
    );
    let main = r#"
        #include <stdio.h>
        #include <stdint.h>
        void moved(int64_t *);
        int main(void) {
            int64_t nested[4] = {1, 2, 3, 4};
            moved(nested);
            printf("%d %d %d %d\n", (int)nested[0], (int)nested[1], (int)nested[2], (int)nested[3]);
            return 0;
        }
    "#;
    let executable = build("moved", &text, main);
    assert_eq!(run(&executable, &[]).as_deref(), Ok("2 2 3 4\n"));
}
