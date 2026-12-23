# Answers to the exercises, part 1

Most exercises have more than one good answer. If yours does the same thing and you can read it a
week later, it is right.

## Chapter 2

**1 and 2.** One `print` for each line:

File `ex2_2/main.byn`:

```python
def main():
    print("Hello, Ada!")
    print("Twinkle, twinkle, little star,")
    print("how I wonder what you are,")
    print("up above the world so high.")
```

```text
$ baryon run ex2_2
Hello, Ada!
Twinkle, twinkle, little star,
how I wonder what you are,
up above the world so high.
```

**3.** Without the colon, the compiler says where it expected one:

File `ex2_3/main.byn`:

```python
def main()
    print("Hello, world!")
```

```text
$ baryon check ex2_3
error: expected `:`, found newline
 --> main.byn:1:11
  |
1 | def main()
  |           ^ expected `:`

checked 1 file(s): 1 error(s)
```

## Chapter 3

**1.** Turn the time into hours first:

File `ex3_1/main.byn`:

```python
def main():
    hours = 3.0 + 25.0 / 60.0 + 10.0 / 3600.0
    print(f"{42.195 / hours:.1f} km/h")
```

```text
$ baryon run ex3_1
12.3 km/h
```

**2.** The brackets make the subtraction come first:

File `ex3_2/main.byn`:

```python
def main():
    fahrenheit = 212.0
    celsius = (fahrenheit - 32.0) * 5.0 / 9.0
    print(celsius)
```

```text
$ baryon run ex3_2
100.0
```

**3.** Whole division and remainder:

File `ex3_3/main.byn`:

```python
def main():
    print(1000 // 7, "weeks and", 1000 % 7, "days")
```

```text
$ baryon run ex3_3
142 weeks and 6 days
```

**4.** `10 / 5 * 3` is worked out from left to right and gives 6, and 2 more is 8. Because of the
`/`, it is a float:

File `ex3_4/main.byn`:

```python
def main():
    print(2 + 10 / 5 * 3)
```

```text
$ baryon run ex3_4
8.0
```

## Chapter 4

**1.** The first character of each name:

File `ex4_1/main.byn`:

```python
def main() -> Raises[None, EOFError]:
    first = input("First name: ").strip()
    last = input("Last name: ").strip()
    print(f"{first[0].upper()}. {last[0].upper()}.")
```

Type `ada`, then `lovelace`:

```text
$ baryon run ex4_1
First name: ada
Last name: lovelace
A. L.
```

If someone presses Enter without typing a name, there is no first character, and the program panics.
Chapter 5 shows how to ask first.

**2.** Text in, number out:

File `ex4_2/main.byn`:

```python
def main() -> Raises[None, EOFError | ValueError]:
    celsius = float(input("Celsius: "))
    print(f"{celsius * 9.0 / 5.0 + 32.0:.1f} Fahrenheit")
```

Type `37` when the program asks:

```text
$ baryon run ex4_2
Celsius: 37
98.6 Fahrenheit
```

**3.** `level` is a palindrome:

File `ex4_3/main.byn`:

```python
def main():
    word = "level"
    backward = word[::-1]
    print(backward, word == backward)
```

```text
$ baryon run ex4_3
level True
```

**4.** A width for each column:

File `ex4_4/main.byn`:

```python
def main():
    print(f"{'bread':<10}{2.4:>8.2f}")
    print(f"{'cheese':<10}{11.95:>8.2f}")
    print(f"{'olives':<10}{3.5:>8.2f}")
```

```text
$ baryon run ex4_4
bread         2.40
cheese       11.95
olives        3.50
```

## Chapter 5

**1.** Even numbers leave nothing over when divided by 2:

File `ex5_1/main.byn`:

```python
def main() -> Raises[None, EOFError | ValueError]:
    number = int(input("A whole number: "))
    print("even" if number % 2 == 0 else "odd")
```

Type `17` when the program asks:

```text
$ baryon run ex5_1
A whole number: 17
odd
```

**2.** Go from the youngest up, so that each question needs only one limit:

File `ex5_2/main.byn`:

```python
def main() -> Raises[None, EOFError | ValueError]:
    age = int(input("Age: "))
    if age < 6:
        price = 0
    elif age < 18:
        price = 5
    elif age < 65:
        price = 12
    else:
        price = 8
    print(price, "euros")
```

Type `65` when the program asks:

```text
$ baryon run ex5_2
Age: 65
8 euros
```

**3.** Three questions joined by `and`:

File `ex5_3/main.byn`:

