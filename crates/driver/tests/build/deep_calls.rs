//! Calls that go too deep: a program that calls itself without an end stops with a message and the
//! calls in place of a segmentation fault, on every thread and whatever its functions hold
//! (roadmap 1.9.2177 and 1.9.2178, issues #2677 and #2678).

use super::{BARYON, build_runtime, package, stderr};
use std::fs::{self, File};
use std::io;
use std::process::{Command, Output};
use std::thread;
use std::time::{Duration, Instant};

/// How long a program may run before the test fails: the report itself gives up after 10 seconds,
/// and a machine that runs every other test at once is slow.
const LIMIT: Duration = Duration::from_mins(2);

/// Builds `program` in a debug or a release build and runs it, for [`LIMIT`] at most.
///
/// # Errors
///
/// Fails when a file cannot be written or a program cannot be started, or when it does not end.
fn ran(name: &str, program: &str, release: bool) -> io::Result<Output> {
    build_runtime();
    let name = format!("deep_{name}_{}", if release { "release" } else { "debug" });
    let directory = package(&name, &[("main.byn", program)])?;
    let executable = directory.join("deep");
    let mut command = Command::new(BARYON);
    command.arg("build").args(release.then_some("--release"));
    let built = command
        .arg(directory.join("package"))
        .arg(&executable)
        .output()?;
    assert!(built.status.success(), "{}", stderr(&built));
    // In files, since a program that waits for its reader would never end here.
    let (output, error) = (directory.join("output"), directory.join("error"));
    let mut running = Command::new(&executable)
        .stdout(File::create(&output)?)
        .stderr(File::create(&error)?)
        .spawn()?;
    let start = Instant::now();
    let status = loop {
        if let Some(status) = running.try_wait()? {
            break status;
        }
        if start.elapsed() > LIMIT {
            running.kill()?;
            running.wait()?;
            return Err(io::Error::other(format!("{name} did not end")));
        }
        thread::sleep(Duration::from_millis(10));
    };
    Ok(Output {
        status,
        stdout: fs::read(output)?,
        stderr: fs::read(error)?,
    })
}

/// The report without its numbers of calls and its paths: how many calls fit depends on the
/// size of a frame, and the last line on where in the function the stack ended.
fn report(output: &Output) -> Vec<String> {
    let text = stderr(output);
    let lines = text.lines().map(|line| {
        let line = match line.split_once("[previous line repeated ") {
            Some((before, _)) => format!("{before}[repeated]"),
            None => line.to_owned(),
        };
        match (line.split_once(" at "), line.rsplit_once('/')) {
            (Some((function, _)), Some((_, place))) => format!("{function} at {place}"),
            _ => line,
        }
    });
    let mut lines: Vec<String> = lines.collect();
    let last = lines.pop().unwrap_or_default();
    lines.push(last.split(" at ").next().unwrap_or_default().to_owned());
    lines
}

