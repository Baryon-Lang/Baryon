//! `try` with `else` (roadmap 1.7.121.7): the block runs when the body finished with no error,
//! outside the `except` clauses. The expected output is what Python 3 prints for the same
//! program. What the checker says about variables is in `tests/finally_checks.rs`.

use super::examples::prints;

/// `else` after a body that finishes, fails, returns, breaks and continues, with `finally`, with an
/// error of its own, and with values that own memory moved into it and out of it.
#[test]
fn else_runs_when_the_body_finished() {
    let program = r#"
class Oops(Exception):
    text: str


def risky(n: int) -> Raises[str, Oops]:
    if n > 1:
        raise Oops(f"bad {n}")
    return f"ok {n}"


def ordered(n: int):
    try:
        words = [risky(n)]
    except Oops as e:
        print("caught", e.text)
    else:
        words.append("more")
        print("else", words)
    finally:
        print("finally", n)


def raises_in_else(n: int) -> Raises[list[str], Oops]:
    kept = ["kept"]
    try:
        print(risky(0))
    except Oops:
        print("never")
    else:
        kept.append(risky(n))
    return kept


def returns(n: int) -> str:
    try:
        if n == 0:
            return "from the body"
        text = risky(n)
    except Oops as e:
        return e.text
    else:
        return "else " + text


def loops():
    for n in range(5):
        try:
            if n == 0:
                continue
            word = risky(n - 1)
            if n == 4:
                break
        except Oops as e:
            print(e.text)
        else:
            if n == 1:
                continue
            print("else", n, word)
    try:
        while True:
            break
    except Oops:
        print("never")
    else:
        print("after the loop")


def main():
    for n in [1, 2]:
        ordered(n)
        print(returns(n))
        try:
            print(raises_in_else(n))
        except Oops as e:
            print("outside", e.text)
    print(returns(0))
    loops()
"#;
    prints(
        "try-else",
        program,
        "else ['ok 1', 'more']\n\
         finally 1\n\
         else ok 1\n\
         ok 0\n\
         ['kept', 'ok 1']\n\
         caught bad 2\n\
         finally 2\n\
         bad 2\n\
         ok 0\n\
         outside bad 2\n\
         from the body\n\
         else 2 ok 1\n\
         bad 2\n\
         bad 3\n\
         after the loop\n",
    )
    .unwrap();
}
