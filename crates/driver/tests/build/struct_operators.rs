//! Operators and properties on user types (roadmap 3.34 and 3.34.2, decisions 0081, 0083 and
//! 0098),
//! built and run under Valgrind: `a + b`
//! calls the left operand's `__add__` or the right operand's `__radd__`, comparisons mirror,
//! `!=` falls back on `__eq__`, and `a += b` calls `__iadd__` or assigns `a + b`. The programs
//! are in `tests/fixtures/operators/`.

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name` and runs it, under Valgrind when `valgrind` is on
/// the search path, which must find no invalid access and no memory definitely lost. Returns
/// what the program printed.
///
/// # Errors
///
/// When writing the package or starting `baryon`, Valgrind or the program fails.
fn run(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let mut command = if there {
        let mut command = Command::new("valgrind");
        command.args([
            "--quiet",
            "--error-exitcode=99",
            "--leak-check=full",
            "--show-leak-kinds=definite",
            "--errors-for-leak-kinds=definite",
        ]);
        command.arg(&executable);
        command
    } else {
        Command::new(&executable)
    };
    let ran = command.output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// A polynomial that owns a list: `+`, `*` by a number on either side, unary `-`, `+=` through
/// `__iadd__` on a variable and a list element, `==` and the `!=` it gives, an operator whose
/// result is an `Array`, and both operands computed left to right.
#[test]
fn a_struct_that_owns_memory_answers_operators() {
    let printed = run(
        "operators-polynomial",
        include_str!("../fixtures/operators/polynomial.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        concat!(
            "[25.0, 50.0, 75.0]\n",
            "[37.0, 74.0, 105.0]\n",
            "False True False\n",
            "left\n",
            "right\n",
            "only\n",
            "[20.0, 40.0, 60.0] [20.0, 40.0, 60.0]\n",
            "[12. 21.]\n",
            "[4.0, 2.0] [6.0, 2.0]\n",
            "commutes\n",
        )
    );
}

/// Operator methods that raise, one defined twice for two operand types, an integer literal
/// taken by the `f64` definition, `+=` on a field with and without `__iadd__`, a comparison as
/// a loop's condition, and a generic `Copy` struct whose operators use its type parameter.
#[test]
fn operators_raise_and_pick_by_operand_type() {
    let printed = run(
        "operators-series",
        include_str!("../fixtures/operators/series.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        concat!(
            "[5.0, 7.0]\n",
            "[13.0, 18.0]\n",
            "caught\n",
            "[3.25, 4.5]\n",
            "caught again\n",
            "False True True 0\n",
            "4 6 -1.5 True False\n",
        )
    );
}

/// Reflected forms and their order: `1000 - a` calls `a.__rsub__(1000)` with the left operand
/// still computed first, `300 > a` calls `a.__lt__(300)`, `a >= b` calls `b.__le__(a)`, `!=`
/// calls `__ne__` when the class has one and `not __eq__` when it does not, unary `+` and `~`,
/// and a field of an operator's result, read and moved out.
#[test]
fn reflected_forms_mirror_and_keep_source_order() {
    let printed = run(
        "operators-reflected",
        include_str!("../fixtures/operators/reflected.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        concat!(
            "350 150 750\n",
            "cents 7\n",
            "money 5\n",
            "2\n",
            "True False True False True True False True\n",
            "False True True False False True\n",
            "1250 -250\n",
            "251 -98\n",
            "text x\n",
            "tag y\n",
            "tag p\n",
            "text q\n",
            "x!y pq!\n",
            "asked __eq__\n",
            "asked __ne__\n",
            "False True\n",
            "x!yz 4 x!yk\n",
            "['x!ya', 'bpq!']\n",
        )
    );
}

/// Comparison methods that give an array, a struct, a text or a list (roadmap 3.34.5, decision
/// 0081, point 3): printed, combined, reflected, kept, assigned again, in a comprehension, as an
/// index and as an argument, with everything they own dropped once, and one that raises.
#[test]
fn a_comparison_gives_what_its_method_gives() {
    let printed = run(
        "operators-comparison-results",
        include_str!("../fixtures/operators/comparison_results.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        include_str!("../fixtures/operators/comparison_results.txt")
    );
}

/// Operators, a chain, `+=` and `abs` on values of a type parameter, each through a trait that
/// lists the method (roadmap 3.34.1, decision 0081, point 7).
#[test]
fn operators_reach_a_type_parameter_through_its_trait() {
    let printed = run(
        "operators-trait-operators",
        include_str!("../fixtures/operators/trait_operators.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        include_str!("../fixtures/operators/trait_operators.txt")
    );
}

/// Chains of comparisons with a struct, `in` or `is` in them (roadmap 3.34.1): each operand
/// computed once, only when it is reached, and dropped once, in a loop's condition too.
#[test]
fn a_chain_computes_each_operand_once() {
    let printed = run(
        "operators-chains",
        include_str!("../fixtures/operators/chains.byn"),
    )
    .unwrap();
    assert_eq!(printed, include_str!("../fixtures/operators/chains.txt"));
}

/// Operator methods with `Owned` and `InOut` operands and with type parameters of their own
/// (roadmap 3.34.1, decision 0081, point 5), and two that raise.
#[test]
fn an_operator_takes_its_operand_over() {
    let printed = run(
        "operators-taken-operands",
        include_str!("../fixtures/operators/taken_operands.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        include_str!("../fixtures/operators/taken_operands.txt")
    );
}

/// `a += b` with no `__iadd__` at a computed index (roadmap 3.34.1): the index is computed once,
/// before the value, on a list, a list in a field and a dict.
#[test]
fn an_in_place_target_computes_its_index_once() {
    let printed = run(
        "operators-computed-targets",
        include_str!("../fixtures/operators/computed_targets.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        include_str!("../fixtures/operators/computed_targets.txt")
    );
}

/// In-place operators whose target holds calls run each call once and in Python's order, whose
/// output the expected text is (roadmap 1.9.2237, issue #3181): on a `defaultdict` and a class
/// with item methods, under a key cut out of a text that a call makes, and on an item of what a
/// call, a list display or a conditional gives.
#[test]
fn calls_in_an_in_place_target_run_once() {
    let printed = run(
        "operators-targets-once",
        include_str!("../fixtures/operators/targets_once.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        include_str!("../fixtures/operators/targets_once.txt")
    );
}

/// Properties (roadmap 3.34.2, decision 0083): read without parentheses on a `Copy` struct, a
/// struct that owns text and a list, and a generic struct; one property read from another, in
/// a method, through a field, on a list element and on a new struct; a property's value kept,
/// changed and looped over without touching the struct it came from.
#[test]
fn properties_are_computed_on_every_read() {
    let printed = run(
        "operators-properties",
        include_str!("../fixtures/operators/properties.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        concat!(
            "2460000.5 60000.0 2460001.5 60002.0\n",
            "Ada Lovelace Ada Lovelace 12 ['math!', 'engine!'] 2 2\n",
            "Ada Lovelace (2) True Ada Lovelace?\n",
            "math!\n",
            "engine!\n",
            "['math!', 'engine!', 'more'] ['math', 'engine']\n",
            "3 3.75 2 3.75\n",
            "f3 l3 60000.0 f4 l4 ['t5!']\n",
            "f2 l2 [1, 1]\n",
            "ok\n",
            "4980001.0 60000.0 Ada Lovelace\n",
        )
    );
}

/// A property of an embedded struct is read through the outer struct (roadmap 1.7.37, card
/// 202): two embeddings deep, through a borrowed struct and a changed one, and in a
/// comprehension, each read passing the embedded field as `self`.
#[test]
fn embedded_properties_are_read_through_the_outer_struct() {
    let printed = run(
        "operators-embedded-properties",
        include_str!("../fixtures/operators/embedded_properties.byn"),
    )
    .unwrap();
    assert_eq!(printed, "a-b 4.0\na-b-a-b 8.0 x\n['a-b-a-b', 'a-b-a-b']\n");
}

/// Overlapping operator definitions (roadmap 1.9.451): an operand of exactly a parameter's
/// type picks that definition whichever is written first, through `+`, its reflected form,
/// `*`, `+=`, `<` and its mirror, `==` and the `!=` it gives; a union, an optional or the
/// struct's type parameter that also holds the operand comes after it, as for a plain
/// overloaded method of a generic struct.
#[test]
fn overlapping_definitions_pick_the_exact_operand_type() {
    let printed = run(
        "operators-overlapping",
        include_str!("../fixtures/operators/overlapping.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        concat!(
            "A union reflected A reflected union\n",
            "6.0 600.0\n",
            "3.0\n",
            "True True False True\n",
            "A union\n",
            "f64 put f64\n",
            "9.0\n",
            "T f64 put T put f64\n",
        )
    );
}

/// A property or an operator of a struct in an assignment's target runs after the value, as in
/// Python and as a call written there does (roadmap 1.9.2102, issue #2096). Before, `xs[a.index]
/// = b.value` ran `a.index` first, which showed when the two print or panic.
#[test]
fn a_property_in_a_target_runs_after_the_value() {
    let program = "\
class Step(Struct):
    name: str
    at: int

    @property
    def index(self) -> int:
        print(\"index\", self.name)
        return self.at

    @property
    def text(self) -> str:
        print(\"text\", self.name)
        return self.name + \"!\"

    def __add__(self, other: int) -> int:
        print(\"add\", self.name)
        return self.at + other


def main():
    a = Step(\"a\", 1)
    b = Step(\"b\", 2)
    numbers = [0, 0, 0]
    numbers[a.index] = b.index
    numbers[a + 1] = b.index
    numbers[a.index] += b.index
    texts = [\"x\" + a.name, \"y\" + a.name]
    texts[a.index] = b.text
    named = {\"k\": \"v\" + a.name}
    named[a.text] = b.text
    grid = Array.zeros((3,), i64)
    grid[a.index] = b.index
    print(numbers, texts, named, grid[1])
";
    let expected = "\
index b
index a
index b
add a
index a
index b
text b
index a
text b
text a
index b
index a
[0, 4, 2] ['xa', 'b!'] {'k': 'va', 'a!': 'b!'} 2
";
    assert_eq!(run("operators-target-order", program).unwrap(), expected);
}

/// A target whose key or index reads a property or an operator of the value the statement moves,
/// after a check for `None` and without one: the key is read before the move frees the value.
/// The first fix of issue #2096 ran the value first and read the key from freed memory.
#[test]
fn a_key_is_read_before_its_value_moves() {
    let printed = run(
        "operators-moved-keys",
        include_str!("../fixtures/operators/moved_keys.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        include_str!("../fixtures/operators/moved_keys.txt")
    );
}

/// Raising properties (decision 0098, roadmap 1.7.42) read in an f-string, an argument, a display,
/// a comprehension, a loop, a condition, an `assert`, a `match`, an unpacking, a `prange` body,
/// through another property, an embedded struct and a generic struct: a read that fails goes to
/// the `except` that names its error, and everything the statement had built is dropped.
#[test]
fn a_property_that_raises_fails_as_a_call_does() {
    let printed = run(
        "operators-raising-properties",
        include_str!("../fixtures/operators/raising_properties.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        include_str!("../fixtures/operators/raising_properties.txt")
    );
}

/// The order properties run in (decision 0098): in `xs[a.idx] = b.val` the value's comes first,
/// as Python's, so its error is the one raised.
#[test]
fn properties_run_in_pythons_order() {
    let printed = run(
        "operators-property-order",
        include_str!("../fixtures/operators/property_order.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        include_str!("../fixtures/operators/property_order.txt")
    );
}

/// A raising property of the value a statement moves, read in its key or index: the key is read
/// first, and when it fails the value is dropped once, not moved (decision 0098).
#[test]
fn a_raising_key_is_read_before_its_value_moves() {
    let printed = run(
        "operators-raising-moved-keys",
        include_str!("../fixtures/operators/raising_moved_keys.byn"),
    )
    .unwrap();
    assert_eq!(
        printed,
        include_str!("../fixtures/operators/raising_moved_keys.txt")
    );
}
