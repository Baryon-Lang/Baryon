//! Building and checking a program made of *sites*, small functions that each move, borrow or drop
//! values of one *kind* (roadmap 1.18.2). The ownership sweep (`ownership.rs`) and the
//! borrowed-value sweep (`borrowed_values.rs`) both make their sites and hand them to
//! [`run_sites`], which drops the ones the compiler refuses and runs the rest under Valgrind.

use super::gpu::on_device;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// A kind of value that owns memory, and how the sweep builds, reads and measures one.
pub(super) struct Kind {
    /// The kind's name, which names its test's scratch package.
    pub(super) name: &'static str,
    /// The type that replaces `ITEM` in the sites.
    pub(super) annotation: &'static str,
    /// An expression for a new value, with `@` where the number it is built from goes.
    pub(super) new: &'static str,
    /// The body of `show(v)`, which reads the value through every pointer it holds, one line per
    /// entry, indented by the test.
    pub(super) show: &'static [&'static str],
    /// The expression `size(v)` returns.
    pub(super) size: &'static str,
}

/// The types and helpers every site uses.
const PRELUDE: &str = include_str!("../fixtures/ownership/prelude.byn");

/// One site: a `# site:` block of a sites file.
pub(super) struct Site {
    /// The name of the function `main` calls.
    pub(super) name: String,
    /// Whether the site does not use `ITEM`, so it runs only in the first kind's program.
    pub(super) once: bool,
    /// The block's text: its comments, helpers and the site function.
    pub(super) text: String,
}

/// The program sweeping `kind` through `sites`, and the first line of each site's block in it,
/// so a build error's line names the site it is in.
fn program(kind: &Kind, sites: &[&Site]) -> (String, Vec<(usize, String)>) {
    let new = |number: &str| kind.new.replace('@', number);
    let mut lines = vec![format!("def show(v: {}):", kind.annotation)];
    lines.extend(kind.show.iter().map(|line| format!("    {line}")));
    lines.extend([
        String::new(),
        String::new(),
        format!("def size(v: {}) -> int:", kind.annotation),
        format!("    return {}", kind.size),
        String::new(),
        String::new(),
        format!("def make(k: int) -> {}:", kind.annotation),
        format!("    return {}", new("k")),
        String::new(),
    ]);
    lines.extend(PRELUDE.lines().map(str::to_owned));
    let mut starts = Vec::with_capacity(sites.len());
    for site in sites {
        lines.extend([String::new(), String::new()]);
        starts.push((lines.len() + 1, site.name.clone()));
        lines.extend(site.text.lines().map(str::to_owned));
    }
    lines.extend([String::new(), String::new(), "def main():".to_owned()]);
    for site in sites {
        lines.push(format!("    print(\"-- {}\")", site.name));
        lines.push(format!("    {}()", site.name));
    }
    lines.push(String::new());
    let text = lines
        .join("\n")
        .replace("ITEM", kind.annotation)
        .replace("NEW1", &new("1"))
        .replace("NEW2", &new("2"))
        .replace("NEW3", &new("3"));
    (text, starts)
}

/// The names of the sites that the build errors in `errors` point into: each `--> main.byn:L:C`
/// line, mapped to the last site starting at or before line `L`.
fn sites_named(errors: &str, starts: &[(usize, String)]) -> Vec<String> {
    let mut named: Vec<String> = Vec::new();
    for line in errors.lines() {
        let Some(location) = line.trim_start().strip_prefix("--> main.byn:") else {
            continue;
        };
        let Some(number) = location
            .split(':')
            .next()
            .and_then(|number| number.parse::<usize>().ok())
        else {
            continue;
        };
        if let Some((_, name)) = starts.iter().rev().find(|(start, _)| *start <= number)
            && !named.contains(name)
        {
            named.push(name.clone());
        }
    }
    named
}

/// The kind whose values are in a GPU's memory.
pub(super) const DEVICE_ARRAY: &str = "device-array";

/// What the prelude's `on_device` asserts, seen where a machine has no GPU. Those pass without
/// running unless `BARYON_REQUIRE_GPU` is set, as it is in CI.
const NO_DEVICE: &str = "this machine has no GPU";

/// Whether Valgrind can run here.
fn valgrind() -> bool {
    Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

/// Builds the program of `all` sites for `kind` in the scratch package `name`, dropping each site
/// the compiler does not build yet, then runs it, under Valgrind where there is one, and checks
/// that every site ran and nothing was read after it was freed, freed twice, read uninitialised
/// or leaked. Returns the names of the sites it dropped.
///
/// # Errors
///
/// Fails when the scratch package cannot be written or a program cannot be started.
///
/// # Panics
///
/// Panics, failing the test, when a site fails or the harness has dropped so many sites that
/// fewer than `minimum` are left: then it, not the compiler, has gone wrong.
pub(super) fn run_sites(
    kind: &Kind,
    name: &str,
    all: &[Site],
    minimum: usize,
) -> io::Result<Vec<String>> {
    let mut kept: Vec<&Site> = all.iter().collect();
    let mut skipped: Vec<String> = Vec::new();
    let directory = package(name, &[])?;
    let source = directory.join("package").join("main.byn");
    std::fs::create_dir_all(directory.join("package"))?;
    let program = loop {
        let (text, starts) = program(kind, &kept);
        std::fs::write(&source, text)?;
        let (output, program) = baryon_build(&directory)?;
        if output.status.success() {
            break program;
        }
        let errors = stderr(&output);
        let named = sites_named(&errors, &starts);
        assert!(
            !named.is_empty(),
            "the `{}` sweep failed outside any site:\n{errors}",
            kind.name
        );
        kept.retain(|site| !named.contains(&site.name));
        skipped.extend(named);
    };
    let checked = valgrind();
    let mut command = if checked {
        let mut command = Command::new("valgrind");
        command
            .args([
                "--quiet",
                "--error-exitcode=99",
                "--leak-check=full",
                "--errors-for-leak-kinds=definite",
                "--show-leak-kinds=definite",
            ])
            .arg(&program);
        command
    } else {
        Command::new(&program)
    };
    if kind.name == DEVICE_ARRAY {
        command = on_device(command)?;
    }
    let ran = command.current_dir(&directory).output()?;
    let printed = String::from_utf8_lossy(&ran.stdout);
    let required = std::env::var_os("BARYON_REQUIRE_GPU").is_some();
    if !required && stderr(&ran).contains(NO_DEVICE) {
        return Ok(skipped);
    }
    assert_eq!(
        ran.status.code(),
        Some(0),
        "the `{}` sweep failed{}:\n{}",
        kind.name,
        if checked { " under Valgrind" } else { "" },
        stderr(&ran)
    );
    let ran_sites: Vec<&str> = printed
        .lines()
        .filter_map(|line| line.strip_prefix("-- "))
        .collect();
    let expected: Vec<&str> = kept.iter().map(|site| site.name.as_str()).collect();
    assert_eq!(
        ran_sites, expected,
        "the `{}` sweep stopped early",
        kind.name
    );
    assert!(
        kept.len() >= minimum,
        "the `{}` sweep built only {} sites; skipped: {skipped:?}",
        kind.name,
        kept.len()
    );
    Ok(skipped)
}
