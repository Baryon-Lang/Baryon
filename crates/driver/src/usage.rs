//! How to call `baryon`: the text `--help` prints, and what a wrong call prints instead of it.
//!
//! A newcomer meets this text first, so each command has a line of its own and says what it
//! does, and a call that is nearly right gets the form of the command it names rather than
//! the whole list.

use diagnostics::nearest;
use std::path::Path;

/// One command: its name, what follows the name, and what it does.
struct Usage {
    /// The word after `baryon`.
    name: &'static str,
    /// Its options and arguments, as the reference writes them.
    form: &'static str,
    /// What it does, in a line.
    purpose: &'static str,
}

/// Every command that has arguments of its own, in the order the reference lists them.
const COMMANDS: [Usage; 7] = [
    Usage {
        name: "check",
        form: " <directory>",
        purpose: "report a program's errors without building it",
    },
    Usage {
        name: "build",
        form: " [--release] [--blas] [--timings] [-W error] <directory> <output>",
        purpose: "compile a program into the executable <output>",
    },
    Usage {
        name: "run",
        form: " [--release] [--blas] [--timings] [-W <filter>] <directory> [-- <argument>...]",
        purpose: "build a program and run it",
    },
    Usage {
        name: "test",
        form: " [--release] [--blas] [--timings] [-W <filter>] [-k <text>] <directory>",
        purpose: "run a program's @test functions",
    },
    Usage {
        name: "watch",
        form: " [--release] [--blas] [--run] <directory> <output>",
        purpose: "build a program again each time one of its files is saved",
    },
    Usage {
        name: "doc",
        form: " <directory> <output>",
        purpose: "write a program's documentation as Markdown",
    },
    Usage {
        name: "lsp",
        form: "",
        purpose: "serve an editor",
    },
];

/// The lines after the commands: what a directory is, and what the options do.
const DETAILS: &str = "\
<directory> is the folder that holds main.byn; inside it, write a dot: baryon run .

  --release    optimize the program: slower to build, faster to run
  --blas       multiply matrices with the system's BLAS library
  --timings    print how long each stage of the build took
  --run        run the program after each build
  -W <filter>  add a warnings filter, as Python's -W does
  -k <text>    run only the tests whose name contains <text>
  <argument>   everything after -- goes to the program, as its sys.argv[1:]
  --version    print the release";

/// The text `baryon --help` prints: each command's form, what each does, and the options.
pub(crate) fn help() -> String {
    let forms: Vec<String> = COMMANDS.iter().map(form).collect();
    let purposes: Vec<String> = COMMANDS
        .iter()
        .map(|command| format!("  {:<11}  {}", command.name, command.purpose))
        .collect();
    format!(
        "usage: {}\n\n{}\n\n{DETAILS}",
        forms.join("\n       "),
        purposes.join("\n")
    )
}

/// The usage of the command called `name` when `flag` asks for it, as in `baryon run --help`: its
/// form and what it does. `None` for another argument or no such command.
pub(crate) fn help_of(name: &str, flag: &str) -> Option<String> {
    if flag != "--help" && flag != "-h" {
        return None;
    }
    let command = COMMANDS.iter().find(|command| command.name == name)?;
    Some(format!("usage: {}\n\n{}", form(command), command.purpose))
}

/// What a call with `arguments` that fit no command prints: which of them is wrong, where one is,
/// with the form of the command it names, or that there is no such command, with how to run the
/// program when it names one, or the whole of [`help`] when it names nothing.
pub(crate) fn wrong(arguments: &[String]) -> String {
    let Some(first) = arguments.first() else {
        return help();
    };
    if let Some(command) = COMMANDS.iter().find(|command| command.name == first) {
        let rest = &arguments[1..];
        return match wrong_option(command, rest).or_else(|| word_too_many(command, rest)) {
            Some(what) => format!("{what}\nusage: {}", form(command)),
            None => format!("usage: {}", form(command)),
        };
    }
    let what = if first.starts_with('-') {
        "option"
    } else {
        "command"
    };
    let path = Path::new(first);
    if path.exists() {
        return format!(
            "there is no {what} `{first}`; to run a program, write `baryon run {}`",
            directory_of(path)
        );
    }
    // An option before the command: the same words with the command first.
    let named = |word: &&String| COMMANDS.iter().any(|command| command.name == **word);
    if let Some(name) = arguments.iter().skip(1).find(named)
        && first.starts_with('-')
    {
        let rest = arguments.iter().filter(|word| *word != name);
        let words: Vec<&str> = std::iter::once(name)
            .chain(rest)
            .map(String::as_str)
            .collect();
        return format!(
            "an option comes after the command: `baryon {}`",
            words.join(" ")
        );
    }
    let near = nearest(first, COMMANDS.iter().map(|command| command.name));
    if let Some(name) = near {
        return format!("there is no {what} `{first}`; did you mean `baryon {name}`?");
    }
    format!("there is no {what} `{first}`\n{}", help())
}

