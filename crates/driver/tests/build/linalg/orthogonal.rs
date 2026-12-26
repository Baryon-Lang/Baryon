//! `linalg.qr`, `eigh` and `eigvalsh` around the sizes where the way they go through memory changes
//! (roadmap 3.10.17): the factors against what they must multiply to, for tall, wide, empty and
//! rank-deficient matrices, and the eigenvalues found without the vectors against those with them.

use super::super::examples::prints;
use std::io;

/// Counts the matrices whose factors or eigenvectors are wrong, and names them.
const PROGRAM: &str = r#"
from linalg import LinAlgError, eigh, eigvalsh, qr
from random import Philox


def unit[T: Float](n: int, one: T) -> Array[T, 2]:
    a = Array.zeros((n, n), T)
    for i in range(n):
        a[i, i] = one
    return a


def largest[T: Float](a: Array[T, 2]) -> T:
    """The largest size of an entry, and 0 without entries."""
    result: T = 0.0
    for i in range(a.shape[0]):
        for j in range(a.shape[1]):
            result = max(result, abs(a[i, j]))
    return result


def apart[T: Float](a: Array[T, 2], b: Array[T, 2]) -> T:
    """The largest difference of two entries, and 0 without entries."""
    result: T = 0.0
    for i in range(a.shape[0]):
        for j in range(a.shape[1]):
            result = max(result, abs(a[i, j] - b[i, j]))
    return result


def check_qr[T: Float](a: Array[T, 2], limit: T, epsilon: T) -> bool:
    q, r = qr(a)
    m = a.shape[0]
    n = a.shape[1]
    k = min(m, n)
    fine = q.shape == (m, k) and r.shape == (k, n)
    for i in range(k):
        for j in range(min(i, n)):
            fine = fine and r[i, j] == 0.0
    size = largest(abs(q) @ abs(r))
    fine = fine and apart(q @ r, a) <= limit * size * epsilon
    return fine and apart(q.T @ q, unit(k, epsilon / epsilon)) <= 32.0 * epsilon


def check_eigh[T: Float](a: Array[T, 2], epsilon: T) -> Raises[bool, LinAlgError]:
    n = a.shape[0]
    w, v = eigh(a)
    values = eigvalsh(a)
    # Past 96 rows `eigh` divides the matrix and `eigvalsh` does not.
    apart_by = 32.0 * epsilon * max(abs(w[0]), abs(w[n - 1])) if n > 96 else 0.0 * epsilon
    fine = True
    for i in range(n):
        fine = fine and abs(w[i] - values[i]) <= apart_by and (i == 0 or w[i - 1] <= w[i])
    scaled = v.copy()
    for i in range(n):
        for j in range(n):
            scaled[i, j] = v[i, j] * w[j]
    size = largest(abs(a) @ abs(v))
    fine = fine and apart(a @ v, scaled) <= 32.0 * size * epsilon
    return fine and apart(v.T @ v, unit(n, epsilon / epsilon)) <= 64.0 * epsilon


def random(generator: InOut[Philox], m: int, n: int) -> Array[f64, 2]:
    a = Array.zeros((m, n))
    for i in range(m):
        for j in range(n):
            a[i, j] = generator.uniform() - 0.5
    return a


def main() -> Raises[None, LinAlgError]:
    generator = Philox(17)
    wrong = 0
    for m, n in [
        (0, 0), (0, 3), (3, 0), (1, 1), (5, 3), (3, 5), (4, 4), (33, 33), (128, 128), (128, 200),
        (129, 129), (160, 160), (161, 161), (400, 130), (130, 400), (200, 5), (300, 257),
    ]:
        a = random(generator, m, n)
        if not check_qr(a, 8.0, 2.220446049250313e-16):
            print("qr", m, n)
            wrong += 1
        if not check_qr(a.astype(f32), 8.0, f32(1.1920929e-07)):
            print("qr f32", m, n)
            wrong += 1
        # A matrix of rank 1, and one with columns of 0.
        flat = a.copy()
        for i in range(m):
            for j in range(n):
                flat[i, j] = 0.0 if j % 3 == 1 else f64(i + 1) * f64(j + 1)
        if not check_qr(flat, f64(16 + min(m, n)), 2.220446049250313e-16):
            print("rank", m, n)
            wrong += 1
    for n in [0, 1, 2, 3, 4, 5, 7, 8, 31, 63, 64, 65, 66, 127, 128, 129, 200]:
        a = random(generator, n, n)
        b = a + a.T
        if not check_eigh(b, 2.220446049250313e-16):
            print("eigh", n)
            wrong += 1
        if not check_eigh(b.astype(f32), f32(1.1920929e-07)):
            print("eigh f32", n)
            wrong += 1
        # Equal eigenvalues, and a matrix that is diagonal from the start.
        if not check_eigh(unit(n, 1.0) * 3.0, 2.220446049250313e-16):
            print("eigh unit", n)
            wrong += 1
    for m, n in [(520, 513), (530, 600)]:
        a = random(generator, m, n)
        if not check_qr(a, 8.0, 2.220446049250313e-16):
            print("qr", m, n)
            wrong += 1
        if not check_qr(a.astype(f32), 8.0, f32(1.1920929e-07)):
            print("qr f32", m, n)
            wrong += 1
    print(wrong)
"#;

/// Residuals and departures from orthogonality stay within a few roundings on both sides of 128
/// reflections, where `qr` starts to gather them, and of 512, where it gathers more, and of 64 rows, where `eigh` starts to share its
/// rotations among the cores. `limit` is the residual's bound in units of the type's epsilon; a
/// matrix of rank 1 leaves up to one unit for each column, as `NumPy`'s does.
#[test]
fn factors_and_eigenvectors_are_right_at_every_size() -> io::Result<()> {
    prints("linalg-orthogonal", PROGRAM, "0\n")
}
