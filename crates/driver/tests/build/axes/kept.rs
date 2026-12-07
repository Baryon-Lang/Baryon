//! `keepdims=True` on array reductions (roadmap 1.14.19), built and run: `sum`, `min`, `max`,
//! `mean`, `var` and `std` print what `NumPy` 2.5 prints for the same program, bit for bit.

use super::run;

/// A program that calls every reduction with `keepdims`.
const PROGRAM: &str = "\
def main():
    a = Array.zeros((3, 20))
    for i in range(3):
        for j in range(20):
            a[i, j] = 1.0 / (i + j + 1.0) + 0.1 * j
    c = Array.zeros((4, 3, 5))
    for i in range(4):
        for j in range(3):
            for k in range(5):
                c[i, j, k] = 0.1 * i + 0.3 * j - 0.7 * k
    n = Array.zeros((2, 3), dtype=i64)
    for i in range(2):
        for j in range(3):
            n[i, j] = i * 10 + j
    v = Array([3.0, -1.0, 2.0, 0.1])
    s = a.sum(axis=1, keepdims=True)
    print(s.shape)
    print(s)
    print(a.sum(axis=0, keepdims=True))
    print(a.sum(0, keepdims=True).shape)
    print(a.sum(keepdims=True, axis=-1))
    print(a.sum(keepdims=True))
    print(a.sum(keepdims=True).shape)
    print(a.sum(axis=1, keepdims=False))
    print(a.sum(keepdims=False))
    print(a.min(axis=0, keepdims=True))
    print(a.max(axis=1, keepdims=True))
    print(a.min(keepdims=True))
    print(a.max(keepdims=True))
    print(a.mean(axis=0, keepdims=True))
    print(a.mean(axis=1, keepdims=True))
    print(a.mean(keepdims=True))
    print(a.var(axis=1, keepdims=True))
    print(a.var(axis=0, ddof=1, keepdims=True))
    print(a.std(axis=1, keepdims=True, ddof=1))
    print(a.var(keepdims=True))
    print(a.std(keepdims=True, ddof=1))
    print(a.std(keepdims=True).shape)
    kc = c.sum(axis=1, keepdims=True)
    print(kc.shape)
    print(kc)
    print(c.sum(axis=0, keepdims=True).shape)
    print(c.sum(axis=2, keepdims=True).shape)
    print(c.max(axis=-1, keepdims=True))
    print(c.mean(axis=0, keepdims=True))
    print(c.std(axis=2, keepdims=True))
    print(c.sum(keepdims=True))
    print(c.min(keepdims=True).shape)
    print(n.sum(axis=0, keepdims=True))
    print(n.sum(keepdims=True))
    print(n.max(axis=1, keepdims=True))
    print(n.min(keepdims=True))
    print(n.mean(keepdims=True))
    print((n > 2).sum(axis=1, keepdims=True))
    print((n > 2).sum(keepdims=True))
    print(v.sum(axis=0, keepdims=True))
    print(v.sum(keepdims=True))
    print(v.max(keepdims=True).shape)
    print(v.mean(axis=0, keepdims=True))
    print(v.std(keepdims=True))
    print(v.var(axis=-1, keepdims=True, ddof=1))
    print(((a - a.mean(axis=0, keepdims=True)) / a.std(axis=0, keepdims=True)).sum(axis=0))
    print((c - c.min(axis=1, keepdims=True)).max())
    print((a * a).sum(axis=0, keepdims=True))
    print((a / a.sum(axis=1, keepdims=True)).sum(axis=1))
    for i in range(3):
        print(s[i, 0], a.mean(axis=1, keepdims=True)[i, 0], a.var(axis=1, keepdims=True)[i, 0])
    w = a.std(axis=0, keepdims=True, ddof=1)
    for j in range(0, 20, 7):
        print(w[0, j], a.sum(axis=0, keepdims=True)[0, j])
    print(a.sum(keepdims=True)[0, 0], a.std(keepdims=True)[0, 0], c.mean(keepdims=True)[0, 0, 0])
";

/// What `NumPy` 2.5 prints for [`PROGRAM`] written with `numpy`.
const PRINTED: &str = "\
(3, 1)
[[22.59773966]
 [21.6453587 ]
 [21.19081325]]
[[1.83333333 1.38333333 1.38333333 1.51666667 1.70952381 1.93452381
  2.17896825 2.43611111 2.7020202  2.97424242 3.2511655  3.53168498
  3.81501832 4.10059524 4.3879902  4.67687908 4.96701066 5.25818713
  5.55025063 5.84307359]]
(1, 20)
[[22.59773966]
 [21.6453587 ]
 [21.19081325]]
