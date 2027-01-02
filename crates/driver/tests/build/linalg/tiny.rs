//! `linalg` on matrices with entries near the least numbers an `f64` holds, or whose rows differ by
//! more than its range (roadmap 1.9.1408 to 1.9.1410, 1.9.2084, 1.9.2085 and 1.9.2219): infinities,
//! NaN and wrong digits where the answer is ordinary. Each test fails without its fix.

use super::prints;

/// `qr` of columns whose length is below 2⁻⁹⁶⁹, where the reflection's 1 / (α − β) overflowed
/// into −∞ and NaN: issue #2056's three matrices, and one in `f32` (roadmap 1.9.1408). `q` and
/// `r` are `NumPy`'s, `q` has orthonormal columns, and `q @ r` is `a`.
#[test]
fn qr_of_tiny_columns() {
    let program = "\
from linalg import qr


def total(a: Array[complex128, 2]) -> f64:
    result = 0.0
    for i in range(a.shape[0]):
        for j in range(a.shape[1]):
            result += abs(a[i, j])
    return result


def check(a: Array[f64, 2], known: Array[f64, 2]):
    q, r = qr(a)
    print(abs(q - known).max() < 1e-14, abs(q @ r - a).max() <= 1.5e-323, r[1, 0])


def main():
    half = 0.5 ** 0.5
    check(Array([[0.0, 1.0], [1e-315, 0.0]]), Array([[0.0, -1.0], [-1.0, 0.0]]))
    check(Array([[1e-315, 0.0], [1e-315, 1e-315]]), Array([[-half, -half], [-half, half]]))
    a = Array([[complex(0.0, 1e-310), 1 + 0j], [complex(1e-310, 0.0), 0j]])
    q, r = qr(a)
    first = [complex(0.0, -half), complex(half, 0.0)]
    known = Array([first, [complex(-half, 0.0), complex(0.0, half)]])
    print(total(q - known) < 1e-14, total(q @ r - a) < 1e-14)
    narrow: Array[f32, 2] = Array([[f32(0.0), f32(1.0)], [f32(1e-42), f32(0.0)]])
    u, t = qr(narrow)
    print(u, t[1, 1])
";
    prints(
        "linalg-tiny-qr",
        program,
        "True True 0.0\nTrue True 0.0\nTrue True\n[[ 0. -1.]\n [-1.  0.]] -1.0\n",
    )
    .unwrap();
}

/// `eigh` of matrices whose rows repeat: the reduction leaves entries off the diagonal that shrink
/// into the subnormal numbers, and the rotations made of them turned the vectors out of the right
/// angle, by 1.16 for 100 rows of ones and 35 for a checkerboard of 95 (issue #3084, roadmap
/// 1.9.2219). The vectors are orthogonal and give the matrix back, in both widths.
#[test]
fn eigh_of_low_rank() {
    let program = "\
from linalg import LinAlgError, eigh, eigvalsh


def check[T: Float](a: Array[T, 2], bound: T) -> Raises[bool, LinAlgError]:
    w, v = eigh(a)
    n = len(w)
    unit = Array.zeros((n, n), T)
    for i in range(n):
        unit[i, i] = 1.0
    overlap = abs(v.T @ v - unit).max()
    back = abs((v * w) @ v.T - a).max()
    # Past 96 rows `eigh` divides the matrix and `eigvalsh` does not.
    alone = bound * T(n) if n > 96 else 0.0 * bound
    return overlap < bound and back < bound * T(n) and abs(eigvalsh(a) - w).max() <= alone


def main() -> Raises[None, LinAlgError]:
    for n in [30, 50, 64, 65, 95, 100, 200]:
        wide = Array([[float((i + j) % 2) for j in range(n)] for i in range(n)])
        narrow = Array([[f32((i + j) % 2) for j in range(n)] for i in range(n)])
        thirds = Array([[float((i % 3) * (j % 3)) for j in range(n)] for i in range(n)])
        ones = check(Array.ones((n, n)), 1e-13) and check(Array.ones((n, n), f32), f32(2e-5))
        print(n, ones, check(wide, 1e-13), check(narrow, f32(2e-5)), check(thirds, 1e-13))
";
    prints(
        "linalg-low-rank-eigh",
        program,
        "30 True True True True\n50 True True True True\n64 True True True True\n\
         65 True True True True\n95 True True True True\n100 True True True True\n\
         200 True True True True\n",
    )
    .unwrap();
}

