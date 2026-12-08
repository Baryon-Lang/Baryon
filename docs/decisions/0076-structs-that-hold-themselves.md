# 0076. A struct may hold itself through a `list`, a `dict` or `T | None`, never by value

Status: Accepted
Date: 2026-12-08
Roadmap: 1.9.159

## Context

A tree whose node keeps its children, or a linked list whose node keeps the next one, is a
struct that holds itself:

```python
class Node(Struct):
    value: f64
    kids: list[Node]


class Link(Struct):
    name: str
    next: Link | None
```

Before this record, the checker accepted such a struct, and `baryon build` overflowed the
compiler's own stack on it, with no diagnostic (issue #828, found by the bug hunt before 0.4.0).
The backend writes a value's drop inline, one type inside another: a `Node`'s drop drops its
list, whose elements are `Node`s, without end. A `T | None` stores its `T` inline, so a `Link`
that holds a `Link | None` would also be infinitely large. A struct that holds itself by value,
`next: Node`, passed the checker too.

The chief designer chose on 2026-12-07 at 18:17 UTC to support these structs in 0.4.0 (card
101, "Support them in 0.4.0"): `list`, `dict` and `T | None` may hold the struct, the drop is
one function per type, and holding the struct by value stays an error. The card stated the
rule, so the answer approves it.

## Decision

1. **The rule.** A struct may hold itself, directly or through other structs, through a `list`,
   a `dict` or a `T | None`. Holding itself any other way, as a field, a tuple's item, a `Fixed`
   array's element or a union's member, is a compile error at the class, naming the field the
   cycle starts from:

   ```text
   error: `Node` contains itself, so it would be infinitely large
    --> main.byn:1:7
     |
   1 | class Node(Struct):
     |       ^^^^
     = note: through the field `next`; hold it through a `list`, a `dict` or `Node | None` instead
   ```

2. **One function per type.** The drop of a struct that holds itself is written once, as a
   function that calls itself for the structs inside, and every place that drops one calls it.
   `print` of one is written the same way.

## Consequences

- A `T | None` whose `T` is a struct that holds itself cannot keep its `T` inline. It is one
  pointer to the `T` on the heap, null for `None` (the memory layouts in `types::layout`). Every
  other `T | None` keeps its layout. Building a present one allocates once, and dropping it
  frees that allocation; the `T` inside moves out of it without a copy.
- A struct declared `Copy` is copied by its bits (card 100), so it cannot hold itself: two
  copies of its `T | None` would free one allocation twice. That is an error at the class. A
  `Copy` struct holding itself through a `list` or a `dict` was already one, at the field.
- Each compiled function that drops or prints such a struct gets its own copy of the function,
  since the module is assembled from functions compiled apart.
- The ownership sweep gains three kinds, a tree, a linked list and a boxed `T | None`, and runs
  them through every site under Valgrind.

## Alternatives

- **A compile error in 0.4.0, support later** (card 101's recommended option): ships a
  language without trees and linked lists for one more release.
- **Box every `T | None`**: one allocation for every optional, numbers included, where only the
  optionals of structs that hold themselves need one.
- **Let the program mark the box, as Rust's `Box[T]`**: a new type to learn for something the
  compiler can see by itself.
