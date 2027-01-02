//! Splitting a small release build where most of it is the standard library's code for tables or
//! FITS files (roadmap 2.53).
//!
//! A first program is ten lines that read a table and group it, and 5 MB of the library's LLVM IR.
//! The `optimized_parts` module cuts a program in modules of 1.9 MB at least, since a small one that
//! solved equations took 1 to 7% more instructions when it was cut finer. In numerical code LLVM
//! concludes much from arguments that are the same in every call: cut finer, a smoothing spline
//! ran 17% more.
//!
//! Tables and FITS files are the largest parts of the library that a first program uses, and work
//! on text and rows, where that hardly happens. So where they are most of a program, they go into
//! modules of half a megabyte or more, and all the rest, the program's own functions, generic ones
//! and numerical ones, stays together in the first module, with all that it alone calls. On four
//! cores a program that prints a CSV file then builds in 0.6 s where it took 1.4. The instructions
//! of 38 cases stayed within 0.1%.

use crate::optimized_parts::FEW;

/// The library's function text for each module, in bytes, where a program is split for its library
/// code: about 0.3 s of `clang -O2`. A `clang` takes 0.02 s to start, so smaller ones gain little.
const LIBRARY_PART: usize = 500_000;

/// How many modules the code that may be cut apart must fill before it is split at all. A smaller
/// program builds in half a second as it is.
const LEAST: usize = 3;

/// How the symbols of the functions that may be cut apart begin: the library's `DataFrame`, in
/// `frames`, `frame_csv` and so on, with the sorting of its rows, `radix`; and its FITS files, in
/// `fits`, `fits_card_parse` and so on, with the `gzip` and `zlib` that unpack them. A family is
/// added only with programs that show it loses nothing.
const APART: [&str; 5] = [
    "<std>.frame",
    "<std>.radix",
    "<std>.fits",
    "<std>.gzip",
    "<std>.zlib",
];

/// Whether the function `symbol` may go in another module than its callers: one of the library's
/// for tables or FITS files that is not generic, such as `<std>.frame_csv.fields`, and not
/// `<std>.frames.cells[i64]`.
pub(crate) fn may_part(symbol: &str) -> bool {
    APART.iter().any(|start| symbol.starts_with(start)) && !symbol.contains('[')
}

/// How many modules a program with `total` bytes of function text gets for the `library` bytes of
/// them that [`may_part`]: as many as they fill, [`LEAST`] to [`FEW`], of which one has room for
/// the rest too, or 1 where there is no such number. That rest stays together, and where it were
/// longer it would keep one core busy while the others wait.
pub(crate) fn library_count(library: usize, total: usize) -> usize {
    let most = (library / LIBRARY_PART).min(FEW);
    (LEAST..=most)
        .rev()
        .find(|count| (total - library) * count <= total)
        .unwrap_or(1)
}

/// `units`, the groups of definitions that stay together, with all that hold a definition that
/// `library` does not mark joined into one, which comes first.
pub(crate) fn gather(units: Vec<Vec<usize>>, library: &[bool]) -> Vec<Vec<usize>> {
    let (rest, own): (Vec<_>, Vec<_>) = (units.into_iter())
        .partition(|unit: &Vec<usize>| unit.iter().all(|&definition| library[definition]));
    let mut gathered = vec![own.concat()];
    gathered.extend(rest);
    gathered
}

#[cfg(test)]
mod tests {
    use super::{FEW, LEAST, LIBRARY_PART, gather, library_count, may_part};

    #[test]
    fn only_tables_and_fits_files_are_cut_apart() {
        assert!(may_part("<std>.frame_csv.fields"));
        assert!(may_part("<std>.frame_order.ordered.body0"));
        assert!(may_part("<std>.fits.getheader"));
        assert!(may_part("<std>.zlib_inflate.symbol_bases"));
        assert!(!may_part("<std>.interpolate_cubic.tridiagonal"));
        assert!(!may_part("<std>.frames.cells[i64]"));
        assert!(!may_part("main.main"));
    }

    #[test]
    fn library_code_is_cut_where_the_rest_fits_in_one_module() {
        assert_eq!(library_count(0, 0), 1);
        let small = LEAST * LIBRARY_PART - 1;
        assert_eq!(library_count(small, small), 1, "too small to cut");
        assert_eq!(library_count(9 * LIBRARY_PART, 9 * LIBRARY_PART), FEW);
        assert_eq!(library_count(3 * LIBRARY_PART, 4 * LIBRARY_PART), 3);
        // Four would be too many for this much of the rest, and three are not.
        assert_eq!(library_count(5 * LIBRARY_PART, 7 * LIBRARY_PART), 3);
        assert_eq!(library_count(3 * LIBRARY_PART, 5 * LIBRARY_PART), 1);
    }

    #[test]
    fn a_programs_own_functions_come_first_and_stay_together() {
        let units = vec![vec![0, 4], vec![1], vec![2, 5], vec![3]];
        let library = [false, true, true, false, true, true];
        assert_eq!(
            gather(units, &library),
            [vec![0, 4, 3], vec![1], vec![2, 5]]
        );
    }
}
