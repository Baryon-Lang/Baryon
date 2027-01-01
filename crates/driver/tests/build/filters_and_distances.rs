//! Filters, resampling, spectra, peaks, tables of distances, near pairs and trimmed means, which
//! work along memory and share large tables among the cores (roadmap 3.10.42), beside the same
//! signal alone, the same pair alone, the plain sums, and the results they gave before.

use super::examples::prints;
use std::io;

/// A signal among the rows or columns of a matrix, below and above the size that the cores share,
/// has the digits it has alone; `upfirdn` those of its definition; an angle in `cdist` those of
/// `pdist`, also for a point without a direction; and `squareform` puts each distance in both of
/// its places, around the squares of 32 that it copies. One section and several, forwards and
/// backwards, give what they gave.
#[test]
fn filters_and_distances_keep_their_digits() -> io::Result<()> {
    let expected = "\
rows 0 0 0
1 361.662589000
1 361.662589000
2 361.839931561
2 361.839931561
4 361.940941213
4 361.940941213
7 361.668543975
7 361.668543975
upfirdn 0 186.315547341
peaks 943 2995 1416630 [1 3]
each peak 0
spectrogram (33, 53) 1.353672247831
angles 0 0 0
squareform 0
pairs 637 0
trimmed 0.19164906626706657 1.5186666666666666
";
    prints("filters-and-distances", PROGRAM, expected)
}

/// Counts the numbers that differ, and prints mixes of those that must stay.
const PROGRAM: &str = "\
from math import inf, nan, sin
from random import Philox
from signal import butter, filtfilt, find_peaks, lfilter, resample_poly, sosfilt, sosfiltfilt
from signal import spectrogram, upfirdn
from spatial import KDTree
from spatial.distance import cdist, pdist, squareform
from stats import trim_mean


def noise(rows: int, columns: int) -> Array[f64, 2]:
    rng = Philox(rows * 1000 + columns)
    a = Array.zeros((rows, columns))
    for i in range(rows):
        for j in range(columns):
            a[i, j] = rng.uniform() - 0.3
    return a


def mixed(values: Array[f64, 1]) -> f64:
    \"\"\"One number that changes when a digit of any of `values` does.\"\"\"
    total = 0.0
    for value in values:
        total = 0.999 * total + value
    return total


