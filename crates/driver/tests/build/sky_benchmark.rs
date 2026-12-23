//! The `AstroBaryon` benchmark in `bench/astrobaryon` (roadmap 4.2.14.1), built and run on 100
//! inputs: the cases that need no file print the checksums `AstroPy` gives. It had stopped
//! building without a word, as nothing but a person who timed it ever built it (issue #2362,
//! roadmap 1.9.2158).

use super::{baryon_build, package, program_command, stderr};

/// The benchmark program.
const PROGRAM: &str = include_str!("../../../../bench/astrobaryon/main.byn");

/// Each case and the checksum `astropy_cases.py` gives for it at 100 inputs, with `AstroPy` 8.0.3.
const CHECKSUMS: [(&str, f64); 10] = [
    ("angle_parse", 16_691.443_750),
    ("angle_format", 1238.0),
    ("earth", 4950.000_048),
    ("icrs_galactic", 18_803.604_656),
    ("icrs_altaz", 18_137.356_971),
    ("utc_tdb", 6418.504_000),
    ("erfa_era00", 3.078_103_123e+02),
    ("erfa_nut00a", -1.554_924_646e-03),
    ("erfa_dtdb", 1.959_103_231e-03),
    ("erfa_epv00", -4.900_443_104e-01),
];

/// Every case agrees with `AstroPy` to one part in 10⁹, the bound `run.py` holds it to.
#[test]
fn the_sky_benchmark_agrees_with_astropy() {
    let directory = package("sky-benchmark", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    for (case, expected) in CHECKSUMS {
        let run = program_command(&executable)
            .args([case, "100"])
            .output()
            .unwrap();
        assert!(run.status.success(), "{case}: {}", stderr(&run));
        let printed = String::from_utf8_lossy(&run.stdout);
        let checksum: f64 = printed.lines().nth(1).unwrap().parse().unwrap();
        let allowed = 1e-9 * expected.abs().max(1.0);
        assert!(
            (checksum - expected).abs() <= allowed,
            "{case}: {checksum} for {expected}"
        );
    }
}
