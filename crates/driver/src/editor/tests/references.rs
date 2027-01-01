//! Finding every place a thing is named, and renaming what the checker has to follow.

use super::*;

/// A module of classes, and a main module that uses them in every way a member or a parameter
/// can be named.
const SHAPES: &str = "class Body(Struct):
    mass: f64
    name: str = \"\"

    def push(self, force: f64, time: f64 = 1.0) -> f64:
        return force * time / self.mass


class Ion(Struct):
    body: Embed[Body]
    charge: i64
    mass_number: i64 = 1


class Coin(Struct):
    mass: f64


class Phase(Enum):
    GAS = 1
    LIQUID = 2
";

/// The module that uses `SHAPES`.
const USER: &str = "from shapes import Body, Coin, Ion, Phase
from shapes import Body as Lump


def total(first: Coin, scale: f64) -> f64:
    mass = first.mass
    return scale * mass


def main() -> None:
    body = Body(mass=2.0)
    ion = Ion(body.copy(), charge=1)
    coin = Coin(mass=0.5)
    print(ion.mass, coin.mass, f\"{body.mass:.2f}\", ion.push(1.0, time=2.0))
    print([one.mass for one in [Lump(3.0)]], total(coin, scale=2.0))
    match body:
        case Body(mass=heavy):
            print(heavy, Phase.GAS == Phase.LIQUID)
";

/// A session with both modules, which check without an error.
fn shapes() -> (Session, [File; 2]) {
    let mut session = Session::new();
    let files = [("shapes.byn", SHAPES), ("main.byn", USER)];
    let files = files.map(|(name, text)| session.add_file(name, text).unwrap());
    assert!(session.check().is_empty(), "{:?}", session.check());
    (session, files)
}

/// The lines, `shapes` or `main` and a number, where what `needle` starts with in the module
/// `at`, 0 or 1, is named.
fn lines(needle: &str, at: usize) -> String {
    let (session, files) = shapes();
    let text = [SHAPES, USER][at];
    let offset = u32::try_from(text.find(needle).unwrap()).unwrap();
    let places = session.references(files[at], offset);
    let places = places.iter().map(|span| {
        let source = session.file(span.file());
        let module = source.name().trim_end_matches(".byn");
        format!("{module} {}", source.position(span.start()).line)
    });
    places.collect::<Vec<_>>().join(", ")
}

/// What the package says after `old`, the start of a needle in the module `at`, is renamed to
/// `new`: the changed lines, or why not.
fn renamed(needle: &str, at: usize, new: &str) -> Result<Vec<String>, String> {
    let (mut session, files) = shapes();
    let text = [SHAPES, USER][at];
    let offset = u32::try_from(text.find(needle).unwrap()).unwrap();
    let spans = session.rename(files[at], offset, new)?;
    let mut changed = Vec::new();
    for (file, old) in files.into_iter().zip([SHAPES, USER]) {
        let mut text = old.to_owned();
        for span in spans.iter().rev() {
            if span.file() == session.file_id(file) {
                text.replace_range(span.start() as usize..span.end() as usize, new);
            }
        }
        let lines = text.lines().zip(old.lines());
        changed.extend(
            lines
                .filter(|(new, old)| new != old)
                .map(|(new, _)| new.trim().to_owned()),
        );
        session.set_text(file, text).unwrap();
    }
    assert!(session.check().is_empty(), "{:?}", session.check());
    Ok(changed)
}

#[test]
fn a_field_is_found_through_values_constructors_patterns_and_embedding() {
    // Not `mass` of a `Coin`.
    let places = "shapes 2, shapes 6, main 11, main 14, main 14, main 15, main 17";
    assert_eq!(lines("mass: f64", 0), places);
    assert_eq!(lines("mass=heavy", 1), places);
    assert_eq!(lines("charge", 0), "shapes 11, main 12");
}

#[test]
fn a_parameter_is_found_where_a_call_names_it() {
    assert_eq!(lines("time:", 0), "shapes 5, shapes 6, main 14");
    assert_eq!(lines("scale=", 1), "main 5, main 7, main 15");
}

#[test]
fn methods_enum_members_classes_and_given_names_are_found() {
    assert_eq!(lines("push", 0), "shapes 5, main 14");
    assert_eq!(lines("GAS", 0), "shapes 20, main 18");
    // `Lump` is `Body` under another name.
    assert_eq!(
        lines("Body(Struct)", 0),
        "shapes 1, shapes 10, main 1, main 2, main 2, main 11, main 15, main 17"
    );
    assert_eq!(lines("print", 1), "main 14, main 15, main 18");
    assert_eq!(lines("mass = first", 1), "main 6, main 7");
}

#[test]
fn a_member_is_renamed_wherever_its_class_is_used() {
    assert_eq!(
        renamed("charge", 0, "units").unwrap(),
        ["units: i64", "ion = Ion(body.copy(), units=1)"]
    );
    assert_eq!(
        renamed("push", 0, "kick").unwrap(),
        [
            "def kick(self, force: f64, time: f64 = 1.0) -> f64:",
            "print(ion.mass, coin.mass, f\"{body.mass:.2f}\", ion.kick(1.0, time=2.0))"
        ]
    );
    assert_eq!(
        renamed("GAS", 0, "VAPOUR").unwrap(),
        ["VAPOUR = 1", "print(heavy, Phase.VAPOUR == Phase.LIQUID)"]
    );
}

#[test]
fn a_parameter_is_renamed_with_the_calls_that_name_it() {
    assert_eq!(
        renamed("scale:", 1, "factor").unwrap(),
        [
            "def total(first: Coin, factor: f64) -> f64:",
            "return factor * mass",
            "print([one.mass for one in [Lump(3.0)]], total(coin, factor=2.0))"
        ]
    );
}

#[test]
fn an_import_under_another_name_keeps_that_name() {
    let changed = renamed("Body(Struct)", 0, "Solid").unwrap();
    assert_eq!(changed[3], "from shapes import Solid as Lump");
    assert_eq!(changed.len(), 6);
    assert_eq!(
        renamed("Lump", 1, "Piece").unwrap_err(),
        "`Lump` is this file's own name for `Body`: change it at the import"
    );
}

#[test]
fn a_rename_that_would_miss_or_join_something_is_refused() {
    let refused = |needle: &str, new: &str| renamed(needle, 0, new).unwrap_err();
    assert_eq!(
        refused("push", "name"),
        "`name` is already a member of `Body`"
    );
    assert_eq!(
        refused("charge", "Body"),
        "`Body` already means something else in this class"
    );
    // `ion.charge` would hide the field of the embedded `Body`.
    assert_eq!(
        refused("push", "charge"),
        "`charge` is already a member of `Ion`"
    );
    assert_eq!(
        refused("push", "_push"),
        "`_push` would be private to `shapes.byn`, and `main.byn` uses it"
    );
    assert_eq!(
        refused("push", "__len__"),
        "`__len__` is a name the language calls by itself"
    );
    assert_eq!(
        refused("self", "this"),
        "`self` is the name every method gives its own value"
    );
    assert_eq!(
        refused("force", "time"),
        "`time` is already a name in this function"
    );
}

#[test]
fn what_a_trait_asks_for_is_found_and_not_renamed() {
    let text = "class Shape(Protocol):
    def area(self, scale: f64) -> f64: ...


class Square(Struct, Shape):
    side: f64

    def area(self, scale: f64) -> f64:
        return scale * self.side**2


def twice[T: Shape](shape: T) -> f64:
    return 2.0 * shape.area(scale=1.0)


def main() -> None:
    print(twice(Square(2.0)), Square(1.0).area(scale=3.0))
";
    let mut session = Session::new();
    let file = session.add_file("main.byn", text).unwrap();
    assert!(session.check().is_empty());
    let starts = |needle: &str, occurrence| {
        let places = session.references(file, at(text, needle, occurrence, 0));
        places
            .iter()
            .map(|span| session.file(span.file()).position(span.start()).line)
            .collect::<Vec<_>>()
    };
    assert_eq!(starts("area", 0), [2, 13]);
    assert_eq!(starts("area", 1), [8, 17]);
    assert_eq!(starts("scale", 1), [8, 9, 17]);
    for needle in ["area", "scale"] {
        for occurrence in [0, 1] {
            let refused = session.rename(file, at(text, needle, occurrence, 0), "other");
            assert_eq!(
                refused.unwrap_err(),
                "a trait asks for `area`, and renaming it there and in every class that has it is \
                 not supported yet"
            );
        }
    }
}

#[test]
fn a_place_whose_meaning_is_unknown_stops_a_rename() {
    let text = "class Body(Struct):
    mass: f64


def main() -> None:
    body = Body(2.0)
    print(body.mass, lost.mass)
";
    let mut session = Session::new();
    let file = session.add_file("main.byn", text).unwrap();
    let field = at(text, "mass", 0, 0);
    assert_eq!(session.references(file, field).len(), 2);
    assert_eq!(
        session.rename(file, field, "weight").unwrap_err(),
        "`mass` on line 7 of `main.byn` may mean this or something else, so renaming could miss it"
    );
}

#[test]
fn go_to_definition_follows_a_keyword_and_an_embedded_member() {
    let (session, files) = shapes();
    let defined = |needle: &str| {
        let found = session
            .definition(files[1], at(USER, needle, 0, 0))
            .unwrap();
        let source = session.file(found.file());
        format!("{} {}", source.name(), source.position(found.start()).line)
    };
    assert_eq!(defined("time=2.0"), "shapes.byn 5");
    assert_eq!(defined("charge=1"), "shapes.byn 11");
    assert_eq!(defined("mass, coin"), "shapes.byn 2");
}

#[test]
fn a_field_that_names_a_column_or_a_text_is_not_renamed() {
    let text = "class Star(Struct):
    flux: f64


class Setting(Struct):
    gain: f64


def main() -> None:
    table = DataFrame([Star(1.0), Star(2.0)])
    print(table[\"flux\"].sum(), {\"gain\": Setting(2.0).gain})
";
    let mut session = Session::new();
    let file = session.add_file("main.byn", text).unwrap();
    assert!(session.check().is_empty(), "{:?}", session.check());
    let refused = |name| {
        session
            .rename(file, at(text, name, 0, 0), "other")
            .unwrap_err()
    };
    assert_eq!(
        refused("flux"),
        "`flux` is a column of a data frame, and renaming a column is not supported yet"
    );
    assert_eq!(
        refused("gain"),
        "the text \"gain\" on line 11 of `main.byn` may name this, and renaming would leave it"
    );
}

#[test]
fn a_method_called_on_a_union_is_found_in_every_class_and_not_renamed() {
    let text = "class Square(Struct):
    side: f64

    def area(self, scale: f64) -> f64:
        return scale * self.side**2


class Circle(Struct):
    radius: f64

    def area(self, scale: f64) -> f64:
        return scale * 3.14 * self.radius**2


def main() -> None:
    shapes: list[Square | Circle] = [Square(1.0), Circle(2.0)]
    for shape in shapes:
        print(shape.area(scale=2.0))
";
    let mut session = Session::new();
    let file = session.add_file("main.byn", text).unwrap();
    assert!(session.check().is_empty(), "{:?}", session.check());
    let lines = |needle: &str, occurrence| {
        let places = session.references(file, at(text, needle, occurrence, 0));
        let line = |start| session.file(session.file_id(file)).position(start).line;
        places
            .iter()
            .map(|span| line(span.start()))
            .collect::<Vec<_>>()
    };
    assert_eq!(lines("area", 0), [4, 18]);
    assert_eq!(lines("area", 1), [11, 18]);
    assert_eq!(lines("area", 2), [4, 11, 18]);
    assert_eq!(lines("scale", 0), [4, 5, 18]);
    assert_eq!(lines("scale=", 0), [4, 5, 11, 12, 18]);
    for (needle, occurrence) in [("area", 0), ("area", 2), ("scale", 2)] {
        let refused = session.rename(file, at(text, needle, occurrence, 0), "other");
        assert_eq!(
            refused.unwrap_err(),
            "`area` is called on a union, whose classes must all have it with the same \
             parameters; renaming it in every one is not supported yet"
        );
    }
}
