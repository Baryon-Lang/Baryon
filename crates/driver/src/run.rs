//! `baryon run`: builds a package into a scratch directory and runs it, or runs the program that an
//! earlier run kept when nothing it was built from has changed ([`kept`](crate::kept)).

use crate::arguments::with_warnings;
use crate::kept::{Inputs, PROGRAM, Programs, stamp};
use crate::{BuildOptions, compile_files, package, parts, scratch, warned};
use std::fs;
use std::path::Path;
use std::process::{Child, Command, ExitCode};
use std::time::Instant;

/// Runs `baryon run` on the package rooted at `root`: builds it as `options` say into a scratch
/// directory, printing each stage's time with `--timings`, runs it with `arguments` and the
/// warnings filters `filters`, and returns its exit status. A program ended by a signal, which
/// has no status, gives 1.
///
/// The build is skipped when a kept program was made from exactly the same files, options, compiler
/// and tools. A program just built is kept while it runs. `--timings` always builds, since the
/// times are what it is asked for.
///
/// # Errors
///
/// Fails with a message when the package cannot be built for the reasons [`build`](crate::build)
/// gives, or the program cannot be started.
pub(crate) fn run(
    root: &Path,
    options: BuildOptions,
    (arguments, filters): (&[String], Option<&str>),
) -> Result<ExitCode, String> {
    let started = Instant::now();
    let files = package::read_all(root)?;
    let start =
        |program: &Path| with_warnings(Command::new(program).args(arguments), filters).spawn();
    let programs = Programs::open();
    let directory =
        fs::canonicalize(root).map_err(|error| format!("{}: {error}", root.display()))?;
    let inputs = Inputs::gather(&directory, &files, options);
    let keeping = programs.as_ref().zip(inputs.as_ref());
    let mut shown = false;
    if let Some((programs, inputs)) = keeping
        && !options.timings
        && let Some(kept) = programs.find(inputs)
    {
        warned::show(&kept.warnings);
        shown = true;
        // A disk that lets nothing on it run is found out only here; the build below still works.
        if let Ok(running) = start(&kept.program) {
            return finish(running, &kept.program);
        }
    }
    let mut warnings = String::new();
    let scratch = scratch::create("run")?;
    let program = scratch.path().join(PROGRAM);
    let profile = options.profile;
    let built = compile_files(files, started, root, &program, options, |session, root| {
        session
            .compile_parts(root, profile, parts(profile))
            .map(|modules| {
                warnings = warned::warnings(session);
                if !shown {
                    warned::show(&warnings);
                }
                (modules, Vec::new())
            })
    });
    built.and_then(|built| match built {
        Ok(_) => {
            // The program starts first: a copy on the disk takes 10 ms, more on a slow one, and
            // nobody should wait that long for the first line of output. It could put another file
            // in its own place meanwhile, which must not be kept.
            let as_built = stamp(&program);
            let running =
                start(&program).map_err(|error| format!("{}: {error}", program.display()))?;
            if let Some((programs, inputs)) = keeping
                && inputs.still_hold(&directory, options)
            {
                programs.keep(inputs, (&program, &warnings), as_built.as_deref());
            }
            finish(running, &program)
        }
        Err(code) => Ok(code),
    })
}

/// Waits for `program`, started as `running`, and gives the exit status `baryon run` ends with.
///
/// # Errors
///
/// Fails with a message when the system cannot say how the program ended.
fn finish(mut running: Child, program: &Path) -> Result<ExitCode, String> {
    let status = running
        .wait()
        .map_err(|error| format!("{}: {error}", program.display()))?;
    let code = status.code().unwrap_or(1);
    Ok(ExitCode::from(u8::try_from(code).unwrap_or(1)))
}