/// `eigh` with an entry off the diagonal so small that its square is below the least number: the
/// complex reduction gave NaN at 1e-310 and an eigenvalue off by 2.2e-5 at 1e-160 (issue #2057),
/// and the iteration, which a real matrix shares, gave NaN at 1e-310 (roadmap 1.9.1409). Every
/// eigenvalue is the diagonal's to the last digit but one.
#[test]
fn eigh_with_tiny_entries_off_the_diagonal() {
    let program = "\
from linalg import LinAlgError, eigh


def check(a: Array[complex128, 2]) -> Raises[None, LinAlgError]:
    w, v = eigh(a)
    off = 0.0
    for i in range(3):
        for j in range(3):
            overlap = 0j
            for k in range(3):
                overlap += v[k, i].conjugate() * v[k, j]
            off += abs(overlap - complex(1.0 if i == j else 0.0, 0.0))
    print(abs(w - 1.0).max() < 1e-15, off < 1e-15)


def main() -> Raises[None, LinAlgError]:
    up, right = complex(0.0, 1e-310), complex(1e-310, 0.0)
    check(Array([[1 + 0j, 0j, 0j], [up, 1 + 0j, 0j], [right, 0j, 1 + 0j]]))
    right = complex(1e-160, 0.0)
    check(Array([[1 + 0j, 0j, 0j], [0j, 1 + 0j, 0j], [right, 0j, 1 + 0j]]))
    print(eigh(Array([[0.0, 1e-310], [1e-310, 1.0]])))
";
    prints(
        "linalg-tiny-eigh",
        program,
        "True True\nTrue True\n([0. 1.], [[-1.  0.]\n [ 0.  1.]])\n",
    )
    .unwrap();
}

/// `eig` of issue #2058's chain, whose balancing scales are 1e260 apart and more, and of one
/// of 12 rows, where the scales pass the largest number: the eigenvectors came out NaN (roadmap
/// 1.9.1410). The eigenvalues are 2 cos(kπ / (n + 1)), and each eigenvector is the first
/// unit vector, its other entries being below 1e-129.
#[test]
fn eig_of_a_chain_with_scales_far_apart() {
    let program = "\
from linalg import LinAlgError, eig
from math import cos, pi


def check(n: int) -> Raises[None, LinAlgError]:
    a = Array.zeros((n, n))
    for i in range(n - 1):
        a[i, i + 1] = 1e130
        a[i + 1, i] = 1e-130
    w, v = eig(a)
    found = sorted([value.real for value in w])
    off = 0.0
    for k in range(n):
        off += abs(found[k] + 2.0 * cos((k + 1) * pi / (n + 1)))
        off += abs(abs(v[0, k]) - 1.0)
        for i in range(1, n):
            off += abs(v[i, k])
    print(off < 4e-14)


def main() -> Raises[None, LinAlgError]:
    check(5)
    check(12)
";
    prints("linalg-far-apart-eig", program, "True\nTrue\n").unwrap();
}

