//! The trail of an error: where it was raised and the calls it left on its way to `main`, which a
//! debug build prints when nothing catches it, as Python's traceback does.
//!
//! An error is a value that a function returns, so when it reaches `main` the calls it came
//! through are over and no stack holds them. Compiled code notes each step instead: the `raise`
//! ([`raised`], or [`started`] when the function goes on for a while), and each call the error
//! leaves ([`passed`]). A step is written into a ring of [`STEPS`] steps that each thread has, so
//! noting allocates nothing, frees nothing and takes a few stores; names and lines are only read
//! when the trail is printed ([`report`]).
//!
//! Each step knows the one before it by number, so a trail is found again whatever other errors
//! were raised and caught meanwhile: a bare `raise` goes on with the trail of the error it
//! holds. A [`Trail`] also carries where it started. When the ring has moved on over the middle
//! of a long one, the report says how many calls it leaves out, and still ends at the first
//! `raise`.

use crate::Location;
use crate::backtrace::{self, Frame};
use std::cell::Cell;
use std::io::Write;

/// How many steps a thread keeps. A trail longer than this loses its middle, of which the report
/// would show only the ends anyway.
const STEPS: usize = 256;

/// One place an error passes: a location and the function it is in. Compiled code writes each as
/// a constant.
///
/// # Invariant
///
/// `location` is valid, and `function` and `directory` name as many readable bytes as their
/// lengths say, all for the program's life.
#[repr(C)]
#[derive(Debug)]
pub struct Site {
    /// The `raise` or the call.
    location: *const Location,
    /// The function's symbol, such as `main.pick`.
    function: *const u8,
    /// How many bytes it has.
    function_length: usize,
    /// The directory the location's file is relative to, the package's root.
    directory: *const u8,
    /// How many bytes it has.
    directory_length: usize,
}

/// The last step of an error's trail, which compiled code keeps beside the error. All zero for an
/// error with none.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Trail {
    /// The step's number, counted from 1.
    step: u64,
    /// How many steps came before it.
    before: u64,
    /// Where the trail starts: the first `raise`, or the call into the runtime that failed.
    origin: *const Site,
}

/// One step in the ring.
#[derive(Clone, Copy)]
struct Step {
    /// The trail up to and with this step.
    trail: Trail,
    /// The number of the step before, or 0 for the first.
    previous: u64,
    /// Where it is.
    site: *const Site,
}

impl Trail {
    /// No trail.
    pub(crate) const NONE: Self = Self {
        step: 0,
        before: 0,
        origin: std::ptr::null(),
    };
}

impl Step {
    /// A place in the ring that holds no step yet.
    const NONE: Self = Self {
        trail: Trail::NONE,
        previous: 0,
        site: std::ptr::null(),
    };
}

/// A thread's trails.
struct Trails {
    /// The number of the newest step.
    newest: Cell<u64>,
    /// The number of the last step of the error on its way to the caller. Its step is still in the
    /// ring when the caller reads it, since a function raises last of all it does.
    last: Cell<u64>,
    /// The last steps; the step numbered `n` is at `n % STEPS`.
    ring: [Cell<Step>; STEPS],
}

thread_local! {
    /// The thread's trails, all in one place so that a step finds it once.
    static TRAILS: Trails = const {
        Trails {
            newest: Cell::new(0),
            last: Cell::new(0),
            ring: [const { Cell::new(Step::NONE) }; STEPS],
        }
    };
}

impl Trails {
    /// The place in the ring of the step numbered `number`.
    fn at(&self, number: u64) -> &Cell<Step> {
        // The remainder is below `STEPS`, so the conversion always holds.
        &self.ring[usize::try_from(number % STEPS as u64).unwrap_or(0)]
    }

    /// Adds a step at `site` with `before` steps before it, the last of them numbered `previous`,
    /// in the trail that starts at `origin`.
    #[inline]
    fn add(&self, site: *const Site, before: u64, previous: u64, origin: *const Site) -> Trail {
        let step = self.newest.get().wrapping_add(1);
        self.newest.set(step);
        let trail = Trail {
            step,
            before,
            origin,
        };
        self.at(step).set(Step {
            trail,
            previous,
            site,
        });
        trail
    }
}

