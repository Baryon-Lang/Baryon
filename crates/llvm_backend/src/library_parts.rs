//! Splitting a small release build where most of it is the standard library's code (roadmap 2.53).
//!
//! A first program is ten lines that read a table and group it, and 5 MB of the library's LLVM IR.
//! The `optimized_parts` module cuts a program in modules of 2 MB at least, since a small one that
//! solved equations took 1 to 7% more instructions when it was cut finer. Those were lost between a
//! program's own functions and the generic ones made for its types, such as `solve_ivp` for its
//! equations: LLVM concludes most there, from arguments that are the same number in every call.
//!
//! The library's other functions are written for any program, so little is lost between them. So
//! where they are most of a program, its own functions and the generic ones, with all that they
//! alone call, stay together in the first module, and the library's others go into modules of half
//! a megabyte or more. On four cores a program that prints a CSV file then builds in 0.7 s where it
//! took 1.4, and one that groups it in 1.2 s where it took 1.8. The instructions of 50 cases
//! stayed within 0.2%.

use crate::optimized_parts::FEW;

/// The library's function text for each module, in bytes, where a program is split for its library
/// code: about 0.3 s of `clang -O2`. A `clang` takes 0.02 s to start, so smaller ones gain little.
const LIBRARY_PART: usize = 500_000;

/// Whether the function `symbol` is one of the library's that is not generic, so that any program
/// has the same: `<std>.frame_csv.fields`, and not `main.main` or `<std>.frames.cells[i64]`.
pub(crate) fn is_library(symbol: &str) -> bool {
    symbol.starts_with("<std>.") && !symbol.contains('[')
}

/// How many modules a program with `total` bytes of function text gets for the `library` bytes of
/// them that are the library's: at most [`FEW`]. It is 1 where the rest would not fit in one of
/// them, since that rest stays together and would keep one core busy while the others wait.
pub(crate) fn library_count(library: usize, total: usize) -> usize {
    let count = (library / LIBRARY_PART).min(FEW);
    if (total - library) * count <= total {
        count
    } else {
        1
    }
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
    use super::{FEW, LIBRARY_PART, gather, is_library, library_count};

    #[test]
    fn generic_functions_are_not_the_librarys() {
        assert!(is_library("<std>.frame_csv.fields"));
        assert!(is_library("<std>.frame_order.ordered.body0"));
        assert!(!is_library("<std>.frames.cells[i64]"));
        assert!(!is_library("main.main"));
    }

    #[test]
    fn library_code_is_cut_where_the_rest_fits_in_one_module() {
        assert_eq!(library_count(0, 0), 0);
        assert_eq!(library_count(2 * LIBRARY_PART, 2 * LIBRARY_PART), 2);
        assert_eq!(library_count(9 * LIBRARY_PART, 9 * LIBRARY_PART), FEW);
        assert_eq!(library_count(3 * LIBRARY_PART, 4 * LIBRARY_PART), 3);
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
