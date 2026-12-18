//! Writes in a `prange` body that lowering once missed, and a name clash in the LLVM backend
//! that the same programs met. A loop's target that is an element of a shared array, `for
//! f[i] in values:`, lost every write (roadmap 1.9.469, issue #1621). A changed `Copy`
//! parameter's copy was named `%c1`, as the backend labels its blocks, so clang refused the
//! program (roadmap 1.9.1033 and 1.9.860, issues #1428 and #1313); a `del d[k]` in a `prange`
//! body also passed its dictionary to the body as read-only. A loop over an element of a shared
//! array of the program's own iterators, `for x in iters[i]:`, passed the array read-only, so
//! the iterators' changes were lost (roadmap 1.9.1192, Neon's issue #1644).

use super::examples::prints;

/// A `for` target in a `prange` body that writes an element of a shared `Fixed` array.
const LOOP_TARGETS: &str = "\
Vec8 = Fixed[f64, (8,)]


def main():
    serial = Vec8.zeros()
    for i in range(8):
        for serial[i] in [1.0, f64(i)]:
            pass
    parallel = Vec8.zeros()
    for i in prange(8):
        for parallel[i] in [1.0, f64(i)]:
            pass
    print(serial)
    print(parallel)
";

#[test]
fn a_loop_target_in_a_prange_body_keeps_its_writes() {
    let expected = "[0. 1. 2. 3. 4. 5. 6. 7.]\n[0. 1. 2. 3. 4. 5. 6. 7.]\n";
    prints("prange_loop_targets", LOOP_TARGETS, expected).unwrap();
}

/// A changed `Copy` parameter beside enough checks to label a block `c1`, a `prange` body that
/// deletes from a shared dictionary, and one that appends to a shared list beside a narrowed
/// optional: each was refused by clang.
const COPIED_PARAMETERS: &str = "\
class Pt(Struct, Copy):
    x: i64
    y: i64


def bad(p: Pt) -> i64:
    p.x = 10
    xs = [1, 2]
    ys = [3, 4]
    a = xs.pop()
    b = ys.pop()
    c = ys.pop()
    return p.x + a + b + c


def run(xs: InOut[list[list[int]]]):
    for i in prange(len(xs)):
        xs[i].append(i)
        s0: str | None = f\"a_{i}_0123456789\"
        if s0 is not None:
            xs[i].append(len(s0))


def main():
    print(bad(Pt(1, 2)))
    ds = [{\"a\".copy(): 1} for _ in range(4)]
    for i in prange(4):
        del ds[i][\"a\"]
    print(len(ds[0]), len(ds[3]))
    xs: list[list[int]] = [[0], [1], [2], [3]]
    run(xs)
    print(len(xs[0]), len(xs[3]))
";

#[test]
fn a_copied_parameter_is_named_apart_from_blocks() {
    prints("copied_parameters", COPIED_PARAMETERS, "19\n0 0\n3 3\n").unwrap();
}

/// Loops in `prange` bodies over elements of shared arrays of iterators: through `__next__`
/// on a `Fixed` array and a list of values that own text, and through `__iter__` taking
/// `self: InOut[Self]`.
const ITERATED_ELEMENTS: &str = "\
class Counter(Struct, Copy):
    n: i64
    sum: i64

    def __next__(self: InOut[Self]) -> Raises[i64, StopIteration]:
        if self.n <= 0:
            raise StopIteration()
        self.n -= 1
        self.sum += self.n
        return self.n


class Named(Struct):
    n: i64
    s: str

    def __next__(self: InOut[Self]) -> Raises[i64, StopIteration]:
        if self.n <= 0:
            raise StopIteration()
        self.n -= 1
        self.s = f\"step_{self.n}_01234567890123456789\"
        return self.n


class Source(Struct, Copy):
    count: i64

    def __iter__(self: InOut[Self]) -> Counter:
        self.count += 1
        return Counter(3, 0)


Counters = Fixed[Counter, (4,)]
Sources = Fixed[Source, (4,)]


def main():
    iters = Counters(Counter(10, 0), Counter(10, 0), Counter(10, 0), Counter(10, 0))
    for i in prange(4):
        for x in iters[i]:
            pass
    print(iters[0].n, iters[3].sum)
    named = [Named(50, \"init_01234567890123456789\"), Named(50, \"init_01234567890123456789\")]
    for i in prange(2):
        for x in named[i]:
            pass
    print(named[0].s, named[1].n)
    srcs = Sources(Source(0), Source(0), Source(0), Source(0))
    for i in prange(4):
        for x in srcs[i]:
            pass
    print(srcs[0].count, srcs[3].count)
";

#[test]
fn a_loop_over_a_shared_iterator_in_a_prange_body_keeps_its_changes() {
    let expected = "0 45\nstep_0_01234567890123456789 0\n1 1\n";
    prints("prange_iterated_elements", ITERATED_ELEMENTS, expected).unwrap();
}
