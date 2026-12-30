//! Unit tests of the driver: which queries a session runs, and what the type queries return.

use super::*;
use database::Definition;
use std::sync::{Arc, Mutex};
use syntax::Role;
use types::{Declaration, Mode, Value};

/// A session that records the name of every query it runs, in order.
fn logged() -> (Session, Arc<Mutex<Vec<String>>>) {
    let log = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&log);
    let storage = salsa::Storage::new(Some(Box::new(move |event: salsa::Event| {
        if let salsa::EventKind::WillExecute { database_key } = event.kind {
            sink.lock().unwrap().push(format!("{database_key:?}"));
        }
    })));
    (Session::over(Database { storage }), log)
}

/// Takes the queries run since the last call, keeping only the parse queries.
fn parses(log: &Mutex<Vec<String>>) -> usize {
    let mut log = log.lock().unwrap();
    let count = log.iter().filter(|key| key.starts_with("parse(")).count();
    log.clear();
    count
}

#[test]
fn an_edit_reparses_only_the_edited_file() {
    let (mut session, log) = logged();
    let first = session.add_file("first.byn", "X: Final = 1\n").unwrap();
    session.add_file("second.byn", "Y: Final = 2\n").unwrap();
    assert!(session.check().is_empty());
    // The two files, and the standard library's `builtins`, where `Final` is looked for.
    assert_eq!(parses(&log), 3);

    session.set_text(first, "X: Final = 3\n").unwrap();
    assert!(session.check().is_empty());
    assert_eq!(parses(&log), 1);

    assert!(session.check().is_empty());
    assert_eq!(parses(&log), 0);
}

/// A program that uses a small part of the standard library reads that part and no more
/// (roadmap 2.12): before, every build parsed, resolved and checked all of it.
#[test]
fn a_build_reads_only_the_library_files_it_reaches() {
    let (mut session, log) = logged();
    let program = "from math import sqrt\n\n\ndef main():\n    print(sqrt(2.0))\n";
    session.add_file("main.byn", program).unwrap();
    session.compile(None, Profile::Debug).unwrap();
    let read = parses(&log);
    assert!(read < 20, "read {read} files");
}

/// The standard library has no problem in any file, which is what lets a build skip checking it
/// (decision 0038).
#[test]
fn the_standard_library_checks_clean() {
    let session = Session::new();
    let problems: Vec<String> = session
        .check_library()
        .iter()
        .map(|problem| diagnostics::render(problem, &session).to_string())
        .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n\n"));
}

/// A program compiles to the same text every time, drop flags included (roadmap 1.9.2105): they
/// were numbered in the order of a hash map, which changes from run to run.
#[test]
fn a_program_compiles_to_the_same_text_every_time() {
    let part = |name: &str| {
        format!("    {name} = [total]\n    if total > 3:\n        total += keep({name})\n")
    };
    let program = format!(
        "def keep(xs: Owned[list[int]]) -> int:\n    return len(xs)\n\n\n\
         def main():\n    total = 0\n{}",
        ["a", "b", "c", "d", "e", "f", "g", "h"].map(part).concat()
    );
    let build = || {
        let mut session = Session::new();
        session.add_file("main.byn", program.as_str()).unwrap();
        session.compile(None, Profile::Release).unwrap()
    };
    assert_eq!(build(), build());
}

/// A release build is one module whose functions are private, so LLVM can fit each to its calls
/// (roadmap 2.25). The C runtime calls `main`, and a function that calls itself keeps the
/// linkage that stops `clang` 15 to 17 from judging its body.
#[test]
fn a_release_build_keeps_its_functions_private() {
    let program = "def twice(n: int) -> int:\n    return 2 * n\n\n\n\
                   def down(n: int) -> int:\n    return 0 if n < 1 else down(n - 1)\n\n\n\
                   def main():\n    print(twice(3), down(3))\n";
    let mut session = Session::new();
    session.add_file("main.byn", program).unwrap();
    let module = session.compile(None, Profile::Release).unwrap();
    let definitions: Vec<&str> = module
        .lines()
        .filter(|line| line.starts_with("define "))
        .map(|line| line.split('(').next().unwrap())
        .collect();
    assert_eq!(
        definitions,
        [
            "define internal i64 @main.twice",
            "define weak_odr hidden i64 @main.down",
            "define internal void @main.main",
            "define i32 @main",
        ]
    );
}

#[test]
fn diagnostics_render_from_the_database() {
    let mut session = Session::new();
    session.add_file("physics/bad-name.byn", "").unwrap();
    session.add_file("main.byn", "x = \n").unwrap();
    let rendered: Vec<String> = session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect();
    assert_eq!(
        rendered,
        [
            "error: `physics/bad-name.byn` cannot be imported: `bad-name` is not a valid \
             module name\n = note: module names follow Python's rules for names: letters, \
             digits and underscores, not starting with a digit",
            "error: expected an expression\n --> main.byn:1:5\n  |\n1 | x = \n  |     ^ an expression should be here",
        ]
    );
}

