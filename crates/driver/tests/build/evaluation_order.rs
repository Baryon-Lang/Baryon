//! Left to right, as the reference promises and Python computes (roadmap 1.9.169, issue #838):
//! keyword arguments in the order they are written, not the parameters' order, and the value
//! of an element store before the element's index.

use super::examples::prints;

/// Each `take` returns one more than the last, so the order of the calls shows in the values.
const PROGRAM: &str = "\
class Counter(Struct):
    n: i64

    def take(self: InOut[Self]) -> i64:
        self.n += 1
        return self.n


def sub(a: i64, b: i64, c: i64 = 100) -> i64:
    return 100 * a + 10 * b + c


def main():
    c = Counter(0)
    print(sub(b=c.take(), a=c.take()))
    print(sub(c=c.take(), a=c.take(), b=c.take()))
    xs = [0, 0, 0, 0]
    d = Counter(0)
    xs[d.take()] = d.take()
    print(xs)
    names = [\"\", \"\", \"\"]
    e = Counter(0)
    names[e.take()] = f\"v{e.take()}\"
    print(names)
    values = Array.zeros(4)
    g = Counter(0)
    values[g.take()] = f64(g.take())
    print(values)
";

#[test]
fn arguments_and_element_stores_run_left_to_right() {
    let expected = "\
310
453
[0, 0, 1, 0]
['', '', 'v1']
[0. 0. 1. 0.]
";
    prints("evaluation_order", PROGRAM, expected).unwrap();
}
