//! `raise ValueError`, the class of an error with nothing after it, built and run (roadmap
//! 1.7.121.3).

use super::examples::prints;

/// A built-in error, an error of the program with no fields, one whose fields have defaults,
/// and `StopIteration`, which ends a loop.
#[test]
fn a_class_alone_is_raised() {
    let program = r#"
class Lost(Exception):
    pass


class Bad(Exception):
    code: int = 3
    notes: list[str] = ["a", "b"]


class Down(Struct):
    n: int

    def __next__(self: InOut[Self]) -> Raises[int, StopIteration]:
        if self.n == 0:
            raise StopIteration
        self.n -= 1
        return self.n


def step(n: int) -> Raises[int, ValueError | Lost | Bad]:
    if n == 0:
        raise ValueError
    if n == 1:
        raise Lost
    if n == 2:
        raise Bad
    return n


def main():
    for n in Down(2):
        print(n)
    for n in range(4):
        try:
            print(step(n))
        except ValueError as error:
            print("value", len(error.message))
        except Lost:
            print("lost")
        except Bad as error:
            print(error.code, error.notes)
"#;
    prints(
        "raised-classes",
        program,
        "1\n0\nvalue 0\nlost\n3 ['a', 'b']\n3\n",
    )
    .unwrap();
}