def plain_peaks(x: Array[f64, 1]) -> list[int]:
    found: list[int] = []
    for i in range(1, len(x)):
        if x[i - 1] < x[i]:
            last = i
            while last < len(x) - 1 and x[last + 1] == x[i]:
                last += 1
            if last < len(x) - 1 and x[last + 1] < x[i]:
                found.append((i + last) // 2)
    return found


def peaks_apart(noisy: Array[f64, 1]) -> int:
    \"\"\"How many peaks differ from the plain ones, in signals of many lengths and kinds: with noise,
    with runs of equal values, smooth, flat, and with NaN and infinities.\"\"\"
    count = 0
    for n in [0, 1, 2, 3, 63, 64, 65, 66, 67, 129, 130, 131, 1000]:
        line = noisy[:n].copy()
        steps = Array([round(2.0 * value) for value in line]).astype(f64)
        smooth = Array([sin(0.05 * f64(i)) for i in range(n)])
        runs = Array([f64(i // 50 % 3) for i in range(n)])
        odd = line.copy()
        for i in range(5, n, 23):
            odd[i] = nan if i % 2 == 0 else inf
        for signal in [line, steps, smooth, runs, odd, Array.zeros(n)]:
            found, _ = find_peaks(signal)
            plain = plain_peaks(signal)
            count += abs(len(found) - len(plain))
            for i in range(min(len(found), len(plain))):
                count += int(found[i] != plain[i])
    return count


def differ(one: Array[f64, 1], other: Array[f64, 1]) -> int:
    count = abs(len(one) - len(other))
    for i in range(len(one)):
        count += int(one[i] != other[i] and (one[i] == one[i] or other[i] == other[i]))
    return count


def rows_apart(rows: int, columns: int) -> int:
    \"\"\"How many numbers of a matrix of signals are not those of each signal alone.\"\"\"
    x = noise(rows, columns)
    b, a = butter(3, 0.2)
    sos = butter(6, 0.2, output=\"sos\")
    along = lfilter(b, a, x)
    down = lfilter(b, a, x.T.copy(), axis=0)
    along_sections = sosfilt(sos, x)
    down_sections = sosfilt(sos, x.T.copy(), axis=0)
    count = 0
    for i in range(rows):
        one = lfilter(b, a, x[i, :])
        count += differ(one, along[i, :]) + differ(one, down[:, i])
        one = sosfilt(sos, x[i, :])
        count += differ(one, along_sections[i, :]) + differ(one, down_sections[:, i])
    return count


def plain_upfirdn(h: Array[f64, 1], x: Array[f64, 1], up: int, down: int) -> Array[f64, 1]:
    \"\"\"`upfirdn` by its definition: zeros between the samples, the filter, every `down`th.\"\"\"
    length = ((len(x) - 1) * up + len(h) + down - 1) // down
    result = Array.zeros(length)
    for i in range(length):
        for k in range(len(x)):
            place = i * down - k * up
            if 0 <= place < len(h):
                result[i] += h[place] * x[k]
    return result


def tables_apart(points: int, others: int, axes: int) -> int:
    \"\"\"How many distances by angle are not those of the same two points in `pdist`.\"\"\"
    a = noise(points + others, axes)
    a[1, :] = 0.0
    count = 0
    for metric in [\"cosine\", \"correlation\"]:
        all = squareform(pdist(a, metric))
        table = cdist(a[:points, :], a[points:, :], metric)
        for i in range(points):
            count += differ(table[i, :], all[i, points:])
    return count


def main() -> Raises[None, ValueError]:
    x = noise(1, 3000)[0, :].copy()
    print(\"rows\", rows_apart(1, 5), rows_apart(3, 50), rows_apart(40, 2500))
    for order in [1, 2, 4, 7]:
        b, a = butter(order, 0.3)
        sos = butter(order, 0.3, output=\"sos\")
        print(order, f\"{mixed(lfilter(b, a, x)) + mixed(filtfilt(b, a, x)):.9f}\")
        print(order, f\"{mixed(sosfilt(sos, x)) + mixed(sosfiltfilt(sos, x)):.9f}\")
    count = 0
    for taps in [1, 2, 3, 7, 12]:
        for up in [1, 2, 3, 5]:
            for down in [1, 2, 3, 7]:
                for length in [1, 2, 9, 40]:
                    h = x[:taps].copy()
                    piece = x[100 : 100 + length].copy()
                    count += differ(upfirdn(h, piece, up, down), plain_upfirdn(h, piece, up, down))
    print(\"upfirdn\", count, f\"{mixed(resample_poly(x, 7, 5)):.9f}\")
    steps = Array([round(8.0 * value) for value in x]).astype(f64)
    peaks, _ = find_peaks(steps)
    last, _ = find_peaks(Array([0.0, 1.0, 0.0, 1.0, 1.0, 0.0]))
    print(\"peaks\", len(peaks), peaks[-1], peaks.sum(), last)
    print(\"each peak\", peaks_apart(x))
    _, _, powers = spectrogram(x, 100.0, nperseg=64)
    print(\"spectrogram\", powers.shape, f\"{mixed(powers.flatten()):.12f}\")
    print(\"angles\", tables_apart(3, 4, 1), tables_apart(20, 9, 3), tables_apart(90, 110, 14))
    count = 0
    for n in [1, 2, 31, 32, 33, 64, 65, 100]:
        line = noise(1, n * (n - 1) // 2)[0, :].copy()
        table = squareform(line)
        place = 0
        for i in range(n):
            count += int(table[i, i] != 0.0)
            for j in range(i + 1, n):
                count += int(table[i, j] != line[place]) + int(table[j, i] != line[place])
                place += 1
    print(\"squareform\", count)
    points = noise(600, 3)
    near = KDTree(points).query_pairs(0.1)
    close = pdist(points) <= 0.1
    print(\"pairs\", len(near), int(len(near) != close.sum()))
    print(\"trimmed\", repr(trim_mean(x, 0.1)), trim_mean(steps, 0.25))
";
