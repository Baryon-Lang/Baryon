# 19. Tables of data

Much of the world's data comes in tables: one row for each thing, one column for each fact about it.
Names stand beside numbers, so an array will not do. This chapter introduces the `DataFrame`, a
table with named columns.

## A table and its columns

A school keeps a list of who borrowed what from its library:

File `loans.csv`:

```text
name,group,book,days
Mia,5a,Matilda,12
Ali,5b,Momo,21
Zoe,5a,Holes,9
Ben,6a,Matilda,30
Lea,6a,Momo,
Tom,5b,Holes,14
Eva,6a,Holes,7
```

File `loans/main.byn`:

```python
class Loan(Struct):
    name: str
    group: str
    book: str
    days: f64 | None


def main() -> Raises[None, OSError | ValueError]:
    loans: DataFrame[Loan] = DataFrame.read_csv("loans.csv")
    print(loans)
    print(loans.book)
    print("rows:", len(loans))
```

```text
$ baryon run loans
  name group     book  days
0  Mia    5a  Matilda  12.0
1  Ali    5b     Momo  21.0
2  Zoe    5a    Holes   9.0
3  Ben    6a  Matilda  30.0
4  Lea    6a     Momo  <NA>
5  Tom    5b    Holes  14.0
6  Eva    6a    Holes   7.0
['Matilda' 'Momo' 'Holes' 'Matilda' 'Momo' 'Holes' 'Holes']
rows: 7
```

The struct `Loan` says what a row looks like: its columns and their types. (The column for the
school class is called `group`, because `class` is a word of the language.) `DataFrame[Loan]` is a
table of such rows, and `read_csv` reads the file into it. If a column is missing from the file, or
has text where a number belongs, you get an error that says where.

Lea's book is not back yet, so the last cell of her row is empty. The type `f64 | None` allows for
that, and the table shows `<NA>`, "not available".

A column is an array. `loans.book` gives you the books, and everything from chapter 16 works on
`loans.days`.

> **In Python**
>
> Tables in Python come from a library called pandas. Baryon's `DataFrame` uses its names. The
> difference is that pandas looks at the file to find out what the columns are, while Baryon has you
> say it. A misspelled column is found by pandas when the line runs:
>
> ```python
> import pandas as pd
>
> loans = pd.read_csv("loans.csv")
> print(loans.days.mean())
> try:
>     print(loans["dayz"].mean())
> except KeyError as error:
>     print("no column", error)
> ```
>
> ```text
> 15.5
> no column 'dayz'
> ```
>
> In Baryon `loans.dayz` does not compile.

## Choosing rows

A mask works on tables as it does on arrays:

File `choosing/main.byn`:

```python
class Loan(Struct):
    name: str
    group: str
    book: str
    days: f64 | None


def main() -> Raises[None, OSError | ValueError]:
    loans: DataFrame[Loan] = DataFrame.read_csv("loans.csv")
    print(loans[loans.days > 14.0])
    print(loans[(loans.group == "5a") | (loans.group == "5b")].name)
    print(loans.sort_values("days", ascending=False)[["name", "days"]])
```

```text
$ baryon run choosing
  name group     book  days
0  Ali    5b     Momo  21.0
1  Ben    6a  Matilda  30.0
['Mia' 'Ali' 'Zoe' 'Tom']
  name  days
0  Ben  30.0
1  Ali  21.0
2  Tom  14.0
3  Mia  12.0
4  Zoe   9.0
5  Eva   7.0
6  Lea  <NA>
```

`[["name", "days"]]` keeps only two of the columns. Lea appears in neither the first table nor among
the short loans: a missing number is not larger than 14 and not smaller. In the sorted table she
comes last.

## Groups

The most useful question to a table is "how much for each". How many loans per book, and for how
long on average?

File `books/main.byn`:

```python
class Loan(Struct):
    name: str
    group: str
    book: str
    days: f64 | None


def main() -> Raises[None, OSError | ValueError]:
    loans: DataFrame[Loan] = DataFrame.read_csv("loans.csv")
    summary = loans.groupby("book").agg(
        loans=("name", "count"),
        average=("days", "mean"),
        longest=("days", "max"),
    )
    print(summary)
```

```text
$ baryon run books
      book  loans  average  longest
0    Holes      3     10.0     14.0
1  Matilda      2     21.0     30.0
2     Momo      2     21.0     21.0
```

`groupby("book")` puts rows with the same book together. `agg`, short for *aggregate*, boils each
group down to one row. Each line inside names a new column, the old column it comes from, and what
to do with it. The missing value is left out of the average, so Momo's is over one loan and not two.

Chapter 9 grouped by hand with a dictionary of lists. That still works when the question is unusual.
For the usual ones, this is shorter and quicker.

## Missing values

