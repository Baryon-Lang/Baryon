//! `baryon run`: builds a package into a scratch directory and runs it, or runs the program that an
//! earlier run kept when nothing it was built from has changed ([`kept`](crate::kept)).

use crate::arguments::with_warnings;
use crate::kept::{Inputs, PROGRAM, Programs};
use crate::{BuildOptions, compile_files, package, parts};
use std::path::Path;
use std::process::{self, Command, ExitCode, ExitStatus};
use std::time::Instant;
use std::{env, fs};

/// Runs `baryon run` on the package rooted at `root`: builds it as `options` say into a scratch
/// directory, printing each stage's time with `--timings`, runs it with `arguments` and the
/// warnings filters `warnings`, and returns its exit status. A program ended by a signal, which
/// has no status, gives 1.
///
/// The build is skipped when a kept program was made from exactly the same files, options, compiler
/// and tools. `--timings` always builds, since the times are what it is asked for.
///
/// # Errors
///
/// Fails with a message when the package cannot be built for the reasons [`build`](crate::build)
/// gives, or the program cannot be started.
pub(crate) fn run(
    root: &Path,
    options: BuildOptions,
    (arguments, warnings): (&[String], Option<&str>),
) -> Result<ExitCode, String> {
    let started = Instant::now();
    let files = package::read(root)?;
    let start = |program: &Path| {
        with_warnings(Command::new(program).args(arguments), warnings)
            .status()
            .map(exit_code)
    };
    let programs = Programs::open();
    let directory =
        fs::canonicalize(root).map_err(|error| format!("{}: {error}", root.display()))?;
    let inputs = Inputs::gather(&directory, &files, options);
    let keeping = programs.as_ref().zip(inputs.as_ref());
    if let Some((programs, inputs)) = keeping
        && !options.timings
        && let Some(kept) = programs.find(inputs)
        // A disk that lets nothing on it run is found out only here; the build below still works.
        && let Ok(code) = start(&kept.program)
    {
        return Ok(code);
    }
    let scratch = env::temp_dir().join(format!("baryon-run-{}", process::id()));
    fs::create_dir_all(&scratch).map_err(|error| format!("{}: {error}", scratch.display()))?;
    let program = scratch.join(PROGRAM);
    let profile = options.profile;
    let built = compile_files(files, started, root, &program, options, |session, root| {
        session
            .compile_parts(root, profile, parts(profile))
            .map(|modules| (modules, Vec::new()))
    });
    let ran = built.and_then(|built| match built {
        Ok(_) => {
            if let Some((programs, inputs)) = keeping
                && inputs.still_hold(&directory, options)
            {
                programs.keep(inputs, &program);
            }
            start(&program).map_err(|error| format!("{}: {error}", program.display()))
        }
        Err(code) => Ok(code),
    });
    let _ = fs::remove_dir_all(&scratch);
    ran
}

/// The exit status `baryon run` ends with for a program that ended with `status`.
fn exit_code(status: ExitStatus) -> ExitCode {
    let code = status.code().unwrap_or(1);
    ExitCode::from(u8::try_from(code).unwrap_or(1))
}
