# 0083. A struct's `@property` is a read-only computed attribute

Status: Accepted, amended by [decision 0087](0087-methods-for-one-receiver-type.md) and
[decision 0098](0098-properties-that-raise.md)
Date: 2026-12-09
Roadmap: 3.34.2

## Context

Python classes offer values that are computed on reading: `time.jd`, `angle.degree`,
`table.colnames`. A method decorated `@property` is read as an attribute, without parentheses.
AstroPy's interface is full of them, and AstroBaryon keeps AstroPy's names
([decision 0039](0039-astrobaryon-keeps-astropy-names.md)), so `t.jd` has to be writable as
`t.jd`, not `t.jd()`.

Baryon had no decorator for it: the only function decorators were `@test`, `@bench` and the
standard library's `@elementwise`. Library types written into the compiler, such as a path's
`p.name` or a DataFrame's `df.shape`, have computed attributes through hooks of their own
(roadmap idea I.504); a struct written in Baryon had none.

[Decision 0058](0058-operators-are-dunder-methods.md) settled that a struct takes Python's own
spellings for what Python spells with methods. `@property` is the same kind of spelling.

The chief designer chose on 2026-12-09 at 15:43 UTC to build computed attributes first (card
139, "Computed attributes first"). The card stated the rule below in full, so the answer
accepts it. This record says that rule and nothing more.

## Decision

1. **Writing one.** A method of a struct decorated with `@property`, taking only `self` and
   declaring its return type, is a *property*. *Amended by
   [decision 0087](0087-methods-for-one-receiver-type.md): a property's name may have one
   definition for each receiver type, `self: Time[f64]`.*

   ```python
   class Time(Struct, Copy):
       jd1: f64
       jd2: f64

       @property
       def jd(self) -> f64:
           return self.jd1 + self.jd2
   ```

2. **Reading one.** A property is read as an attribute, without parentheses: `t.jd`. The read
   calls the method, with the struct passed as `self`, and has the method's return type.
   *Amended by [decision 0098](0098-properties-that-raise.md): a property may return
   `Raises[T, E]`; the read then has the type `T`, under a call's rules for `E`.*

3. **Recomputed on every read.** Nothing is stored or cached: each read runs the method again.
   A read costs what the method call costs.

4. **Read-only.** A property cannot be assigned: `t.jd = 2.0` is a compile error. Python's
   setters, `@jd.setter`, are a compile error too, left for a later decision.

5. **Every struct.** Any struct may define properties: plain, `Copy`, generic, with `__init__`
   or with `__del__`.

6. **Not a method call.** Calling a property with parentheses, `t.jd()`, is a compile error
   that says to read it without them. *Proposed amendment (roadmap 1.7.167), which waits for the
   chief designer: when what the property gives can itself be called, a function or a struct with
   `__call__`, the parentheses call that, as in Python: `rotation.inverse(1.0, 2.0)`. For any other
   property they stay an error.*

## Alternatives considered

- **Methods only**, `t.jd()`. Nothing to build, but every AstroPy name that is an attribute
  would differ from AstroPy by a pair of parentheses, against decision 0039, and the
  transition guide would carry an entry for each.
- **Stored fields kept up to date.** A field such as `jd` filled in by `__init__` reads without
  a call, but goes stale when another field changes, and makes every value larger. A property
  is never stale.

## Consequences

- **What users get.** Python's spelling for a computed attribute, with no cost over the method
  call it stands for. AstroBaryon's `Time`, angles and coordinates can keep AstroPy's attribute
  names.
- **Existing programs.** None changes: `@property` was an unsupported decorator before.
- **What a reader must know.** `t.jd` may run code.
- **Later work.** Setters, and properties on library types that the compiler builds in today
  (roadmap idea I.504), each need their own decision or row.
