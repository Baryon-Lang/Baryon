//! A `lambda` as the argument of a call, built and run (the decision 0026 amendment of
//! 2026-12-23, roadmap 1.7.95). Its own errors are in `tests/lambdas.rs`, and the ownership sweep
//! lends it values of every kind under Valgrind.

use super::examples::prints;

/// Lambdas that read the variables around them, as keys, in comprehensions and inside each other.
/// `CPython` prints the same lines for the same program.
#[test]
fn a_lambda_reads_the_variables_around_it() {
    prints(
        "lambda-reads",
        include_str!("../fixtures/lambdas/reads.byn"),
        "\
6.0
12.0
13.0
['fig', 'pear', 'banana']
['b', 'c', 'a']
['PEAR', 'FIG', 'BANANA']
[40, 30, 60]
[5.0, 10.0]
20.0
[('y', 1), ('z', 2), ('x', 3)]
[('y', 1), ('z', 2), ('x', 3)]
5.0
4.0
7.0
[6.0, 8.0]
[6, 12]
['four', 'fourfour']
banana b
(2, 1) -5
",
    )
    .unwrap();
}

/// Lambdas given to methods, generic functions, `brentq` and `quad`, to parameters written
/// `InOut` and `Owned`, and to functions that can fail, which the error passes through.
#[test]
fn a_lambda_is_given_to_functions_of_every_kind() {
    prints(
        "lambda-given",
        include_str!("../fixtures/lambdas/given.byn"),
        "\
[15, 16]
[5, 8]
[2, 3]
bad 5
[1, 1, 2]
head tail
same
[0, 0, 7]
[0, 7]
[3, 5]
[2, 3]
[7]
1.414214
1.0
[1, 2, 3]
[1, 2, 0] [3, 1, 2]
[1, 0]
bad key 3
",
    )
    .unwrap();
}

/// Lambdas that read a variable holding a function: a parameter, a local, a lambda the function was
/// given, two of one signature, and one that can fail. `CPython` prints the same lines for the same
/// program.
#[test]
fn a_lambda_reads_a_variable_that_holds_a_function() {
    prints(
        "lambda-functions",
        include_str!("../fixtures/lambdas/functions.byn"),
        "\
[-1, -4, -9]
[-1, -8, -27]
[-11, -12, -13]
172.0
608.5
673.0
[11, 14]
[-2, -9, -28]
[8, 7, 6]
7.0
caught too big
5.0 0.0
['ca', 'ab', 'bc']
['ab', 'bc', 'ca']
['ca', 'ab', 'bc']
",
    )
    .unwrap();
}

/// What a lambda reads stays its owner's: a value with a `__del__` is destroyed once, at the end
/// of `main`, and a list read by one call is changed by the next statement.
#[test]
fn a_lambda_borrows_what_it_reads_for_the_call() {
    prints(
        "lambda-lent",
        include_str!("../fixtures/lambdas/lent.byn"),
        "\
[5]
30 12
[1.5 2.5 1.5 2.5]
20
1
1
2.5 3
caught hey!
-1
2
a [2]
b [4]
[10]
[3000.]
[1, 2]
[1, 0]
[1]
[3]
[[7], [9]]
[8] [-8]
10
[1. 2.]
[[3], [1, 2]]
[25]
[2]
del 9
del 4
",
    )
    .unwrap();
}

/// A lambda chooses between overloads that take functions of as many values by what it gives: an
/// `int`, an `f64` or a `str` (the decision 0026 amendment of 2026-12-24, roadmap 1.7.119).
#[test]
fn a_lambda_chooses_an_overload_by_what_it_gives() {
    prints(
        "lambda-overloads",
        include_str!("../fixtures/lambdas/overloads.byn"),
        "\
[20, 40, 60]
[1.5, 3.0, 4.5]
[0.5, 1.0, 1.5]
1,2,3,
[0.5, 1.0, 1.5]
",
    )
    .unwrap();
}
