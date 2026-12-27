# Words used in this book

The chapter in brackets is where the word is explained.

**argument.** A value you give to a function when you call it, or a word you give to a program on
the command line. (7, 14)

**array.** Many numbers of one type under one name, in one or more directions, with arithmetic on
all of them at once. (16)

**assert.** A line that says what must be true, and stops the program if it is not. (12, 15)

**bool.** The type of `True` and `False`. (5)

**borrow.** To use a value that somebody else owns, without taking it. What a function does with its
arguments unless it says otherwise. (11)

**call.** To run a function: its name with round brackets after it. (7)

**class.** The word that begins the declaration of a new type: a struct, an enum, an error or a
protocol. (10)

**comment.** A note for people, after a `#`. The compiler ignores it. (2)

**compiler.** The program that checks your text and turns it into machine code. Baryon's is called
`baryon`. (1)

**comprehension.** A short way of making a list from another one: `[x * x for x in values]`. (8)

**copy.** A second value with the same content. Small things such as numbers are copied by
themselves; for the rest you write `.copy()`. (11)

**core.** One of the parts of a processor that can each run a piece of a program at the same time.
(20)

**DataFrame.** A table with named columns. (19)

**dictionary.** A collection in which you find a value by its key. (9)

**docstring.** The text in triple quotes that says what a function, a class or a file is for. (7)

**enum.** A type with a fixed list of possible values. (10)

**error.** A failure that a correct program must expect, such as a missing file. It can be caught.
(12)

**f-string.** Text with blanks to be filled in: `f"{name} is {age}"`. (4)

**field.** One of the named values in a struct. (10)

**float.** A number with a decimal point, exact to about 16 digits. Its type is written `f64` or
`float`. (3)

**function.** A piece of a program with a name, which takes values and gives one back. (7)

**index.** The number of an item in a list, an array or a string, counted from 0. (4, 8)

**integer.** A whole number. Its type is written `int` or `i64`. (3)

**lambda.** A short function without a name, written where it is needed: `lambda x: x * x`. (7)

**list.** Many values of one type in a row, which can grow. (8)

**loop.** Steps that are repeated. (6)

**main.** The function where every program starts. (1)

**mask.** An array of `True` and `False` that picks values out of another array. (16)

**method.** A function that belongs to a type and is called with a point: `title.strip()`. (4, 10)

**module.** A file of Baryon code that others can import. (14)

**move.** To hand a value to a new owner. The old name can no longer be used. (11)

**None.** The value that means "nothing here". (9)

**optimizer.** The part of the compiler that makes programs fast. `--release` turns it on. (20)

**owner.** The variable, field or item that a value belongs to. When the owner goes away, the
value's memory is given back. (11)

**panic.** What happens when a program finds a mistake in itself: it stops and says where. (3, 12)

**parameter.** The name a function gives to a value it receives. (7)

**protocol.** A list of methods that a type can promise to have. (10)

**range.** The numbers a loop counts through. (6)

**scope.** The part of a program in which a name can be used. (7)

**seed.** The number a random generator starts from. The same seed gives the same numbers. (17)

**set.** Values without repeats and without an order. (9)

**slice.** A part of a string, list or array: `items[2:5]`. (4, 8)

**string.** A piece of text. Its type is `str`. (4)

**struct.** A type made of named fields. (10)

**terminal.** The window in which you type commands. (2)

**test.** A function that checks another one, marked `@test`. (15)

**tuple.** A small group of values, possibly of different types: `("Mars", 1.52)`. (8)

**type.** The kind of a value: what it can hold and what can be done with it. (3)

**union.** A type that is one of several: `Circle | Rectangle`, or `int | None`. (9, 10)

**variable.** A name for a value, which can be given a new value of the same type. (3)