/// `eig` where a column below the diagonal is subnormal, whose reflection divided by it and gave
/// NaN eigenvectors (roadmap 1.9.2084, issue #2073), and of a matrix with entries from 1e-180 to
/// 1e180, D A D⁻¹ for an ordinary A, which raised "Eigenvalues did not converge" (roadmap 1.9.2085,
/// issue #2074). The eigenvalues are `NumPy`'s for A, and the first matrix's come in its order.
#[test]
fn eig_of_subnormal_and_graded_entries() {
    let program = "\
from linalg import LinAlgError, eig


def main() -> Raises[None, LinAlgError]:
    _, v = eig(Array([[1.0, 0.0, 0.0], [1e-310, 2.0, 0.0], [1e-310, 0.0, 3.0]]))
    print(abs(v[2, 0]), abs(v[1, 1]), abs(v[0, 2]))
    w, v = eig(Array([[1.0, 1e120, 1e-60], [1e-120, 2.0, 1e-180], [1e60, 1e180, 3.0]]))
    found = sorted([value.real for value in w])
    known = [0.3248691294333542, 1.4608111271891105, 4.2143197433775365]
    off = 0.0
    for i in range(3):
        off += abs(found[i] - known[i]) + abs(abs(v[2, i]) - 1.0)
    print(off < 1e-14)
";
    prints("linalg-graded-eig", program, "1.0 1.0 1.0\nTrue\n").unwrap();
}

/// `eig` where one entry beside the diagonal is tiny and the one across it is not, whose
/// balancing left out the diagonal and lost the small entries of the eigenvectors (roadmap
/// 1.9.2094, issue #2087). The lines after the first compare the size of a v − v w with that of
/// `a`'s largest entry, the second for `f32`.
#[test]
fn eig_beside_a_tiny_entry_off_the_diagonal() {
    let program = "\
from linalg import LinAlgError, eig


def residue(a: Array[f64, 2]) -> Raises[f64, LinAlgError]:
    w, v = eig(a)
    n = a.shape[0]
    total = 0.0
    for k in range(n):
        for i in range(n):
            entry = -v[i, k] * w[k]
            for j in range(n):
                entry += a[i, j] * v[j, k]
            total += abs(entry)
    return total


def main() -> Raises[None, LinAlgError]:
    _, v = eig(Array([[2.0, 1e-30], [1e-3, 1.0]]))
    print(abs(v[1, 0].real - 9.999995000003751e-4) < 1e-18)
    a: Array[f32, 2] = Array([[2.0, 1e-25], [0.5, 1.0]])
    w, u = eig(a)
    print(w[0].real == 2.0 and abs(u[1, 0].real - 0.5 * u[0, 0].real) < 1e-6)
    print(residue(Array([[2.0, 1e-40], [0.5, 1.0]])) < 1e-15)
    print(residue(Array([[2.0, 1e-30, 1e-50], [0.5, 1.0, 1e-40], [0.25, 0.5, 3.0]])) < 1e-14)
";
    prints("linalg-tiny-entry-eig", program, "True\nTrue\nTrue\nTrue\n").unwrap();
}

/// `eig` of matrices that mix entries near 1 with ones near 1e-160 and subnormal ones, each of
/// which `NumPy` solves within rounding (roadmap 1.9.1427, issue #2171). A vector missed
/// `a @ v = w v` by 0.12 to 1, or was NaN, for one of four reasons: entries that decide nothing
/// were balanced with the rest (the issue's matrix and the second), an entry below the diagonal
/// was dropped while the one across it still counted (the third), the rounding of the whole matrix
/// stood in for a tiny difference of eigenvalues (the fourth), or the vector overflowed (the last).
#[test]
fn eig_of_entries_near_one_beside_subnormal_ones() {
    let program = "\
from linalg import LinAlgError, eig


def show(a: Array[f64, 2]) -> Raises[None, LinAlgError]:
    w, v = eig(a)
    n = a.shape[0]
    worst = 0.0
    for k in range(n):
        size = 0.0
        for i in range(n):
            entry = -v[i, k] * w[k]
            for j in range(n):
                entry += a[i, j] * v[j, k]
            assert abs(entry) < 2.0, \"not a number\"
            worst = max(worst, abs(entry))
            size = max(size, abs(v[i, k]))
        assert size > 0.4, \"no vector\"
    print(worst < 1e-14)


def main() -> Raises[None, LinAlgError]:
    show(
        Array([
            [0.67, 0.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0, 0.68],
            [-0.55, -1e-310, 0.0, 0.0, -0.26],
            [0.0, 0.0, -0.61, -0.96, 0.0],
            [0.0, 0.0, 1e-160, 0.0, -0.93],
        ])
    )
    show(Array([[-0.1, 0.0, -8e-311], [0.0, -0.2, 0.0], [-6e-161, 0.3, 0.0]]))
    show(Array([[-0.1, -9e-161, -4e-311], [0.1, 8e-311, 4e-161], [-0.4, -3e-311, 4e-161]]))
    show(Array([[-1e-311, -0.2, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]]))
    show(Array([[-0.1, 1e-311, 0.0], [8e-161, 0.0, 0.0], [0.0, -0.2, 0.0]]))
";
    prints(
        "linalg-graded-vectors-eig",
        program,
        "True\nTrue\nTrue\nTrue\nTrue\n",
    )
    .unwrap();
}

