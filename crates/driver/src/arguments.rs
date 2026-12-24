//! Reading the command line's options: the flags `build`, `run`, `test` and `watch` take
//! anywhere after the command, `-k` for `test`, `-W` for `run` and `test`, which reaches
//! the program as its `BARYON_WARNINGS` environment variable, and what follows `--`, which `run`
//! hands to the program.

use std::env;
use std::process::Command;

/// The option that adds a warnings filter for the program `run` or `test` runs, as Python's
/// `-W` does (decision 0082).
const WARNINGS: &str = "-W";

/// The option that makes `test` run only the tests whose name contains the text after it, as
/// pytest's `-k` does at its simplest (roadmap 2.4.3).
const FILTER: &str = "-k";

/// What separates the options of `run` from the arguments of the program it runs, as in
/// `cargo run -- <argument>` (roadmap 1.7.86).
const PROGRAM_ARGUMENTS: &str = "--";

/// Removes the first `--` and everything after it from `arguments` when the command is `run`, and
/// returns what followed it, for the program's `sys.argv[1:]`. Later `--`s are the program's own.
/// Any other command keeps them, so they are reported as wrong usage.
pub(crate) fn take_program_arguments(arguments: &mut Vec<String>) -> Vec<String> {
    if arguments.first().is_none_or(|command| command != "run") {
        return Vec::new();
    }
    let separator = arguments
        .iter()
        .position(|argument| argument == PROGRAM_ARGUMENTS);
    let Some(at) = separator else {
        return Vec::new();
    };
    let given = arguments.split_off(at + 1);
    arguments.pop();
    given
}

/// Removes every `flag` from `arguments` and says whether there was one, when `builds`, the
/// command being `build`, `run` or `test`; otherwise leaves `arguments` alone and says no, so a
/// flag given to another command is reported as wrong usage.
pub(crate) fn take_flag(arguments: &mut Vec<String>, builds: bool, flag: &str) -> bool {
    if builds && arguments.iter().any(|argument| argument == flag) {
        arguments.retain(|argument| argument != flag);
        true
    } else {
        false
    }
}

/// Removes `-k <text>` from `arguments` when the command is `test`, and returns the text: the
/// part of a test's name that picks it. Any other command keeps the option, so it is reported
/// as wrong usage; so is a `-k` given twice or with nothing after it.
pub(crate) fn take_filter(arguments: &mut Vec<String>) -> Option<String> {
    if arguments.first().is_none_or(|command| command != "test") {
        return None;
    }
    let at = arguments.iter().position(|argument| argument == FILTER)?;
    if at + 1 >= arguments.len() || arguments[at + 2..].contains(&FILTER.to_owned()) {
        return None;
    }
    let text = arguments.remove(at + 1);
    arguments.remove(at);
    Some(text)
}

/// Removes each `-W <filter>` from `arguments` when the command is `run` or `test`, and
/// returns the value the program's `BARYON_WARNINGS` gets: the filters already in it, then
/// these, joined by commas; `None` when there are none to add. Any other command keeps the
/// option, so it is reported as wrong usage; so is a `-W` with nothing after it.
pub(crate) fn take_warnings(arguments: &mut Vec<String>) -> Option<String> {
    if arguments
        .first()
        .is_none_or(|command| command != "run" && command != "test")
    {
        return None;
    }
    let mut filters: Vec<String> = env::var("BARYON_WARNINGS")
        .ok()
        .filter(|value| !value.is_empty())
        .into_iter()
        .collect();
    let mut added = false;
    while let Some(at) = arguments.iter().position(|argument| argument == WARNINGS) {
        if at + 1 >= arguments.len() {
            break;
        }
        filters.push(arguments.remove(at + 1));
        arguments.remove(at);
        added = true;
    }
    added.then(|| filters.join(","))
}

/// Removes each `-W error` from `arguments` when the command is `build`, and says whether
/// there was one: it makes every compiler warning, a call of a `@deprecated` function among
/// them, an error (decision 0082). Any other `-W` given to `build` stays, so it is reported as
/// wrong usage.
pub(crate) fn take_build_errors(arguments: &mut Vec<String>) -> bool {
    if arguments.first().is_none_or(|command| command != "build") {
        return false;
    }
    let mut found = false;
    while let Some(at) = arguments
        .windows(2)
        .position(|pair| pair[0] == WARNINGS && pair[1] == "error")
    {
        arguments.drain(at..at + 2);
        found = true;
    }
    found
}

/// `command` with `BARYON_WARNINGS` set to `warnings` when there are filters to give it, for
/// `-W`.
pub(crate) fn with_warnings<'command>(
    command: &'command mut Command,
    warnings: Option<&str>,
) -> &'command mut Command {
    if let Some(warnings) = warnings {
        command.env("BARYON_WARNINGS", warnings);
    }
    command
}
