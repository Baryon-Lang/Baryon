//! Models and functions of a program's own that the library calls with enough work to share among
//! the cores: they are called as in 1.0.0, a model with all of its points at once and a function
//! for one sample or source after the other, on one core (roadmap 4.2.9.21).

use super::examples::prints;
use super::{baryon_build, package, program_command, stderr};
use std::io;

/// Kernels, images and linear fits of models that look at all of their points, bootstraps and
/// jackknives of statistics that print, and centroids by functions and a lambda that print, print
/// what 1.0.0 printed on one core, `called.txt` (issues #3740 and #3741).
#[test]
fn a_program_s_own_functions_are_called_in_order() -> io::Result<()> {
    prints(
        "own-functions-in-order",
        include_str!("../fixtures/own_functions/called.byn"),
        include_str!("../fixtures/own_functions/called.txt"),
    )
}

/// `sys.exit(3)` in such a function ends the program with status 3, after what was printed before
/// it and nothing more, where one reached inside a parallel loop panics.
#[test]
fn a_program_s_own_function_can_end_the_program() -> io::Result<()> {
    let program = include_str!("../fixtures/own_functions/exits.byn");
    let directory = package("own-functions-exit", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    for (call, last) in [
        ("kernel", None),
        ("bootstrap", Some("181.0")),
        ("jackknife", Some("151.0")),
        ("centroids", Some("151.0")),
        ("peaks", Some("151.0")),
    ] {
        let ran = program_command(&executable).arg(call).output()?;
        assert_eq!((ran.status.code(), stderr(&ran)), (Some(3), String::new()));
        let printed = String::from_utf8_lossy(&ran.stdout);
        assert_eq!(printed.lines().last(), last, "{call}");
    }
    Ok(())
}
