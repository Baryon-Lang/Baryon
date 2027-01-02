# The fast-escape search

Which launches from the Earth overtake Voyager 1, 172 au from the Sun and 3.5 au further out every
year, within 10, 15, 20 or 25 years? This program draws millions of random flights, with their
launch dates, flybys and burns, follows each one, and closes in on the best.
[The plan](../../../docs/design/fast-escape-monte-carlo-plan.md) says what the question asks of
physics and how the whole program is built. This is its first stage, the survey.

**Nothing that flies today gets there in 20 years, and hardly anything in 25** ([results](#results)).
A burn of 10 km/s beside the Sun, which needs a heat shield and a stage nobody has built, passes the
place where Voyager 1 was on launch day in under 15 years, and Voyager 1 itself in under 20.

| File | What it is |
| --- | --- |
| [`main.byn`](main.byn), [`tables.byn`](tables.byn) | The options, the report and the CSV file |
| [`survey.byn`](survey.byn) | The rounds of random flights, each drawn around the best of the one before |
| [`choices.byn`](choices.byn), [`limits.byn`](limits.byn) | What a flight may choose, and what each capability tier can do |
| [`flight.byn`](flight.byn) | One flight, from launch to the coast out of the solar system |
| [`lambert.byn`](lambert.byn) | Lambert's problem: the orbit between two places in a given time |
| [`flyby.byn`](flyby.byn), [`orbit.byn`](orbit.byn) | The turn at a planet, the fall to the Sun, and times along an orbit |
| [`solar_system.byn`](solar_system.byn), [`voyager.byn`](voyager.byn), [`vector.byn`](vector.byn) | The planets, Voyager 1, and vectors |

## Run it

From the repository root:

```sh
cargo build --release --package driver --package runtime
target/release/baryon build --release bench/applications/fast_escape fast-escape
./fast-escape --csv flights.csv
```

`--samples` sets the random flights in a round (10 million), `--rounds` the rounds (3) and `--seed`
the random numbers. The same seed gives the same flights on any number of cores.

## What it searches

- **Three layers**: chains of up to four flybys among Venus to Neptune; the same with a burn at
  each closest point; and dives to the Sun, straight from the Earth or after flybys, with a burn
  there.
- **Three tiers** of what it takes: A, flyable today (launch energy C3 up to 200 km²/s², burns up to
  3 km/s in all, no closer to the Sun than 10 of its radii); B, near future (400, 10 km/s, 4 radii);
  and C, exotic (10,000, 50 km/s, 2 radii).
- **Three rounds.** Each of the nine pairs of layer and tier gets an equal share of the samples. The
  best one per cent of a round, as many from each launch year, are the centres that the next round
  draws around, in ranges a fifth as wide.
- **Two readings** of "passing Voyager 1's distance": where it was on launch day, and where it is on
  the day of passing.

A flight that reaches the distance before its time bound is a hit. When a table has none, it lists
the nearest misses. Two flights that launch within 30 days of each other, past the same planets in
the same layer, count as one.

## Results

Measured on 2027-01-02 with a release build: 30 million flights, seed 1. The best flight of each
table, with how far it is past Voyager 1's distance at the bound:

| Bound | Tier | On launch day | On the day of passing |
| --- | --- | --- | --- |
| 10 years | A | none, 109 au short | none, 144 au short |
| | B | none, 55 au short | none, 91 au short |
| | C | passes after 3.6 years | passes after 3.9 years |
| 15 years | A | none, 70 au short | none, 123 au short |
| | B | passes after 13.5 years | none, 28 au short |
| 20 years | A | none, 32 au short | none, 103 au short |
| | B | passes after 13.5 years | passes after 17.5 years |
| 25 years | A | passes after 24.1 years | none, 82 au short |

- **Flyable today: one flyby of Jupiter with a burn there.** A launch in December 2028 at C3 200
  with 3 km/s at Jupiter leaves at 7.7 au a year and passes Voyager 1's place on launch day in
  February 2053, 7 au ahead at 25 years. Launches in early 2030 and 2031 just make it too. All three
  sit at the very edge of tier A, and none comes within 80 au of Voyager 1 itself.
- **Near future: Jupiter, then the Sun.** Jupiter stops the flight's motion around the Sun, it falls
  to 4 solar radii, burns 10 km/s there and leaves at 16 au a year.
- **Exotic means exotic.** What makes ten years is a launch straight at the Sun at a C3 of almost
  10,000, 60 times the record, and a burn of 50 km/s two solar radii from its centre.
- **How sure the numbers are.** Other seeds, fewer samples and a fourth round moved the best flights
  by up to 4 au, and no table changed between a hit and a miss. Near the edge of tier A three or
  four launch dates make it, depending on the run.

These are *patched conics*: between planets only the Sun pulls, and a flyby is a turn at one point.
The next stage follows the best flights with every planet's pull, and until then a flight that
makes it by a few au has not been shown to.

Not searched: two burns on two passes of the Sun, since the same fuel burned on one pass at the same
distance gives the same speed sooner; orbits that go round the Sun against the planets; and flights
with a thrust that lasts, which are a later stage.

### Time

| 30 million flights | 4 cores | 1 core |
| --- | --- | --- |
| Whole run | 27 s | 87 s |

On a 4-core virtual machine, an Intel Xeon at 2.1 GHz. Solving Lambert's problem once takes
0.3 microseconds and placing a planet 0.5.

## Checks

- **Lambert's problem** agrees with `lamberthub` 1.0.0 (Apache-2.0) in 1,293 random cases, with up to
  two full turns, to 4e-13 of the speed, and on which of 3,000 have a solution. The solver is
  written from Izzo's paper. One printed formula is corrected: the first guess of equation 30
  between x = 0 and 1 has its exponent upside down, as putting in T = T1 shows.
- **540 flights**, 60 of each layer and tier, were followed again by a Python program written
  separately, with `lamberthub`, `pyerfa` and SciPy, which integrates every orbit in steps where
  this one uses closed forms. Burns agree to 1e-6 km/s, days to 1e-5 and distances after 25 years to
  2e-8. Both programs turned down the same samples too, but for 3 of the 1,144 tried: a flyby
  without a burn keeps its speed by adjusting the next leg's flight time, and there the search for
  that time runs off in one program only.
- **The plan's hand figures** come out: no direct launch up to a C3 of 400 gets there, a burn of
  32 km/s four radii from the Sun reaches 183 au six years later and one of 45 km/s 219 au, and no
  flyby flyable today leaves at more than 8 au a year.
- **Voyager 1's distance** follows the orbit whose elements NASA publishes, and puts it one
  light-day away when NASA does.
