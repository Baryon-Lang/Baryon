//! Captures that borrow from a subject the function owns (decision 0032, roadmap 1.7.63): a
//! local variable, an element, a tuple and a value made for the `match`.

use super::examples::prints;

/// Captures of text, lists, structs' fields and tuples' items from every kind of owned subject.
const PROGRAM: &str = r#"class Cat(Struct):
    name: str

class Dog(Struct):
    name: str
    tags: list[str]

def grow(xs: InOut[list[str]]) -> None:
    xs.append("g")

def make(k: i64) -> Cat | Dog:
    if k == 0:
        return Cat(f"cat{k}")
    return Dog(f"dog{k}", [f"t{k}", "u"])

def owned(pet: Owned[Cat | Dog]) -> str:
    match pet:
        case Cat(name=n):
            return n.copy()
        case Dog(tags=ts) as d:
            return ts[0] + d.name

def main() -> None:
    words = [f"a{1}", f"b{2}", f"c{3}"]
    i = 0
    match words[i]:
        case "zz":
            print("no")
        case w:
            i = 2
            print(w, i)
    match words:
        case ws:
            print(len(ws), ws[0])
    words.append("later")
    match make(3):
        case Cat(name=n):
            print(n)
        case Dog(name=n, tags=ts):
            print(n, ts)
    pet = make(0)
    match pet:
        case Cat(name=n) if n == "cat9":
            print("nine")
        case Cat(name=n) if len(n) > 1:
            print("long", n)
        case other:
            print("other")
    pet = make(5)
    print(owned(pet))
    match (f"p{1}", 3):
        case (s, 4):
            print("four", s)
        case (s, k):
            print(s, k)
    for word in words:
        match word.upper():
            case "A1":
                continue
            case "LATER":
                break
            case up:
                kept = up.copy()
                print(kept, up)
    match words[1:]:
        case rest:
            match rest[0]:
                case first:
                    print(first, rest)
    x: str | None = f"o{1}"
    match x:
        case None:
            print("none")
        case text:
            print(text)
            loud = text + "!"
            print(loud)
    x = None
    print(x is None)
"#;

/// The captures read their part in place, and every subject is whole after its `match`.
#[test]
fn captures_borrow_from_owned_subjects() {
    prints(
        "match-captures",
        PROGRAM,
        "\
a1 2
3 a1
dog3 ['t3', 'u']
long cat0
t5dog5
p1 3
B2 B2
C3 C3
b2 ['b2', 'c3', 'later']
o1
o1!
True
",
    )
    .unwrap();
}