/// Notes a `raise` at `site` of an error whose trail is `trail`: a new trail starts there when it
/// has none, and otherwise the one it has goes on.
pub(crate) fn raised(site: *const Site, trail: Option<&Trail>) {
    TRAILS.with(|trails| {
        let last = match trail.filter(|trail| trail.step != 0) {
            None => trails.add(site, 0, 0, site).step,
            Some(trail) if trails.at(trail.step).get().trail.step == trail.step => trail.step,
            // The ring has moved on over it: its last step is noted again, for the caller to find.
            Some(trail) => {
                let before = trail.before;
                trails.add(site, before, trail.step, trail.origin).step
            }
        };
        trails.last.set(last);
    });
}

/// Starts the trail of an error that the `raise` at `site` puts aside, for an `except` of the same
/// function to catch or until a `finally` has run, and returns it. An error that has a trail
/// already keeps it. The error is not on its way to the caller yet, so [`raised`] follows if it
/// leaves.
pub(crate) fn started(site: *const Site, trail: Trail) -> Trail {
    if trail.step != 0 {
        return trail;
    }
    TRAILS.with(|trails| trails.add(site, 0, 0, site))
}

/// Notes that an error left the call at `site`, and returns its trail. `noted` says that the
/// callee noted its own part, as a function of the program does; a call into the runtime that
/// failed starts a trail. The trail is also that of the error on its way to the caller, so a
/// function that passes the error straight on need not call [`raised`].
pub(crate) fn passed(site: *const Site, noted: bool) -> Trail {
    TRAILS.with(|trails| {
        let trail = if noted {
            let last = trails.at(trails.last.get()).get().trail;
            trails.add(site, last.before + 1, last.step, last.origin)
        } else {
            trails.add(site, 0, 0, site)
        };
        trails.last.set(trail.step);
        trail
    })
}

/// Prints the trail of the error that reached the end of `main` to standard error, outermost call
/// first, after what the program printed.
pub(crate) fn report() {
    let trail = TRAILS.with(|trails| trails.at(trails.last.get()).get().trail);
    let text = text(trail);
    crate::print::flush();
    #[cfg(feature = "race-check")]
    let _streams = crate::streams::standard_streams();
    // A failed write cannot be reported anywhere.
    let _ = std::io::stderr().lock().write_all(text.as_bytes());
}

/// The lines of the report for `trail`, or nothing for none.
fn text(trail: Trail) -> String {
    let mut sites = Vec::new();
    let mut number = trail.step;
    while number != 0 {
        let step = TRAILS.with(|trails| trails.at(number).get());
        if step.trail.step != number {
            break;
        }
        sites.push(step.site);
        number = step.previous;
    }
    let left_out = (number != 0).then(|| {
        sites.push(trail.origin);
        let length = usize::try_from(trail.before).unwrap_or(usize::MAX);
        length.saturating_add(1).saturating_sub(sites.len())
    });
    // SAFETY: compiled code passes the address of a constant for each step (the promise in the
    // `abi` functions), or null for none.
    #[allow(unsafe_code, reason = "reads the sites compiled code points to")]
    let sites = sites.iter().filter_map(|&site| unsafe { site.as_ref() });
    let written: Vec<(String, String)> =
        sites.map(|site| (site.function(), site.place())).collect();
    let frames: Vec<Frame<'_>> = written
        .iter()
        .rev()
        .map(|(function, location)| Frame { function, location })
        .collect();
    backtrace::render(&frames, left_out.unwrap_or(0))
}

impl Site {
    /// The function's name.
    fn function(&self) -> String {
        // SAFETY: the type's invariant.
        #[allow(unsafe_code, reason = "reads the name compiled code points to")]
        let bytes = unsafe { std::slice::from_raw_parts(self.function, self.function_length) };
        String::from_utf8_lossy(bytes).into_owned()
    }

