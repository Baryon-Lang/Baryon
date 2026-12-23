# 0091. A generic class names its default type arguments with `@default_types`

Status: Accepted
Date: 2026-12-14
Roadmap: 1.7.35

## Context

[Decision 0084](0084-one-time-or-many.md) makes AstroBaryon's `Time` one generic struct,
`Time[V]`, where `V` is `f64` for one time and `Array[f64, 1]` for many, and `SkyCoord` and
`Angle` follow it. Two common AstroPy forms then stopped compiling:

- a function called through the class whose arguments say nothing of `V`, such as
  `SkyCoord.from_name("M31")`: "`SkyCoord.from_name` does not say what `V` is from its
  arguments";
- a bare class name in an annotation, `c: SkyCoord`: "`SkyCoord` takes 1 type argument, found
  0".

Python 3.13 gives a type parameter a default, `class SkyCoord[V = f64]` (PEP 696). Baryon's
source keeps to Python 3.12's syntax, so that every Python tool reads it, and the parser
rejects that form.

The chief designer chose on 2026-12-14 at 15:59 UTC (card 182, "Default via a decorator"):
source stays on Python 3.12 syntax, and a class decorator on `SkyCoord`, `Time` and `Angle` makes
a bare name mean the single-value form.

## Decision

1. **The rule.** A generic class may carry a class decorator that gives each of its type
   parameters a default type argument; a bare name of the class then means the class with
   those arguments. Source stays on Python 3.12 syntax. (Card 182.)

The chief designer accepted the points card 182 did not settle on 2026-12-14 at 17:54 UTC
(card 183, "Accept these five details"):

2. **The name.** The decorator is `@default_types(T1, T2, ...)`, one type per type parameter
   in order, a name every module has without an import, as `@layout` and `@property` are.
3. **Who may use it.** Any generic class, the user's as well as the standard library's.
4. **Arguments win.** The default applies only where nothing else fixes a type parameter: a
   bare name in an annotation, and a function or constructor called through the class whose
   arguments leave the parameter open. `SkyCoord(ra=ras * u.deg, dec=decs * u.deg)` with arrays
   is still `SkyCoord[Array[f64, 1]]`.
5. **Concrete defaults.** A default names no type parameter: the decorator stands outside the
   class, where the class's parameters are undefined names.
6. **All or none.** A class is written with all its type arguments or none; a partial list is
   the error it is today, "`X` takes 2 type arguments, found 1". A decorator whose list is not
   one type per parameter is an error on the class, and no default then applies.

## How it is built

The outline reads the decorator's arguments from the class's syntax. Lowering an annotation
that names the class bare lowers them in the class's own file and builds the class with them. A
function called through the class, and a constructor, first take the default of each type
parameter that no given argument's declared type names, as no argument can fix it, and are
checked as before for the others; where the arguments still leave one open, as `[]` does, the
call is checked again as if written `Class[defaults].function(...)`. The type arguments the
call's arguments fixed keep their bounds either way. The class's declaration reports a list of
the wrong length and a default that breaks its parameter's bound; the syntax check reports the
decorator on a class with no type parameters.
Run-time cost: none.

## Alternatives considered

- **Python 3.13's syntax, `class SkyCoord[V = f64]`** (card 182's option 1a): the language's
  own spelling, but it moves every source file, `ruff`, `mypy` and the examples check to Python
  3.13.
- **A narrow rule for static methods** (option 2): a class function whose signature names none
  of the class's type parameters is called without them. It fixes `from_name` but not
  annotations.
- **No compiler change** (option 3): users write `SkyCoord[f64]`, a documented departure from
  AstroPy on very common calls.

## Consequences

- AstroPy's scalar forms port unchanged: `c: SkyCoord`, `t: Time`, `SkyCoord.from_name(...)`.
- An array form is still written out where a value is annotated: `Time[Array[f64, 1]]`.
- The decorator is new library syntax that Python itself would treat as an unknown name;
  Python tools read it as a call of a decorator, which is valid Python 3.12.