You decide what a gap means, and you say it:

File `gaps/main.byn`:

```python
class Loan(Struct):
    name: str
    group: str
    book: str
    days: f64 | None


def main() -> Raises[None, OSError | ValueError]:
    loans: DataFrame[Loan] = DataFrame.read_csv("loans.csv")
    print("missing:", loans.days.isna().sum())
    print("average of those known:", loans.dropna().days.mean())
    print("average if a gap counts as 60:", loans.days.fillna(60.0).mean())
```

```text
$ baryon run gaps
missing: 1
average of those known: 15.5
average if a gap counts as 60: 21.857142857142858
```

`dropna` removes the rows with gaps, and `fillna` fills them. The two averages are far apart, and
neither is wrong. They answer different questions. When you report a number from data with gaps, say
what you did with them.

## New columns, and saving

File `fees/main.byn`:

```python
class Loan(Struct):
    name: str
    group: str
    book: str
    days: f64


def main() -> Raises[None, OSError | ValueError]:
    loans: DataFrame[Loan] = DataFrame({
        "name": Array(["Mia", "Ali", "Ben"]),
        "group": Array(["5a", "5b", "6a"]),
        "book": Array(["Matilda", "Momo", "Matilda"]),
        "days": Array([12.0, 21.0, 30.0]),
    })
    late = (loans.days - 14.0).clip(0.0, 365.0)
    with_fees = loans.assign(fee=0.10 * late)
    print(with_fees)
    with_fees.to_csv("fees.csv")
```

```text
$ baryon run fees
  name group     book  days  fee
0  Mia    5a  Matilda  12.0  0.0
1  Ali    5b     Momo  21.0  0.7
2  Ben    6a  Matilda  30.0  1.6
```

This program makes its table from arrays instead of a file. `clip` moves every value into a range,
here so that nobody gets a negative fee. `assign` gives a table with one more column. The new table
has a new name, because its type is different: it has a column more. Finally `to_csv` writes a file
that a spreadsheet can open.

`assign` took over the columns of `loans`, as chapter 11 would lead you to expect. If you want to
use `loans` afterward, write `loans.copy().assign(...)`.

## How do I combine two tables?

**Problem.** One table has the loans and another the prices of the books. What is each borrower
carrying around?

**Solution.** `merge` puts rows together that agree in a column:

File `merging/main.byn`:

```python
class Loan(Struct):
    name: str
    book: str


class Price(Struct):
    book: str
    price: f64


def main():
    loans: DataFrame[Loan] = DataFrame({
        "name": Array(["Mia", "Ali", "Ben", "Zoe"]),
        "book": Array(["Matilda", "Momo", "Matilda", "Holes"]),
    })
    prices: DataFrame[Price] = DataFrame({
        "book": Array(["Matilda", "Momo"]),
        "price": Array([9.5, 12.0]),
    })
    print(loans.merge(prices, on="book", how="left"))
```

```text
$ baryon run merging
  name     book  price
0  Mia  Matilda    9.5
1  Ali     Momo   12.0
2  Ben  Matilda    9.5
3  Zoe    Holes   <NA>
```

**Discussion.** `how="left"` keeps every row of the first table, with a gap where the second has
nothing to say. Without it, Zoe's row would vanish, since `Holes` has no price. Rows that disappear
in a merge are a common source of wrong totals, so compare the number of rows before and after.

## How do I find the most common values?

**Problem.** Which book is borrowed most?

**Solution.** `value_counts` counts and sorts:

File `popular/main.byn`:

```python
class Loan(Struct):
    name: str
    group: str
    book: str
    days: f64 | None


def main() -> Raises[None, OSError | ValueError]:
    loans: DataFrame[Loan] = DataFrame.read_csv("loans.csv")
    print(loans.value_counts("book"))
    print(loans.drop_duplicates(subset=["book"]).book)
```

```text
$ baryon run popular
      book  count
0    Holes      3
1  Matilda      2
2     Momo      2
['Matilda' 'Momo' 'Holes']
```

**Discussion.** `drop_duplicates` keeps the first row for each different value, which answers "which
books are there at all".

## What you learned

- A `DataFrame` is a table with named columns, and a struct describes its rows.
- Masks choose rows, `sort_values` orders them, and `groupby(...).agg(...)` answers "how much for
  each".
- `None` marks a gap. `dropna` and `fillna` say what to do about it.
- `merge` combines tables, `read_csv` and `to_csv` read and write them.

## Exercises

1. Make a table of five cities with their country and population. Print those with more than a
   million people, largest first.
2. From the same table, print the total population for each country.
3. Read `loans.csv`, add a column with the days in weeks, and write the result to `weeks.csv`.
4. Which class keeps its books longest on average?

The answers are in [Answers to the exercises](answers-4.md).
