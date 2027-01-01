//! Renaming variables and top-level definitions, and the names a rename refuses.

use super::*;

/// The file name and the start of each span `rename` gives for the last `name` in the
/// file `at` of `files`, renaming it to `new_name`.
fn renamed(
    files: &[(&str, &str)],
    at: usize,
    name: &str,
    new_name: &str,
) -> Result<Vec<(String, u32)>, String> {
    let mut session = Session::new();
    let ids: Vec<_> = files
        .iter()
        .map(|&(path, text)| session.add_file(path, text).unwrap())
        .collect();
    let offset = u32::try_from(files[at].1.rfind(name).unwrap()).unwrap();
    let spans = session.rename(ids[at], offset, new_name)?;
    Ok(spans
        .iter()
        .map(|span| (session.file(span.file()).name().to_owned(), span.start()))
        .collect())
}

/// A variable is renamed where it is assigned and read in its own function, never in
/// another function that has a variable of the same name.
#[test]
fn a_variable_is_renamed_within_its_function() {
    let text = "def f() -> f64:\n    x = 1.0\n    return x\n\n\
                def g() -> f64:\n    x = 2.0\n    x = x + 1.0\n    return x\n";
    let starts = |name: &str| {
        text.match_indices(name)
            .map(|(start, _)| u32::try_from(start).unwrap())
            .filter(|&start| start > 50)
            .map(|start| ("main.byn".to_owned(), start))
            .collect::<Vec<_>>()
    };
    assert_eq!(renamed(&[("main.byn", text)], 0, "x", "y"), Ok(starts("x")));
}

/// A top-level function is renamed at its definition and wherever another module names
/// it, through an import or through the module's name.
#[test]
fn a_function_is_renamed_across_modules() {
    let units = "def gamma(v: f64) -> f64:\n    return v\n";
    let main = "import physics.units\nfrom physics.units import gamma\n\n\
                def main():\n    print(gamma(1.0))\n    print(physics.units.gamma(2.0))\n";
    let found = renamed(
        &[("physics/units.byn", units), ("main.byn", main)],
        1,
        "gamma",
        "lorentz",
    )
    .unwrap();
    let mut expected = vec![("physics/units.byn".to_owned(), 4)];
    expected.extend(
        main.match_indices("gamma")
            .map(|(start, _)| ("main.byn".to_owned(), u32::try_from(start).unwrap())),
    );
    assert_eq!(found, expected);
}

/// A name that is no name, and what the language or its library provides, are refused.
#[test]
fn what_cannot_be_renamed_is_refused() {
    let text = "class Body(Struct):\n    mass: f64\n\n\
                def weigh(b: Body, g: f64) -> f64:\n    return b.mass * g\n";
    let files = [("main.byn", text)];
    assert_eq!(
        renamed(&files, 0, "weigh", "class"),
        Err("`class` is not a name a variable or definition can have".to_owned())
    );
    assert_eq!(
        renamed(
            &[(
                "main.byn",
                "import linalg\n\ndef main():\n    print(linalg.det)\n"
            )],
            0,
            "det",
            "determinant",
        ),
        Err("this name is part of the language or its standard library".to_owned())
    );
    assert_eq!(
        renamed(&files, 0, "weigh", "two words"),
        Err("`two words` is not a name a variable or definition can have".to_owned())
    );
}

/// A new name already taken where the rename reaches is refused: joining two variables, or
/// hiding a builtin, an import or another definition, would change what the program means.
#[test]
fn a_name_already_taken_is_refused() {
    let main = "import math\n\ndef step(x: f64) -> f64:\n    alpha = 1.0\n    beta = 2.0\n    \
                return alpha + beta + math.sqrt(x)\n\n\
                def other() -> f64:\n    gamma = 3.0\n    return gamma\n";
    let files = [("main.byn", main)];
    assert_eq!(
        renamed(&files, 0, "alpha", "beta"),
        Err("`beta` is already a name in this function".to_owned())
    );
    assert_eq!(
        renamed(&files, 0, "alpha", "math"),
        Err("`math` is already a name in this function".to_owned())
    );
    assert_eq!(
        renamed(&files, 0, "alpha", "print"),
        Err("`print` is already a name the language provides".to_owned())
    );
    assert_eq!(
        renamed(&files, 0, "gamma", "alpha").map(|spans| spans.len()),
        Ok(2),
        "a name used only in another function is free"
    );
    assert_eq!(
        renamed(&files, 0, "other", "step"),
        Err("`step` is already a name in `main.byn`".to_owned())
    );
    let units = "def gamma(v: f64) -> f64:\n    return v\n";
    let user = "from units import gamma\n\ndef main():\n    lorentz = 2.0\n    \
                print(gamma(lorentz))\n";
    assert_eq!(
        renamed(
            &[("units.byn", units), ("main.byn", user)],
            0,
            "gamma",
            "lorentz"
        ),
        Err("`lorentz` is already a name in `main.byn`".to_owned())
    );
}