```python
def main():
    a = 1.0
    b = 2.0
    c = 4.0
    print(a < b + c and b < a + c and c < a + b)
```

```text
$ baryon run ex5_3
False
```

With 3, 4 and 5 it prints `True`.

**4.** A `case` for each day:

File `ex5_4/main.byn`:

```python
def main():
    number = 3
    match number:
        case 1:
            print("Monday")
        case 2:
            print("Tuesday")
        case 3:
            print("Wednesday")
        case 4:
            print("Thursday")
        case 5:
            print("Friday")
        case 6:
            print("Saturday")
        case 7:
            print("Sunday")
        case _:
            print("no such day")
```

```text
$ baryon run ex5_4
Wednesday
```

## Chapter 6

**1.** The range starts at 1 and stops before 11:

File `ex6_1/main.byn`:

```python
def main():
    for i in range(1, 11):
        print(f"{i} x 7 = {i * 7}")
```

```text
$ baryon run ex6_1
1 x 7 = 7
2 x 7 = 14
3 x 7 = 21
4 x 7 = 28
5 x 7 = 35
6 x 7 = 42
7 x 7 = 49
8 x 7 = 56
9 x 7 = 63
10 x 7 = 70
```

**2.** Nobody knows the number of rounds in advance, so use `while`:

File `ex6_2/main.byn`:

```python
def main():
    savings = 0.0
    months = 0
    while savings < 10000.0:
        savings = savings * 1.003 + 200.0
        months += 1
    print(months, "months")
```

```text
$ baryon run ex6_2
47 months
```

**3.** The outer loop makes the lines, and the inner one the stars:

File `ex6_3/main.byn`:

```python
def main():
    for line in range(1, 6):
        for star in range(line):
            print("*", end="")
        print()
```

```text
$ baryon run ex6_3
*
**
***
****
*****
```

**4.** The divisor now has to be moved along by hand:

File `ex6_4/main.byn`:

```python
def main():
    for n in range(2, 30):
        prime = True
        divisor = 2
        while divisor * divisor <= n:
            if n % divisor == 0:
                prime = False
                break
            divisor += 1
        if prime:
            print(n, end=" ")
    print()
```

```text
$ baryon run ex6_4
2 3 5 7 11 13 17 19 23 29 
```

**5.** Counting inside, best so far outside:

File `ex6_5/main.byn`:

```python
def main():
    best_start = 1
    best_steps = 0
    for start in range(1, 1000):
        n = start
        steps = 0
        while n != 1:
            n = n // 2 if n % 2 == 0 else 3 * n + 1
            steps += 1
        if steps > best_steps:
            best_steps = steps
            best_start = start
    print(best_start, "takes", best_steps, "steps")
```

```text
$ baryon run ex6_5
871 takes 178 steps
```

## Chapter 7

**1.** The function calculates, and the loop prints:

File `ex7_1/main.byn`:

```python
def celsius(fahrenheit: f64) -> f64:
    return (fahrenheit - 32.0) * 5.0 / 9.0


def main():
    for degrees in range(0, 101, 20):
        print(f"{degrees:>4} F = {celsius(float(degrees)):>6.1f} C")
```

```text
$ baryon run ex7_1
   0 F =  -17.8 C
  20 F =   -6.7 C
  40 F =    4.4 C
  60 F =   15.6 C
  80 F =   26.7 C
 100 F =   37.8 C
```

**2.** `return False` leaves the function at once, so no `break` is needed:

File `ex7_2/main.byn`:

```python
def is_prime(n: int) -> bool:
    if n < 2:
        return False
    divisor = 2
    while divisor * divisor <= n:
        if n % divisor == 0:
            return False
        divisor += 1
    return True


def main():
    count = 0
    for n in range(1000):
        if is_prime(n):
            count += 1
    print(count)
```

```text
$ baryon run ex7_2
168
```

**3.** The rule, written down, is the program. Euclid described it 2300 years ago:

File `ex7_3/main.byn`:

```python
def greatest_common_divisor(a: int, b: int) -> int:
    if b == 0:
        return a
    return greatest_common_divisor(b, a % b)


def main():
    print(greatest_common_divisor(84, 36))
```

```text
$ baryon run ex7_3
12
```

**4.** Two values, one `return`:

File `ex7_4/main.byn`:

```python
def extremes(a: f64, b: f64, c: f64) -> tuple[f64, f64]:
    return min(a, min(b, c)), max(a, max(b, c))


def main():
    low, high = extremes(2.5, -1.0, 7.0)
    print(low, high)
```

```text
$ baryon run ex7_4
-1.0 7.0
```