/// The program's own function is named and listed three times, on the main thread, and what it
/// printed before is there. macOS may leave out the innermost call, as `docs/reference/errors.md`
/// says.
#[test]
fn endless_recursion_is_reported() {
    let program = "\
def down(xs: list[int], n: int) -> int:
    ys = [n]
    below = down(ys, n + 1)
    return below + xs[0] + ys[0]


def main():
    print(\"start\", end=\"\")
    print(down([1], 0))
";
    for release in [false, true] {
        let output = ran("main", program, release).unwrap();
        assert_eq!(output.status.code(), Some(101), "{}", stderr(&output));
        assert_eq!(output.stdout, b"start");
        let mut found = report(&output);
        if cfg!(target_os = "macos") && found.last().is_some_and(|line| line == "  [repeated]") {
            found.push("  main.down".to_owned());
        }
        assert_eq!(
            found,
            [
                "panic: too many nested calls of `main.down`: the stack ran out",
                "backtrace, most recent call last:",
                "  main.main at main.byn:9:11",
                "  main.down at main.byn:3:13",
                "  main.down at main.byn:3:13",
                "  main.down at main.byn:3:13",
                "  [repeated]",
                "  main.down",
            ]
        );
    }
}

/// In a parallel loop, each call holds 8 KB, twice the page below the stack that no thread
/// may touch, and none of it steps over that page.
#[test]
fn large_locals_do_not_step_over_the_guard_page() {
    let program = "\
def fill(depth: int, at: int) -> f64:
    big = Fixed[f64, (32, 32)].zeros()
    big[at, 3] = 1.5
    if depth == 0:
        return big[at, 3]
    return fill(depth - 1, at) + big[at, 3]


def main():
    out = Array.zeros(64, f64)
    for i in prange(64):
        out[i] = fill(DEPTH, 28 + i % 4)
    print(out[0], out[63])
";
    for release in [false, true] {
        let few = ran("few", &program.replace("DEPTH", "10"), release).unwrap();
        assert_eq!(few.stdout, b"16.5 16.5\n", "{}", stderr(&few));
        let endless = program.replace("DEPTH", "1 << 40");
        let output = ran("loop", &endless, release).unwrap();
        assert_eq!(output.status.code(), Some(101), "{}", stderr(&output));
        assert!(output.stdout.is_empty());
        let report = report(&output);
        assert_eq!(
            report[0],
            "panic: too many nested calls of `main.fill`: the stack ran out"
        );
        assert!(
            report.contains(&"  main.fill at main.byn:6:12".to_owned()),
            "{report:?}"
        );
    }
}

/// The stack can end inside `print`, which holds the lock of standard output, and in either of two
/// functions that call each other, whose list loses its middle.
#[test]
fn the_stack_can_end_while_printing() {
    let program = "\
def ping(n: int) -> int:
    print(\"ping\", [n, n + 1], end=\" \")
    return pong(n + 1) + n


def pong(n: int) -> int:
    print([n, n + 1, n + 2])
    return ping(n + 1) * 2


def main():
    print(ping(0))
";
    let output = ran("print", program, false).unwrap();
    assert_eq!(output.status.code(), Some(101), "{}", stderr(&output));
    assert!(
        output
            .stdout
            .starts_with(b"ping [0, 1] [1, 2, 3]\nping [2, 3]")
    );
    let report = report(&output);
    assert!(
        report[0].starts_with("panic: too many nested calls of `main.p"),
        "{report:?}"
    );
    assert_eq!(report[2], "  main.main at main.byn:12:11");
    assert!(report[12].ends_with(" calls left out]"), "{report:?}");
    assert_eq!(report.len(), 2 + 10 + 1 + 10);
}

/// The other threads of a parallel loop go on building text, which they allocate and free, while
/// one thread reports. Iteration 0 goes deep, since the others never end and a machine with three
/// processors would not start the fourth. The stack mostly ends inside `malloc` here, whose lock
/// the thread then holds: on macOS the search for the calls may wait for it, and the message comes
/// without the name.
#[test]
fn the_report_leaves_the_memory_of_other_threads_alone() {
    let program = "\
def deep(words: list[str], n: int) -> int:
    more = [f\"{n} deep\"]
    return deep(more, n + 1) + len(words[0])


def busy(i: int) -> int:
    total = 0
    while True:
        words = [f\"word {i} {k}\" for k in range(50)]
        seen: dict[str, int] = {}
        for word in words:
            seen[word.upper()] = len(word)
        total = (total + len(seen)) % 1000
        if total < 0:
            break
    return total


def main():
    out = Array.zeros(4, i64)
    for i in prange(4):
        out[i] = deep([\"a\"], 0) if i == 0 else busy(i)
    print(out[0])
";
    for release in [false, true] {
        let output = ran("texts", program, release).unwrap();
        assert_eq!(output.status.code(), Some(101), "{}", stderr(&output));
        let first = report(&output).remove(0);
        let nameless = "panic: too many nested calls: the stack ran out";
        if !(cfg!(target_os = "macos") && first == nameless) {
            assert_eq!(
                first,
                "panic: too many nested calls of `main.deep`: the stack ran out"
            );
        }
    }
}

/// Another fault keeps the system's own answer, so that it is not taken for deep calls.
#[cfg(unix)]
#[test]
fn another_fault_is_not_taken_for_deep_calls() {
    use std::os::unix::process::ExitStatusExt as _;
    let program = "\
def far(x: Array[f64, 1], i: int) -> f64:
    with unsafe:
        return x.unchecked[i]


def main():
    print(far(Array.zeros(10), 1 << 40))
";
    let output = ran("other", program, false).unwrap();
    assert!(output.status.signal().is_some(), "{}", stderr(&output));
    assert_eq!(stderr(&output), "");
}
