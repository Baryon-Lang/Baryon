//! The fast-escape survey in `bench/applications/fast_escape` (roadmap 4.11.2): its physics held
//! against `lamberthub`, NASA's figures for Voyager 1 and figures worked out by hand, and the
//! program built and run on a small survey.

use super::{Scratch, baryon_build, package, stderr};
use std::fs::read_to_string;
use std::io;
use std::path::PathBuf;
use std::process::{Command, Output};

/// One file of the survey.
macro_rules! source {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!(
                "../../../../bench/applications/fast_escape/",
                $name
            )),
        )
    };
}

/// The modules of the survey.
const MODULES: [(&str, &str); 11] = [
    source!("choices.byn"),
    source!("flight.byn"),
    source!("flyby.byn"),
    source!("lambert.byn"),
    source!("limits.byn"),
    source!("orbit.byn"),
    source!("solar_system.byn"),
    source!("survey.byn"),
    source!("tables.byn"),
    source!("vector.byn"),
    source!("voyager.byn"),
];

/// What `checks.byn` prints when every figure is right.
const CHECKS: &str = include_str!("../fixtures/fast_escape/checks.txt");

/// Builds the package `name` of `main` and the survey's modules, and returns its directory and
/// program.
fn built(name: &str, main: (&str, &str)) -> io::Result<(Scratch, PathBuf)> {
    let files: Vec<_> = MODULES.into_iter().chain([main]).collect();
    let directory = package(name, &files)?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    Ok((directory, program))
}

/// The survey's physics gives the figures of other sources: no launch of today leaves fast enough
/// by itself, and a burn at the Sun takes what the plan says.
#[test]
fn the_survey_keeps_to_known_physics() -> io::Result<()> {
    let checks = include_str!("../fixtures/fast_escape/checks.byn");
    let (_built_in, program) = built("fast-escape-checks", ("main.byn", checks))?;
    let ran = Command::new(program).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), CHECKS);
    Ok(())
}

/// A small survey prints a table for every bound, reading and tier, writes the same flights to its
/// file, and finds the same ones when run again.
#[test]
fn a_small_survey_gives_the_same_tables_twice() -> io::Result<()> {
    let (directory, program) = built("fast-escape", source!("main.byn"))?;
    let survey = |file: &str| -> io::Result<Output> {
        Command::new(&program)
            .args(["--samples", "45000", "--rounds", "2", "--csv", file])
            .current_dir(&directory)
            .output()
    };
    let ran = survey("first.csv")?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let report = String::from_utf8_lossy(&ran.stdout);
    assert!(
        report.starts_with("10000 samples of each layer and tier in 2 rounds, seed 1\n"),
        "{report}"
    );
    assert_eq!(report.matches(" years, tier ").count(), 24, "{report}");
    assert!(
        report.contains("10 years, tier A, flyable today: none; the nearest misses of Voyager 1's"),
        "{report}"
    );
    assert!(
        report.contains("10 years, tier C, exotic: the soonest past Voyager 1's distance on"),
        "{report}"
    );
    survey("second.csv")?;
    let flights = read_to_string(directory.join("first.csv"))?;
    assert!(
        flights.starts_with("years,reading,tier,hit,launch,layer,route,launch_energy,burn,"),
        "{flights}"
    );
    assert_eq!(flights, read_to_string(directory.join("second.csv"))?);
    Ok(())
}