[[65.43391161]]
(1, 1)
[22.59773966 21.6453587  21.19081325]
65.4339116121237
[[0.33333333 0.35       0.4        0.46666667 0.54285714 0.625
  0.71111111 0.8        0.89090909 0.98333333 1.07692308 1.17142857
  1.26666667 1.3625     1.45882353 1.55555556 1.65263158 1.75
  1.84761905 1.94545455]]
[[1.95      ]
 [1.94761905]
 [1.94545455]]
[[0.33333333]]
[[1.95]]
[[0.61111111 0.46111111 0.46111111 0.50555556 0.56984127 0.64484127
  0.72632275 0.81203704 0.9006734  0.99141414 1.08372183 1.17722833
  1.27167277 1.36686508 1.4626634  1.55895969 1.65567022 1.75272904
  1.85008354 1.9476912 ]]
[[1.12988698]
 [1.08226794]
 [1.05954066]]
[[1.09056519]]
[[0.20218617]
 [0.24071048]
 [0.26417403]]
[[1.20370370e-01 1.62037037e-02 4.53703704e-03 1.75925926e-03
  8.23885110e-04 4.36980348e-04 2.53264886e-04 1.56893004e-04
  1.02370506e-04 6.96357515e-05 4.90153462e-05 3.55007223e-05
  2.63432132e-05 1.99593726e-05 1.53987248e-05 1.20702330e-05
  9.59492381e-06 7.72317408e-06 6.28660205e-06 5.16919348e-06]]
[[0.46133236]
 [0.50336811]
 [0.52733095]]
[[0.23654942]]
[[0.49046787]]
(1, 1)
(4, 1, 5)
[[[ 0.9 -1.2 -3.3 -5.4 -7.5]]

 [[ 1.2 -0.9 -3.  -5.1 -7.2]]

 [[ 1.5 -0.6 -2.7 -4.8 -6.9]]

 [[ 1.8 -0.3 -2.4 -4.5 -6.6]]]
(1, 3, 5)
(4, 3, 1)
[[[0. ]
  [0.3]
  [0.6]]

 [[0.1]
  [0.4]
  [0.7]]

 [[0.2]
  [0.5]
  [0.8]]

 [[0.3]
  [0.6]
  [0.9]]]
[[[ 0.15 -0.55 -1.25 -1.95 -2.65]
  [ 0.45 -0.25 -0.95 -1.65 -2.35]
  [ 0.75  0.05 -0.65 -1.35 -2.05]]]
[[[0.98994949]
  [0.98994949]
  [0.98994949]]

 [[0.98994949]
  [0.98994949]
  [0.98994949]]

 [[0.98994949]
  [0.98994949]
  [0.98994949]]

 [[0.98994949]
  [0.98994949]
  [0.98994949]]]
[[[-57.]]]
(1, 1, 1)
[[10 12 14]]
[[36]]
[[ 2]
 [12]]
[[0]]
[[6.]]
[[0]
 [3]]
[[3]]
[4.1]
[4.1]
(1,)
[1.025]
[1.56584642]
[3.26916667]
[ 5.55111512e-16  6.66133815e-16  1.99840144e-15  3.33066907e-15
 -4.88498131e-15  6.66133815e-15  8.43769499e-15  2.17603713e-14
 -4.04121181e-14 -3.24185123e-14  7.77156117e-14  0.00000000e+00
  0.00000000e+00  0.00000000e+00  0.00000000e+00  7.83817455e-14
  1.75637282e-13 -9.76996262e-14 -2.16715534e-13  2.39142040e-13]
0.6000000000000001
[[ 1.36111111  0.67027778  0.64694444  0.77027778  0.97580499  1.24833475
   1.58314075  1.97852623  2.43384247  2.94884527  3.52345707  4.1576706
   4.8515076   5.60500035  6.41818345  7.29109013  8.22375083  9.21619276
  10.26843991 11.38051334]]
[1. 1. 1.]
22.59773965714368 1.129886982857184 0.2021861715941038
21.645358704762735 1.0822679352381368 0.2407104831405847
21.190813250217275 1.0595406625108637 0.26417403364510406
0.3469443332443555 1.8333333333333333
0.012525693757841386 2.436111111111111
0.003924120901478034 4.387990196078432
65.4339116121237 0.4863634640594773 -0.9499999999999998
";

/// Every reduction with `keepdims=True`: along the first, the last and a middle axis, of the
/// whole array, of floats, integers and a mask, of ranks 1 to 3, with `ddof`, with the keywords
/// in either order, and with `keepdims=False`. The kept results broadcast against the array
/// they were reduced from. Every line is what `NumPy` prints, and the last lines print floats
/// in full so a different order of additions would show.
#[test]
fn kept_reductions_print_what_numpy_prints() {
    let (code, stdout, report) = run("kept-axes-numpy", PROGRAM).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, PRINTED);
}
