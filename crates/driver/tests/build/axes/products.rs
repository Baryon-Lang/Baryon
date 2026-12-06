//! `a.prod()` and `a.prod(axis=k)` (roadmap 1.14.21), built and run: whole, along an axis and a
//! tuple of them, with `keepdims`, of floats, integers, `bool`s, empty arrays and a `Fixed`
//! array, each prints what `NumPy` 2.5.3 prints for the same program, and an integer product
//! that overflows panics.

use super::run;

/// Float products of 20 elements printed in full, so a different order of the multiplications
/// would show; products of a strided view and of an expression; and every other kind of array.
#[test]
fn products_print_what_numpy_prints() {
    let program = "\
Mat = Fixed[f64, (2, 3)]


def main():
    a = Array.zeros((3, 20))
    for i in range(3):
        for j in range(20):
            a[i, j] = 1.0 / (i + j + 1.0) + 0.9
    print(a.prod())
    p = a.prod(axis=1)
    for i in range(3):
        print(p[i])
    q = a.prod(axis=0)
    print(q[0], q[7], q[19])
    c = Array.zeros((4, 3, 5))
    for i in range(4):
        for j in range(3):
            for k in range(5):
                c[i, j, k] = 0.9 + 0.01 * i + 0.03 * j - 0.07 * k
    r = c.prod(axis=(2, 0))
    for j in range(3):
        print(r[j])
    print(c.prod(axis=(0, 1)).shape, c.prod(axis=(1, 2), keepdims=True).shape)
    print(a.prod(axis=-1, keepdims=True).shape)
    print(a.prod(axis=0, keepdims=True).shape)
    print(a.prod(keepdims=True))
    print(a[::-1, ::2].prod(axis=1))
    print((a * 2.0).prod(axis=0)[3])
    n = Array([[1, 2], [3, 4], [5, 6]])
    print(n.prod(), n.prod(axis=0), n.prod(axis=1))
    t = Array([[[1, 2], [3, 4]], [[5, 6], [7, 8]]])
    print(t.prod(axis=1))
    print((n > 1).prod(), (n > 1).prod(axis=1))
    print(Array.zeros(0).prod(), Array.zeros((2, 0)).prod(axis=1))
    m = Mat((1.5, -2.0, 0.25), (4.0, 0.5, -1.0))
    print(m.prod(), m.prod(axis=0), m.prod(axis=1))
";
    let (code, stdout, report) = run("axes-products", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(
        stdout,
        "\
6.679427690199729
3.413150387587809
1.7022980629823907
1.1496038866894065
3.2806666666666664 1.0363888888888888 0.8511341991341992
0.0051667683429598476
0.011181532229796693
0.023503400745375356
(5,) (4, 1, 1)
(3, 1)
(1, 20)
[[6.67942769]]
[1.15868456 1.46916436 2.32319166]
10.794666666666666
720 [15 48] [ 2 12 30]
[[ 3  8]
 [35 48]]
0 [0 1 1]
1.0 [1. 1.]
1.5 [ 6.   -1.   -0.25] [-0.75 -2.  ]
"
    );
}

/// An integer product past `i64`'s range panics, as `*` does, where `NumPy` wraps to 0.
#[test]
fn an_integer_product_that_overflows_panics() {
    let program = "\
def main():
    n = Array([4294967296, 4294967296, 3])
    print(n.prod())
";
    let (code, stdout, report) = run("axes-product-overflow", program).unwrap();
    assert_eq!((code, stdout.as_str()), (Some(101), ""));
    assert_eq!(
        report,
        "panic: integer overflow in `*`\n  --> main.byn:3:11\n"
    );
}