/// Whether a word after the command called `name` is an option it does not take, which is never
/// the name of a folder: the message of [`wrong`], or `None`.
pub(crate) fn unknown_option(arguments: &[String]) -> Option<String> {
    let first = arguments.first()?;
    let command = COMMANDS.iter().find(|command| command.name == first)?;
    wrong_option(command, &arguments[1..]).map(|_| wrong(arguments))
}

/// What is wrong with the first of `words` that looks like an option and is no file: `command` does
/// not take it, it lacks what follows it, or it stands twice. The options that the command does
/// take were removed from `words` before.
fn wrong_option(command: &Usage, words: &[String]) -> Option<String> {
    let (at, word) = words
        .iter()
        .enumerate()
        .find(|(_, word)| word.starts_with('-') && word.len() > 1 && !Path::new(word).exists())?;
    if words.len() == 1 && (word == "--help" || word == "-h") {
        return None;
    }
    let name = command.name;
    let options = options(command);
    if let Some((_, value)) = options.iter().find(|(option, _)| option == word) {
        return Some(match (value, words.get(at + 1)) {
            (Some(value), None) => format!("`{word}` needs {value} after it"),
            (Some("error"), Some(given)) => {
                format!("`baryon {name}` takes `{word} error` alone, not `{word} {given}`")
            }
            _ => format!("`{word}` stands there twice"),
        });
    }
    if name == "build" && word == "-o" {
        return Some("there is no option `-o`; the program's name comes last".to_owned());
    }
    let near = nearest(word, options.iter().map(|(option, _)| *option));
    Some(match near {
        Some(option) => {
            format!("`baryon {name}` has no option `{word}`; did you mean `{option}`?")
        }
        None => format!("`baryon {name}` has no option `{word}`"),
    })
}

/// The options in `command`'s form, each with what follows it, such as `<filter>`.
fn options(command: &Usage) -> Vec<(&'static str, Option<&'static str>)> {
    command
        .form
        .split('[')
        .filter_map(|part| part.split_once(']'))
        .map(|(part, _)| match part.split_once(' ') {
            Some((option, value)) => (option, Some(value)),
            None => (part, None),
        })
        .filter(|(option, _)| *option != "--")
        .collect()
}

/// What is wrong when `command` is given more `words` than it takes, none of them an option: for
/// `run`, that the program's own arguments come after `--`.
fn word_too_many(command: &Usage, words: &[String]) -> Option<String> {
    // The form names the folder, and for some commands the output, outside of brackets.
    let taken = command
        .form
        .split(' ')
        .filter(|word| *word == "<directory>" || *word == "<output>")
        .count();
    let more = words.get(taken..).filter(|more| !more.is_empty())?;
    if command.name == "run" {
        return Some(format!(
            "`{}` is no part of the command; what the program is to get comes after `--`: \
             `baryon run {} -- {}`",
            more[0],
            words[0],
            more.join(" ")
        ));
    }
    Some(format!("`{}` is one word too many", more[0]))
}

/// The error for `path`, given where a command takes a program's directory, which does not exist,
/// with the folder beside it whose name is close.
pub(crate) fn no_directory(path: &Path) -> String {
    let said = format!("there is no folder {}", path.display());
    let Some(wanted) = path.file_name().map(|name| name.to_string_lossy()) else {
        return said;
    };
    let around = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let folders: Vec<String> = std::fs::read_dir(around)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    match nearest(&wanted, folders.iter().map(String::as_str)) {
        Some(name) => format!(
            "{said}; did you mean `{}`?",
            path.with_file_name(name).display()
        ),
        None => said,
    }
}

/// The error for `path`, a file, given where a command takes a program's directory.
pub(crate) fn not_a_directory(path: &Path) -> String {
    format!(
        "{} is a file; name the folder that holds it instead: `{}`",
        path.display(),
        directory_of(path)
    )
}

/// The directory to give for `path`: itself, or the one that holds it when it is a file, which
/// is `.` for a file named on its own.
fn directory_of(path: &Path) -> String {
    if !path.is_file() {
        return path.display().to_string();
    }
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.display().to_string(),
        _ => ".".to_owned(),
    }
}

/// How `command` is written, with its options and arguments.
fn form(command: &Usage) -> String {
    format!("baryon {}{}", command.name, command.form)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_called_wrongly_shows_its_own_form() {
        let arguments = ["doc".to_owned()];
        assert_eq!(wrong(&arguments), "usage: baryon doc <directory> <output>");
    }

    #[test]
    fn a_command_asked_for_help_says_what_it_does() {
        assert_eq!(
            help_of("doc", "--help").as_deref(),
            Some(
                "usage: baryon doc <directory> <output>\n\nwrite a program's documentation as \
                 Markdown"
            )
        );
        assert_eq!(help_of("doc", "heat"), None);
        assert_eq!(help_of("heat", "--help"), None);
    }

    #[test]
    fn a_file_is_answered_with_the_folder_that_holds_it() {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/package/main.byn");
        let folder = file.parent().unwrap().display().to_string();
        assert_eq!(directory_of(&file), folder);
        assert_eq!(directory_of(Path::new(&folder)), folder);
    }
}