#[test]
fn files_get_ids_in_the_order_they_are_added() {
    let mut session = Session::new();
    let first = session.add_file("a.byn", "").unwrap();
    let second = session.add_file("b.byn", "").unwrap();
    assert_eq!(first.id(&session.database), FileId::from_index(0));
    assert_eq!(second.id(&session.database), FileId::from_index(1));
    assert_eq!(session.file(second.id(&session.database)).name(), "b.byn");
}

#[test]
fn every_use_of_a_name_points_to_its_definition() {
    let mut session = Session::new();
    let nbody = session
        .add_file("nbody.byn", "def step(dt: f64) -> f64:\n    return dt\n")
        .unwrap();
    let main = session
        .add_file(
            "main.byn",
            "from nbody import step\n\n\ndef main():\n    x = 1.0\n    x = step(x)\n",
        )
        .unwrap();
    let database = &session.database;
    let resolution = database.resolve(session.package, main);
    let tree = database.parse(main).tree();
    let text = main.source(database).text();
    let definition_of = |wanted: &str, occurrence: usize| {
        let node = tree
            .nodes()
            .iter()
            .enumerate()
            .filter(|(_, node)| {
                node.kind() == syntax::SyntaxKind::Name
                    && &text[node.start() as usize..node.end() as usize] == wanted
            })
            .nth(occurrence)
            .map(|(index, _)| index)
            .unwrap();
        resolution
            .references()
            .iter()
            .find(|(id, _)| id.index() == node)
            .map(|(_, definition)| definition.clone())
            .unwrap()
    };
    let Definition::Local(first) = definition_of("x", 0) else {
        panic!("`x` is not a local");
    };
    for occurrence in 1..3 {
        assert_eq!(definition_of("x", occurrence), Definition::Local(first));
    }
    let Definition::Item(file, node) = definition_of("step", 1) else {
        panic!("`step` is not an item");
    };
    assert_eq!(file, nbody);
    let nbody_tree = database.parse(nbody).tree();
    assert_eq!(nbody_tree.text(node, nbody.source(database).text()), "step");
}

#[test]
fn declarations_carry_types_and_values() {
    let mut session = Session::new();
    let program = "LATTICE: Final = 8\nN: Final = LATTICE**3\nBOX: Final = LATTICE * 1.5\n\
                   Vec3 = Fixed[f64, (3,)]\n\n\n\
                   def step(atoms: InOut[Array[Vec3, 1]], dt: f64) -> f64:\n    return dt\n";
    let main = session.add_file("main.byn", program).unwrap();
    let database = &session.database;
    let tree = database.parse(main).tree();
    let declaration = |index: usize| {
        let statement = tree.children(tree.root()).nth(index).unwrap();
        let name = tree
            .child(statement, Role::Target)
            .or_else(|| tree.child(statement, Role::Name))
            .unwrap();
        let item = Item::new(database, session.package, main, name);
        &database.declaration(item).declaration
    };
    let show = |ty: types::Type<'_>| ty.display(database).to_string();

    let Declaration::Constant { ty, value } = declaration(1) else {
        panic!("`N` is not a constant");
    };
    assert_eq!(
        (show(*ty), *value),
        ("i64".to_owned(), Some(Value::Integer(512)))
    );
    let Declaration::Constant { ty, value } = declaration(2) else {
        panic!("`BOX` is not a constant");
    };
    let twelve = Some(Value::Float(12.0_f64.to_bits()));
    assert_eq!((show(*ty), *value), ("f64".to_owned(), twelve));
    let Declaration::Alias(vec3) = declaration(3) else {
        panic!("`Vec3` is not an alias");
    };
    assert_eq!(show(*vec3), "Fixed[f64, (3,)]");
    let Declaration::Function(signature) = declaration(4) else {
        panic!("`step` is not a function");
    };
    let parameters: Vec<_> = signature
        .parameters
        .iter()
        .map(|parameter| (parameter.name.as_str(), show(parameter.ty), parameter.mode))
        .collect();
    assert_eq!(
        parameters,
        [
            (
                "atoms",
                "Array[Fixed[f64, (3,)], 1]".to_owned(),
                Mode::InOut
            ),
            ("dt", "f64".to_owned(), Mode::Borrow),
        ]
    );
    assert_eq!(show(signature.returns), "f64");
}

