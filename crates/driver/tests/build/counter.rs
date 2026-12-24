//! `collections.Counter` built and run (roadmap 1.7.94, 1.7.108), against what Python 3.13 prints
//! for the same program, apart from the views Python shows as `dict_items([...])` and Baryon as
//! lists.

use super::examples::prints;

/// Text, integers and tuples counted; a value never seen; the loops, `in`, `del`, `+=` and
/// `most_common`; an empty `Counter` typed by its variable; two added, subtracted and compared.
#[test]
fn counter_counts_as_pythons() {
    prints(
        "counter",
        include_str!("../fixtures/counter/counts.byn"),
        include_str!("../fixtures/counter/counts.txt"),
    )
    .unwrap();
}

/// A `Counter` printed alone, in a list and in an f-string, empty and with equal counts; made from
/// a `dict`, which stays usable; and the smaller and larger counts of two, with counts below 0.
#[test]
fn counter_is_written_as_pythons() {
    prints(
        "counter-text",
        include_str!("../fixtures/counter/text.byn"),
        include_str!("../fixtures/counter/text.txt"),
    )
    .unwrap();
}

/// A generic struct built with no arguments takes its type arguments from a variable, a `return`,
/// an argument and a field, and a type parameter bounded by `Hashable` is a `dict` key whose
/// value is copied in.
const EXPECTED: &str = r#"
from collections import Counter


class Tally[K: Hashable](Struct):
    seen: dict[K, int]
    order: list[K]

    def __init__(self):
        self.seen = {}
        self.order = []

    def add(self: InOut[Self], key: K) -> None:
        if key not in self.seen:
            self.order.append(key.copy())
        self.seen[key] = self.seen.get(key, 0) + 1


class Report(Struct):
    words: Counter[str]


def empty() -> Tally[tuple[int, str]]:
    return Tally()


def size(counts: Counter[int]) -> int:
    return len(counts)


def main():
    tally = empty()
    for n in [1, 2, 1]:
        tally.add((n, f"number {n}"))
    print(tally)
    report = Report(Counter())
    report.words["two words"] += 2
    print(report, size(Counter()))
"#;

#[test]
fn an_empty_generic_struct_takes_the_type_needed() {
    prints(
        "counter-expected",
        EXPECTED.trim_start(),
        "\
Tally(seen={(1, 'number 1'): 2, (2, 'number 2'): 1}, order=[(1, 'number 1'), (2, 'number 2')])
Report(words=Counter({'two words': 2})) 0
",
    )
    .unwrap();
}