/// `eig` and `eigvals` of matrices whose rows repeat, which reduce to a block of entries down to
/// 1e-200: they raised "Eigenvalues did not converge" from about 60 rows in `f64` and 30 in `f32`
/// (roadmap 1.9.2282, issue #4013). Each line counts, for one pattern, the entries of a v − v w
/// that are not within rounding of the largest eigenvalue's size. The line after them checks a matrix
/// of ones and zeros whose eigenvalues are 100, 50 and 148 zeros, and the last one `f32` matrices
/// whose rows differ by up to 1e40 in size, which raised the same: eigenvectors that are not 1 long.
#[test]
fn eig_of_repeated_rows() {
    let program = "\
from linalg import LinAlgError, eig, eigvals


def pattern[T: Float](kind: int, n: int, one: T) -> Array[T, 2]:
    a = Array.zeros((n, n), T)
    for i in range(n):
        for j in range(n):
            value = float((i * 7 % 5 + 1) * (j * 3 % 4 + 1)) + float(i % 3 * (j % 2))
            if kind == 1:
                value = float((i + j) % 4) * 0.3
            elif kind == 2:
                value = float(i * j % 7 - 3) * 1e-30
            a[i, j] = T(value)
    return a


def main() -> Raises[None, LinAlgError]:
    for kind in range(3):
        wrong = 0
        for n in [40, 60, 130, 150]:
            a = pattern(kind, n, 1.0)
            w, v = eig(a)
            largest = max([abs(value) for value in w])
            for k in range(n):
                for i in range(n):
                    entry = -v[i, k] * w[k]
                    for j in range(n):
                        entry += a[i, j] * v[j, k]
                    if not abs(entry) < 1e-13 * largest:
                        wrong += 1
            b = pattern(kind, n, f32(1.0))
            values, vectors = eig(b)
            alone = eigvals(b)
            for k in range(n):
                wrong += int(values[k] != alone[k]) + int(not abs(vectors[0, k]) <= 1.0)
        print(wrong)
    ones = Array.zeros((150, 150), f64)
    for i in range(150):
        for j in range(150):
            ones[i, j] = float(i % 2 == j % 2 or j % 3 == 0)
    found = sorted([abs(value) for value in eigvals(ones)])
    print(found[147] < 1e-12, round(found[148], 9), round(found[149], 9))
    wrong = 0
    for n in [33, 64, 90, 150]:
        apart = Array.zeros((n, n), f32)
        for i in range(n):
            for j in range(n):
                value = float((i * 31 + j * j * 17) * 7919 % 1009 - 504)
                apart[i, j] = f32(value * 10.0 ** -float(i * 5 % 41))
        values, vectors = eig(apart)
        for k in range(n):
            length = sum([abs(vectors[i, k]) ** 2.0 for i in range(n)])
            wrong += int(not abs(length - 1.0) < 1e-5)
    print(wrong)
";
    prints(
        "linalg-repeated-eig",
        program,
        "0\n0\n0\nTrue 50.0 100.0\n0\n",
    )
    .unwrap();
}