/// The body query records, for one function, the types lowering reads: a literal typed by
/// its context, a conversion, a method on a built-in type, a fallible call and its errors,
/// and the enum member each case tests.
#[test]
fn typed_bodies_record_what_lowering_reads() {
    let mut session = Session::new();
    let program = "class Bad(Exception):\n    pass\n\n\n\
                   class Side(Enum):\n    LEFT = 1\n    RIGHT = 2\n\n\n\
                   def solve(x: f64, scale: f64 = 1.0) -> Raises[f64, Bad]:\n    return x * scale\n\n\n\
                   def run(x: f32, side: Side, values: InOut[list[f64]]) -> Raises[f64, Bad]:\n\
                   \x20   y = x * 2\n\
                   \x20   z = f64(y) + solve(1.0)\n\
                   \x20   values.append(z)\n\
                   \x20   match side:\n\
                   \x20       case Side.LEFT:\n\
                   \x20           return z\n\
                   \x20       case Side.RIGHT:\n\
                   \x20           return -z\n";
    let main = session.add_file("main.byn", program).unwrap();
    let database = &session.database;
    let tree = database.parse(main).tree();
    let text = main.source(database).text();
    let run = tree.children(tree.root()).nth(3).unwrap();
    let name = tree.child(run, Role::Name).unwrap();
    let body = database.body(Item::new(database, session.package, main, name));
    let show = |ty: types::Type<'_>| ty.display(database).to_string();
    let node = |key: &types::Key| tree.text(key.0, text);

    assert!(body.diagnostics.is_empty(), "{:?}", body.diagnostics);
    let literal = body
        .expressions
        .keys()
        .find(|key| tree.kind(key.0) == syntax::SyntaxKind::Integer)
        .copied()
        .unwrap();
    assert_eq!(show(body.expressions[&literal]), "f32");
    let calls: Vec<String> = body
        .calls
        .iter()
        .map(|(key, call)| {
            let arguments: Vec<&str> = call
                .arguments
                .iter()
                .map(|argument| argument.as_ref().map_or("default", node))
                .collect();
            let callee = match &call.callee {
                types::Callee::Function(_) => "function".to_owned(),
                types::Callee::Builtin(name) => name.clone(),
                types::Callee::Conversion(ty) => format!("conversion to {}", show(*ty)),
                other => format!("{other:?}"),
            };
            format!("{}: {callee} {arguments:?}", node(key))
        })
        .collect();
    assert_eq!(
        calls,
        [
            r#"f64(y): conversion to f64 ["y"]"#,
            r#"solve(1.0): function ["1.0", "default"]"#,
            r#"values.append(z): list.append ["values", "z"]"#,
        ]
    );
    let errors: Vec<String> = body
        .errors
        .iter()
        .map(|(key, errors)| {
            let shown: Vec<String> = errors.iter().map(|&ty| show(ty)).collect();
            format!("{}: {shown:?}", node(key))
        })
        .collect();
    assert_eq!(errors, [r#"solve(1.0): ["Bad"]"#]);
    let patterns: Vec<(&str, u32)> = body
        .patterns
        .iter()
        .map(|(key, &position)| (node(key), position))
        .collect();
    assert_eq!(patterns, [("Side.LEFT", 0), ("Side.RIGHT", 1)]);
    let z = body
        .expressions
        .iter()
        .find(|(key, _)| node(key) == "z")
        .map(|(_, &ty)| show(ty));
    assert_eq!(z.as_deref(), Some("f64"));
}

/// Most functions of a small program are the library's, found by following its calls. Every core
/// takes part in making them, and which one finishes first may not show.
#[test]
fn library_functions_have_the_same_text_every_time() {
    let compiled = || {
        let mut session = Session::new();
        let program = "\
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord


def main() -> Raises[None, ValueError]:
    m31 = SkyCoord(10.684 * u.deg, 41.269 * u.deg)
    print(m31.galactic.l)
";
        session.add_file("main.byn", program).unwrap();
        let modules = session.compile_parts(Some("/sim"), Profile::Debug, 4);
        modules.unwrap()
    };
    let first = compiled();
    let functions: usize = (first.iter())
        .map(|module| module.matches("\ndefine ").count())
        .sum();
    assert!(functions > 100, "{functions}");
    for _ in 0..3 {
        assert_eq!(compiled(), first);
    }
}

/// The fast step of a maths function for loops on a GPU ends in one call of its accurate step
/// (issue #3400). A driver copies a function to each place that calls it, and with two calls of
/// this long one Mesa's driver for the processor took twice as long to start a loop.
#[test]
fn accurate_steps_on_a_gpu_are_called_at_one_place() {
    let text = include_str!("../library/gpu_math.byn");
    for step in ["accurate_exp(x)", "accurate_sin(x)"] {
        assert_eq!(text.matches(step).count(), 1, "{step}");
    }
}
