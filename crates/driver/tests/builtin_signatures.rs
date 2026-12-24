//! Every function a standard-library file declares with `@builtin` (decision 0072) against the
//! runtime's function of that name. Nothing else compares the two: a wrong type on either side
//! would build, and read or write memory that is not the program's.
//!
//! Both signatures are read from the source, the runtime's from the file of
//! `crates/runtime/src/abi/` named like the module. A pointer is followed to the struct it points
//! to, whose fields say which `str` or `Array` it is.

use std::io;
use std::path::Path;

/// The text between the first `start` after `from` and the next `end`.
fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let after = &text[text.find(start)? + start.len()..];
    after.get(..after.find(end)?)
}

/// `text` cut at each comma outside brackets, without empty pieces or the spaces around them.
fn pieces(text: &str) -> Vec<&str> {
    let mut depth = 0;
    text.split(|letter| {
        match letter {
            '[' => depth += 1,
            ']' => depth -= 1,
            _ => {}
        }
        letter == ',' && depth == 0
    })
    .map(str::trim)
    .filter(|piece| !piece.is_empty())
    .collect()
}

/// The type after the colon of the parameter or field `piece`.
fn type_of(piece: &str) -> &str {
    piece
        .split_once(':')
        .map_or(piece, |(_, written)| written)
        .trim()
}

/// Each `@builtin` function of `library`: its name without the leading underscore, and the types
/// of its parameters followed by its result's.
fn declared(library: &str) -> Vec<(String, Vec<String>)> {
    library
        .split("\n@builtin\ndef ")
        .skip(1)
        .filter_map(|definition| {
            let (name, _) = definition.split_once('(')?;
            let parameters = between(definition, "(", ") ->")?;
            let result = between(definition, ") ->", ":\n")?;
            let types = pieces(parameters)
                .into_iter()
                .map(type_of)
                .chain([result.trim()])
                .map(str::to_owned)
                .collect();
            Some((name.trim_start_matches('_').to_owned(), types))
        })
        .collect()
}

/// How `@builtin` writes the type `written` of the runtime's file `runtime`, or `written` with a
/// mark for a type that nothing in Baryon stands for.
fn baryon_type(runtime: &str, written: &str) -> String {
    let unknown = || format!("{written}, which no declaration can name");
    let (pointee, changed) = match written {
        "i64" => return "int".to_owned(),
        "u64" | "f64" => return written.to_owned(),
        _ => match (
            written.strip_prefix("*const "),
            written.strip_prefix("*mut "),
        ) {
            (Some(name), _) => (name, false),
            (_, Some(name)) => (name, true),
            _ => return unknown(),
        },
    };
    let opening = format!("#[repr(C)]\n#[derive(Debug)]\npub struct {pointee} {{");
    let Some(body) = between(runtime, &opening, "\n}") else {
        return unknown();
    };
    let fields: String = body
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect();
    let fields: Vec<&str> = pieces(&fields).into_iter().map(type_of).collect();
    let prefix = if changed { "*mut " } else { "*const " };
    let held = match fields.as_slice() {
        ["*const u8", "u64"] => Some("str".to_owned()),
        [data, "i64", "i64"] => data
            .strip_prefix(prefix)
            .map(|element| format!("Array[{element}, 1]")),
        [data, lengths, strides] if lengths == strides => data
            .strip_prefix(prefix)
            .zip(between(lengths, "[i64; ", "]"))
            .map(|(element, rank)| format!("Array[{element}, {rank}]")),
        _ => None,
    };
    match held {
        Some(held) if changed => format!("InOut[{held}]"),
        Some(held) => held,
        None => unknown(),
    }
}

/// The types of the parameters and the result of the function `name` of the runtime's file
/// `runtime`, as `@builtin` writes them, or `None` when it exports none.
fn implemented(runtime: &str, name: &str) -> Option<Vec<String>> {
    let signature = ["", "unsafe "].into_iter().find_map(|safety| {
        let opening = format!("#[unsafe(no_mangle)]\npub {safety}extern \"C\" fn {name}(");
        between(runtime, &opening, " {\n")
    })?;
    let (parameters, result) = signature.rsplit_once(')')?;
    let mut types: Vec<String> = pieces(parameters)
        .into_iter()
        .map(|parameter| baryon_type(runtime, type_of(parameter)))
        .collect();
    types.push(match result.trim().strip_prefix("-> ") {
        Some(result) => baryon_type(runtime, result),
        None => "None".to_owned(),
    });
    Some(types)
}

/// What differs between the declarations of `library`, the module `module`, and the runtime's
/// file `runtime`: a line for each function that does not match.
fn differences(module: &str, library: &str, runtime: &str) -> Vec<String> {
    declared(library)
        .into_iter()
        .filter_map(|(name, declared)| {
            let name = format!("baryon_rt_{module}_{name}");
            match implemented(runtime, &name) {
                Some(implemented) if implemented == declared => None,
                Some(implemented) => Some(format!("{name}: {declared:?} is {implemented:?}")),
                None => Some(format!("{name}: the runtime has none")),
            }
        })
        .collect()
}

/// The text of `path`, from the `crates` directory.
fn read(path: &str) -> io::Result<String> {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
}

/// Every declaration of the standard library has the types of the runtime's function, and none
/// is written in a way this test does not see.
#[test]
fn every_declaration_matches_the_runtime() -> io::Result<()> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("library");
    let mut checked = 0;
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        let library = std::fs::read_to_string(&path)?;
        let marks = library
            .lines()
            .filter(|line| line.trim_start().starts_with("@builtin"))
            .count();
        if marks == 0 {
            continue;
        }
        let module = path.file_stem().unwrap_or_default().to_string_lossy();
        let runtime = read(&format!("runtime/src/abi/{module}.rs"))?;
        assert_eq!(declared(&library).len(), marks, "{module}");
        assert_eq!(
            differences(&module, &library, &runtime),
            Vec::<String>::new()
        );
        checked += marks;
    }
    assert!(checked > 0);
    Ok(())
}

/// The comparison sees each way to differ: another number, one more parameter, another element
/// or rank, a lent array that is written to, another result, and a name the runtime lacks.
#[test]
fn a_difference_is_found() -> io::Result<()> {
    let library = read("driver/library/window.byn")?;
    let runtime = read("runtime/src/abi/window.rs")?;
    for (right, wrong) in [
        (
            "def _open(title: str, width: int,",
            "def _open(title: str, width: f64,",
        ),
        (
            "def _close(handle: int)",
            "def _close(handle: int, now: int)",
        ),
        (
            "picture: Array[u8, 3], left: int, top: int) -> int:\n    \"\"\"Draws",
            "picture: Array[u16, 3], left: int, top: int) -> int:\n    \"\"\"Draws",
        ),
        (
            "numbers: InOut[Array[f64, 1]]",
            "numbers: InOut[Array[f64, 2]]",
        ),
        ("numbers: InOut[Array[f64, 1]]", "numbers: Array[f64, 1]"),
        (
            "def _scale(handle: int) -> f64",
            "def _scale(handle: int) -> int",
        ),
        ("def _scale(", "def _scales("),
    ] {
        assert!(library.contains(right), "{right}");
        let changed = library.replace(right, wrong);
        assert_eq!(
            differences("window", &changed, &runtime).len(),
            1,
            "{wrong}"
        );
    }
    Ok(())
}
