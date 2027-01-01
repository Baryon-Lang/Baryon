# Common error messages

The messages that beginners see most, in alphabetical order of their main word, with what usually
causes them. The names and types in a message are those of your program. The compiler's own note,
under the message, is the first thing to read.

## Before the program runs

| The message | What usually happened | Chapter |
| --- | --- | --- |
| a condition must be a `bool` | You wrote `if count:`. Ask a question: `if count > 0:` | 5 |
| `a` can fail with `ValueError`, which is not handled here | Something in the line may fail. Catch it with `try`, or add it to the function's `Raises` | 12 |
| `main` can fail with `OSError` and `ValueError`, which it neither handles nor declares | Several lines may fail. The note has the function's new first line, which settles all of them | 12 |
| `a` cannot be changed while a loop goes over it | The loop changes its own list. Make a new list | 11 |
| `a` has type `i64`, so it cannot hold `str` | A name got a value of another type. Use a second name | 3 |
| `a` is a read-only parameter, so it cannot be changed | A function changes what it borrowed. Say `InOut[...]` in its first line | 11 |
| `a` is changed by this call and also passed to it | One call reads and changes the same value. Pass a copy to one side | 11 |
| `a` is missing the argument `b` | The call gives too few values | 7 |
| `a` may be `None` | There may be nothing there. Check with `if a is not None:` | 9 |
| `a` may not be assigned here | On one path, the variable never gets a value. Give it one before the `if` or the loop | 5, 6 |
| `a` was moved | You used a value after giving it away. Use it before, or give away a copy | 11 |
| `a[0]` belongs to `a`, so it cannot be moved out | You wanted to keep an item of a list. Write `a[0].copy()` | 11 |
| cannot combine `str` and `i64` | Text and a number meet in one calculation. Use `int(...)`, or an f-string | 4 |
| expected `:`, found newline | The colon is missing at the end of a `def`, `if`, `for` or `while` | 2 |
| the compiler cannot handle ... yet | Your program is fine, but uses something that Baryon does not build yet. Look for another way to write it | |
| module `a` has no `b` | A misspelled name in an `import` line. The message shows the nearest name | 3 |
| parameter `x` needs a type | Write what goes in: `x: f64` | 7 |
| this `match` does not handle ... | A possible value has no `case` | 5, 10 |
| this string is never closed | A quote is missing | 2 |
| undefined name `a` | A misspelled name, a missing `import`, or text without quotes | 1 |

## While it runs

| The message | What usually happened | Chapter |
| --- | --- | --- |
| panic: array lengths differ | Two arrays of different shape in one calculation | 16 |
| panic: assertion failed | Something that you, or a library, took for granted is not so. The message shows what | 12 |
| panic: index 3 is out of range ... of length 3 | You asked for an item past the end. The last index is one less than the length | 8 |
| panic: integer overflow | A whole number grew past nine billion billion. Often a loop that runs too long | 3 |
| panic: key ... is not in the dict | Ask with `in` first, or use `get` | 9 |
| error: OSError: ... No such file or directory: ... | The file is not there. Is the program running in the folder you think it is? | 13 |
| error: ValueError: could not convert string to float: ... | Text that is not a number. Look for spaces, commas and empty cells | 4, 12 |

If you do not understand a message, copy its first line into a search engine or show it to someone,
together with the line of code it points to. If you believe that the message itself is wrong or
unhelpful, say so at <https://github.com/Baryon-Lang/Baryon/issues>. Bad messages count as bugs.
