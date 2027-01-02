# Why a loop is slow

`baryon build --release --remarks` says, for each loop of a program, how it runs in the finished
program, why it does not run faster, and what to change where there is a sure answer. Use it on a
loop that you have timed and found slow
([How do I find the slow part?](../guide/basics/20-fast-programs.md#how-do-i-find-the-slow-part)).

```python
def average(values: Array[f64, 1]) -> f64:
    total = 0.0
    for i in range(len(values)):
        total += values[i]
    return total / len(values)


def largest(values: Array[f64, 1]) -> f64:
    best = values[0]
    for value in values:
        if value > best:
            best = value
    return best


def main():
    values = Array.linspace(0.0, 1.0, 1000001)
    print(average(values), largest(values))
```

```text
$ baryon build --release --remarks table program
main.byn:3: this loop runs 2 elements at a time, but adds to `total` in order, one after another
  = note: `simd(range(...))` adds in eight sums side by side, up to four times as fast; the last digits may differ
main.byn:10: this loop runs one element at a time, because each pass needs the `best` of the pass before
built program from 1 file(s)
```

## What is reported

- **The loops of the program's own files**, in the order of the files and their lines: `for` and
  `while` loops, comprehensions, and statements that compute a whole array, such as `c = a * b + d`.
  Loops of the standard library are left out. So are loops over device arrays, which run on a GPU.
- **The innermost loops.** A loop around others is reported only when those are written out, and it
  is the one that the processor runs.
- **The fastest copy.** The compiler keeps several copies of most loops: one without index checks
  for when a test before the loop shows that every index fits, and one for arrays whose elements lie
  next to each other. The line is about the fastest. A function that is compiled for several types
  gets one line for each loop too, about the types that run fastest.
- **Only what is certain.** A loop that runs one element at a time for a reason the compiler does
  not know is reported without one. A loop that hides another, such as one that compares two lists
  in its body, is left out when nothing shows which of the two was sped up.

The remarks go to standard error, before the line `built ...`. They describe this program, with
this `clang`, on this kind of processor. Another release of `clang` may decide differently, so run
the command again after a change instead of learning the answers by heart.

The flag changes nothing in the executable, byte for byte. `clang` optimizes the program a second
time to write down what it does, so the build takes up to twice as long; without the flag it takes
as long as ever. `--remarks` needs `--release`, since a debug build optimizes nothing:

```text
$ baryon build --remarks table program
baryon: `--remarks` tells how the loops of an optimized program run: add `--release`
```

## How a loop runs

| The remark says | Meaning |
| --- | --- |
| `runs 2 elements at a time` | One instruction computes two elements, in a vector register of the processor. It is four for `f32` and may be more for functions such as `exp`, whose vector forms take eight |
| `runs on every core, 2 elements at a time` | The same, for a `prange` loop on each of its cores |
| ``adds to `total` in eight sums side by side`` | A `simd` loop that sums floats: eight values are added to eight sums in one pass |
| `runs one element at a time` | The processor takes the passes one by one |
| `this statement and lines 50 and 51 run as one loop` | Three statements on whole arrays became one loop, and the arrays between them are never stored |
| `became a single fill or copy of memory` | The whole loop is one call that fills or copies a block |
| `the few passes of this loop are written out one after another` | The loop has so few passes, known while building, that no loop is left |
| `nothing is left of this loop` | Its result is never used, or the compiler worked it out while building. A benchmark whose loop says this measures nothing |

## Why it does not run faster

| The reason | What it means, and what may help |
| --- | --- |
| ``the index in `a[index[i]]` is checked on every pass`` | The index comes from data, so no test before the loop can show that it fits |
| ``the index in `a[i]` is checked on every pass``, in a `while` loop that counts | A `for` loop over a `range` tests its indices once, before it starts. A loop over 2,000 elements took less than a quarter of the time |
| ``the divisor in `a[i] // b[i]` is checked on every pass`` | A whole number divided by zero stops the program, so each divisor is looked at |
| ``the `return` on line 37 may end it early`` | The next pass may run only once this one is known to go on. The same goes for `break` and `raise` |
| ``it calls `counts.get` on every pass``, ``it asks for the next item of `file` on every pass``, ``it compares a value with `"yes"` on every pass`` | A call that is not put into the loop runs for one element at a time. Loops over files and comparisons of texts make calls too |
| `each value is appended to the list` | A list grows by one value after the other. An array made first and filled by a loop has no such call |
| ``each pass needs the `best` of the pass before`` | The passes form a chain. For a sum use [`simd`](parallel-loops.md#simd); others must run in order |
| ``it reads `a[i - 1]`, which an earlier pass may have written`` | The same chain, through an array. Writing into a second array breaks it, where the calculation allows that |
| `only running it tells how many passes it makes` | A `while` loop whose end depends on what its passes compute |
| `the compiler expects no gain from taking more` | It could take several elements at a time, and by its estimate that would cost more than it saves, as when the elements lie far apart in memory |

Two more things may follow how a loop runs:

- ``but adds to `total` in order, one after another``: a sum of floats depends on the order of its
  additions, in the last digits, so the compiler keeps the order that the program writes. In
  `simd(range(...))` you allow it eight sums side by side, which are then added up in an order that
  is the same on every machine ([`simd`](parallel-loops.md#simd)). Adding up 2,000 numbers took a
  quarter of the time, and adding up squares of differences 0.7 of it.
- ``and stores `t` ``: the array a statement computes is written to memory for a later one. That is
  right for an array that is read more than once. An array of whole numbers is stored even when one
  statement reads it, and a note then says where to write its expression instead. Three such
  statements written as one took half the time on 2,000 numbers and less than a third on 4 million.

## In the editor

With [`baryon lsp`](commands.md#baryon-lsp) the editor shows a link **Show how the loops run** above
`main`. Click it, and the server builds the program as `--release --remarks` does, beside your
editing. Then the remark of each loop stands at the end of the loop's line, in every open file.
Point at one to read it whole, with what would make the loop faster.

- The files are built as they are in the editor, saved or not, and no executable is written.
- It takes as long as a release build. While it runs, the link says so.
- A remark is about the text that was built. Change a file and its remarks go; undo the change and
  they are back. Click the link again after an edit.
- The remarks are inlay hints, as the types of variables are. An editor that hides those hides them
  too. VS Code cuts a hint after 43 letters, unless you raise the setting
  `editor.inlayHints.maximumLength`.

## See also

- [Parallel and vector loops](parallel-loops.md): `prange` and `simd`.
- [Array arithmetic](array-arithmetic.md): which statements on whole arrays run as one loop.
- [Making programs fast](../guide/basics/20-fast-programs.md), a first chapter on the subject.