    /// The file, line and column, with the file as a panic's backtrace writes it: from the
    /// current directory when it is inside it, `./heat/main.byn:5:18`. A library's file is not on
    /// disk, so its name stands alone, `<std>/statistics.byn:91:5`.
    fn place(&self) -> String {
        // SAFETY: the type's invariant.
        #[allow(unsafe_code, reason = "reads the location compiled code points to")]
        let location = unsafe { self.location.as_ref() };
        // SAFETY: the type's invariant.
        #[allow(unsafe_code, reason = "reads the directory compiled code points to")]
        let directory =
            unsafe { std::slice::from_raw_parts(self.directory, self.directory_length) };
        let location = location.map_or_else(String::new, ToString::to_string);
        if location.starts_with('<') {
            return location;
        }
        let path = format!("{}/{location}", String::from_utf8_lossy(directory));
        let current = std::env::current_dir().unwrap_or_default();
        match path.strip_prefix(&*current.to_string_lossy()) {
            Some(rest) if rest.starts_with('/') && rest != path => format!(".{rest}"),
            _ => path,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The site of a line of `main.byn` in the function `name`.
    fn site(name: &'static str, line: u32) -> *const Site {
        let location = Box::leak(Box::new(Location::new("main.byn", line, 5)));
        Box::leak(Box::new(Site {
            location,
            function: name.as_ptr(),
            function_length: name.len(),
            directory: "/heat".as_ptr(),
            directory_length: "/heat".len(),
        }))
    }

    /// The report's lines after the first, each without its file.
    fn lines(trail: Trail) -> Vec<String> {
        let text = text(trail);
        let lines = text.lines().skip(1);
        lines
            .map(|line| line.trim().replace("/heat/main.byn:", ""))
            .collect()
    }

    /// The trail of the error on its way to the caller.
    fn last() -> Trail {
        TRAILS.with(|trails| trails.at(trails.last.get()).get().trail)
    }

    #[test]
    fn a_trail_lists_each_call_and_ends_at_the_raise() {
        raised(site("main.read", 3), None);
        raised(
            site("main.night", 7),
            Some(&passed(site("main.night", 7), true)),
        );
        let end = passed(site("main.main", 11), true);
        assert_eq!(
            text(end),
            "backtrace, most recent call last:\n  main.main at /heat/main.byn:11:5\n  \
             main.night at /heat/main.byn:7:5\n  main.read at /heat/main.byn:3:5\n"
        );
    }

    #[test]
    fn a_call_into_the_runtime_starts_a_trail() {
        raised(site("main.old", 1), None);
        let end = passed(site("main.main", 2), false);
        assert_eq!(lines(end), ["main.main at 2:5"]);
        assert_eq!(text(Trail::NONE), "");
    }

    /// A bare `raise` after another error was raised and caught in the `except` block.
    #[test]
    fn an_error_raised_again_keeps_its_trail() {
        raised(site("main.read", 3), None);
        let first = passed(site("main.main", 5), true);
        raised(site("main.close", 9), None);
        passed(site("main.main", 7), true);
        raised(site("main.main", 8), Some(&first));
        assert_eq!(lines(last()), ["main.main at 5:5", "main.read at 3:5"]);
    }

    /// A `raise` that an `except` of the same function catches, then a bare `raise`.
    #[test]
    fn an_error_put_aside_starts_at_its_raise() {
        let first = started(site("main.read", 3), Trail::NONE);
        raised(site("main.close", 9), None);
        passed(site("main.read", 5), true);
        let first = started(site("main.read", 6), first);
        raised(site("main.read", 7), Some(&first));
        assert_eq!(lines(last()), ["main.read at 3:5"]);
    }

    /// The ring has moved on, over all of the trail or over the middle of a long one.
    #[test]
    fn the_first_raise_is_kept_when_the_ring_moves_on() {
        raised(site("main.read", 3), None);
        let first = passed(site("main.main", 5), true);
        for _ in 0..STEPS {
            raised(site("main.close", 9), None);
        }
        assert_eq!(lines(first), ["[1 call left out]", "main.read at 3:5"]);
        raised(site("main.read", 3), None);
        let down = site("main.down", 4);
        for _ in 0..1_000 {
            raised(down, Some(&passed(down, true)));
        }
        let end = passed(site("main.main", 11), true);
        assert_eq!(
            lines(end),
            [
                "main.main at 11:5",
                "main.down at 4:5",
                "main.down at 4:5",
                "main.down at 4:5",
                "[previous line repeated 252 more times]",
                "[745 calls left out]",
                "main.read at 3:5"
            ]
        );
    }
}
