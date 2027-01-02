# Fast-escape trajectory Monte Carlo: plan

The chief designer asked, on 2026-12-20, for a plan for a Monte Carlo search, written in Baryon,
for trajectories launched from the Earth that carry a spacecraft past the distance of the
farthest Voyager within ten years of launch, and then for "crazy" trajectories and, should ten
years prove impossible, for 15, 20 and 25 years with the top ten candidates for each. This
document is that plan: what the question asks of physics, what the program samples and how it
follows each trajectory, which Baryon features it uses, how its answers are checked, how big a run
is, where Baryon should beat the Python way of doing it, and its rows in
[`ROADMAP.md`](../../ROADMAP.md) (row 4.11), which stays the source of truth; this file cites the
rows and never copies their status. The first stage is built, and
[its README](../../bench/applications/fast_escape/README.md) has what it finds.

A *Monte Carlo* search draws many random candidates, here launch dates, launch energies, flyby
geometries and engine settings, follows each one, and counts how many succeed. The fraction that
succeeds, and where in the space of choices they sit, is the answer.

## Verdict first

- **The target is about 17 to 22 au a year, five to six times Voyager 1's speed.** No launch
  with chemical rockets and planetary flybys alone gets there: published mission studies with
  the largest rockets and a Jupiter flyby reach about 6 to 8 au a year. A search limited to those
  missions would report zero hits, so the program is built to find the *boundary*: how much
  launch energy, burn at the Sun, sail lightness or electric power it takes to succeed.
- **The same run answers 15, 20 and 25 years too.** Every trajectory is followed for 25 years
  and checked against all four time bounds, with the top ten candidates reported for each bound
  and each capability tier. By hand, missions flyable today first come close at 25 years, and
  only against Voyager's distance on launch day; near-future missions with a burn at the Sun
  succeed from about 20 years; ten years needs exotic propulsion.
- **"Crazy" trajectories get their own layers**: chains of up to four flybys, repeated passes
  of the Sun, sails, nuclear-electric engines and their hybrids, each with an equal share of the
  samples, and a search that resamples around the best finds so rare winners are not missed.
- **Every Baryon feature the first version needs exists today**, checked by a probe program
  (below), and so does the place for it: `bench/applications/`, where the
  [TESS period search](../../bench/applications/tess/README.md) already is. Accurate flybys would
  take the planets from a [JPL ephemeris file](../reference/jpl-ephemeris.md); the survey does not
  need one.
- **Baryon should be 30 to 40 times faster than SciPy per core on this work, and about 130 times
  on four cores**, because the time goes into millions of calls of a small force function, which
  Python pays for on every call. The probe measured 33 times on one core in December's first
  build, and 47 times with 1.0.0.

## What "pass the farthest Voyager" means

Voyager 1 is the farther of the two. It reached one light-day, 173 au, from the Earth on 2026
November 18
([NASA](https://science.nasa.gov/mission/voyager/where-are-voyager-1-and-voyager-2-now/)); from
the Sun that is about 172 au, give or take the Earth's 1 au on its own orbit. It coasts at
about 16.9 km/s, 3.57 au a year. The Sun's pull slows it by about 0.4 per cent over a decade,
which moves its distance by under 0.1 au, so a straight line in distance is good enough here.
An au, the astronomical unit, is 149,597,870.7 km, about the mean distance from the Earth to the
Sun.

There are two readings of "pass its distance". The program reports both:

| Reading | Distance to reach | Needed speed far from the Sun, launch in 2030 |
| --- | --- | --- |
| *Fixed*: Voyager 1's distance on launch day | 183 au at launch on 2030 January 1 | 86 km/s (18 au a year) |
| *Moving*: Voyager 1's distance on the day of crossing, within ten years | 219 au at 2040 January 1 | 103 km/s (22 au a year) |

The moving reading is the headline, since it is the one where the spacecraft truly overtakes
Voyager's distance. The speeds come from a straight outward path that leaves 1 au with that
speed far from the Sun, so they are lower bounds; any time spent on a flyby or a dive toward the
Sun before the final coast raises them. A launch in 2028 needs 83 and 100 km/s, one in 2035
needs 95 and 112 km/s.

For scale: Voyager 1 left at about 3.6 au a year after flybys of Jupiter and Saturn, New Horizons
at about 3 au a year, and Parker Solar Probe reaches 190 km/s only at its closest point to the
Sun, on a bound orbit.

### What each kind of mission can do

These figures are the program's first tests, worked by hand, and set what the Monte Carlo has to
sample.

- **Direct launch.** The launch energy C3 is the square of the speed left after escaping the
  Earth, in km²/s². To leave the solar system at 86 to 103 km/s, a spacecraft needs about 66 to
  81 km/s past the Earth, a C3 of 4,000 to 7,000. The record launches, New Horizons and Parker
  Solar Probe, had C3 of about 155 to 160. A C3 of 250 leaves the solar system at 17.5 km/s, and
  of 400 at 26.5 km/s. Zero hits.
- **Jupiter flyby, unpowered or with a burn at Jupiter.** Adds about 10 to 20 km/s. The mission
  studies' 6 to 8 au a year is the ceiling. Zero hits expected; the run confirms it.
- **Solar Oberth burn.** Fall toward the Sun, usually by a Jupiter flyby that cancels the orbital
  speed, and burn at the closest point, where a given burn adds the most energy. Arriving at 3 to
  4 solar radii takes about four years, so the final coast needs 144 to 172 km/s and the burn
  there about 32 to 45 km/s; even ignoring the dive time it needs 10 to 17 km/s. That is beyond
  any chemical stage behind a heat shield, so within ten years hits appear only where the
  sampled burn is that large. The longer bounds below bring it within reach.
- **Solar sail.** A sail's *lightness number* β is the ratio of sunlight's push to the Sun's
  pull. Unfurled at the closest point of a dive to 0.1 au, a sail leaves at about 133√β km/s,
  so β of about 0.4 to 0.6 succeeds before counting the time to dive. Today's sails are below
  0.05; this is a boundary to map, not a design.
- **Electric propulsion with a nuclear power source.** Adding about 100 km/s over five years of
  thrust, with an exhaust speed of 60 km/s and 70 per cent efficiency, needs about 30 W of jet
  power per kilogram of spacecraft, a rough figure the run refines.

## Longer time bounds

If ten years proves impossible for every mission that could be built, the chief designer asked
to see 15, 20 and 25 years. The program does not wait to find out: every stage-2 trajectory is
followed for 25 years, and each crossing time is checked against all four bounds in one run.
The needed speeds, for a launch on 2030 January 1, from the same straight-path calculation:

| Bound | Fixed reading: distance, speed | Moving reading: distance, speed |
| --- | --- | --- |
| 10 years | 183 au, 87 km/s (18 au a year) | 218 au, 103 km/s (22 au a year) |
| 15 years | 183 au, 58 km/s (12 au a year) | 236 au, 75 km/s (16 au a year) |
| 20 years | 183 au, 43 km/s (9 au a year) | 254 au, 60 km/s (13 au a year) |
| 25 years | 183 au, 35 km/s (7.3 au a year) | 272 au, 52 km/s (11 au a year) |

What that asks of the two strongest options, allowing four years to fall to the Sun (rough;
the run replaces these):

| Bound | Burn at 4 solar radii, fixed / moving | Sail β at 0.1 au, fixed / moving |
| --- | --- | --- |
| 10 years | 32 / 45 km/s | 1.2 / 1.7 |
| 15 years | 10 / 16 km/s | 0.35 / 0.58 |
| 20 years | 4.7 / 9.1 km/s | 0.16 / 0.32 |
| 25 years | 2.7 / 6.1 km/s | 0.10 / 0.21 |

A sail can reach the Sun faster than four years by spiralling in, so its column is pessimistic.
The expected picture, which the run tests: a chemical mission with a Jupiter flyby, at 6 to 8
au a year, first matches the fixed reading near 25 years and never the moving one inside 25; a
burn of a few km/s at the Sun, behind a heat shield like Parker Solar Probe's, passes both by
20 to 25 years.

## Capability tiers

A trajectory that needs a 45 km/s burn beside the Sun is a result, not a mission. Each hit is
put in the lowest tier whose limits it meets, so every list says what it would take to fly:

| Tier | Launch C3 | Burns, in total | Closest to the Sun | Sail β | Electric jet power |
| --- | --- | --- | --- | --- | --- |
| A, flyable today | up to 200 | up to 3 km/s | 10 solar radii | none | none |
| B, near future | up to 400 | up to 10 km/s | 4 solar radii | up to 0.1 | up to 10 W/kg |
| C, exotic | any | up to 50 km/s | 2 solar radii | up to 1 | up to 100 W/kg |

Tier A's limits are the record launches, New Horizons' and Parker Solar Probe's, and one
upper stage's worth of burn; tier B's 4 solar radii is the heat shield studied for solar Oberth
missions; tier C is bounded only by the samples. The limits are inputs, set in one place.

## Exotic trajectory layers

The search draws from seven layers. Each layer gets an equal share of the samples, so the rare
families are searched as hard as the common ones, whatever their hit rates.

1. **Flyby chains.** Up to four flybys among Venus, the Earth, Mars, Jupiter, Saturn, Uranus and
   Neptune, in any order the planets' positions allow, including Earth flybys a year or two after
   launch to pump up speed and the Jupiter-Saturn line-up that recurs every 20 years, next in the
   late 2030s.
2. **Powered flybys.** The same chains with a burn at each closest approach, where a burn adds
   the most speed.
3. **Sun dives.** A Jupiter flyby that cancels the orbital speed, or a Venus and Earth ladder as
   Parker Solar Probe flew, dropping to a few solar radii; one burn there, or two burns on two
   passes.
4. **Sails.** Spiral or dive in with the sail edge-on to the Sun, turn it face-on at the closest
   point; with or without a Jupiter flyby first; the sail cast off once it stops helping.
5. **Electric engines.** Continuous thrust steered by a few sampled angles that change over the
   flight, alone or with flybys.
6. **Hybrids.** A burn at the Sun followed by electric thrust, and a sail with an Oberth burn at
   the closest point.
7. **Out of the plane of the planets.** Any of the above aimed well out of the ecliptic, which
   costs speed but may suit a direction of interest; reported separately.

Hits are rare in most layers, so the survey runs in rounds by the *cross-entropy method*: after
each round of samples, the best one per cent in each layer set new, narrower ranges around
themselves, and the next round samples there. Three rounds of 10 million samples is the plan;
every round keeps its own seed, so the run stays reproducible.

## What the program samples

Each sample draws from its own random stream, `Philox(seed, stream=sample)`, so a run gives the
same result on any number of cores ([decision 0028](../decisions/0028-philox-random-numbers.md)).

| Variable | Range | Distribution |
| --- | --- | --- |
| Launch date | 2028 January 1 to 2040 December 31 | Uniform |
| Layer and sequence | One of the seven layers above, then its flyby order | Equal share per layer |
| Leg flight times | Per leg, from a quarter to twice the Hohmann transfer time | Uniform |
| Launch C3 | 0 to a cap, 200 by default, swept up to 10,000 for the boundary | Uniform |
| Flyby closest distance | 1.1 to 10 planet radii (Jupiter 1.1 to 30) | Uniform in its logarithm |
| Burn at a flyby or at the Sun | 0 to a cap, 0 to 50 km/s for the boundary | Uniform |
| Closest distance to the Sun | 2 to 20 solar radii for burns, 0.05 to 0.3 au for sails | Uniform in its logarithm |
| Sail β | 0 to 1 | Uniform |
| Electric jet power per kilogram | 0 to 100 W/kg, exhaust 20 to 100 km/s | Uniform |

A second, smaller Monte Carlo runs around each hit: it scatters the launch energy (0.1 per cent),
the launch direction (0.01 degree), the burn sizes (1 per cent) and their timing (1 hour), and
reports the fraction that still succeeds, the chance that the trajectory works as flown.

## Results: the top ten for each bound

The report has one table per time bound (10, 15, 20 and 25 years), per reading (fixed and
moving) and per tier (A, B and C). Each table holds the top ten candidates, **ranked by the
date they pass Voyager 1's distance, earliest first**, so the first row beats Voyager soonest.
Ties go to the lower launch energy. Every candidate in a table has passed its dispersion run
with at least a 90 per cent chance of success, so a fragile one cannot top a list. Columns:
launch date, layer and flyby order, launch C3, each burn, closest distance to the Sun, sail β
or engine power, crossing date, distance at the bound, its margin past Voyager, and the chance
of success.

A bound and tier with no hit is a result too. Its table then lists the ten *closest misses*,
ranked by how far short of Voyager's distance they are at the bound, so "impossible in ten
years with today's rockets" comes with how far short the best attempts fall.

## How a trajectory is followed

Three stages, cheap to dear, each keeping only what the next needs.

1. **Survey with patched conics, three rounds of 10 million samples.** Each leg between planets is a
   Kepler orbit about the Sun, found from its two end positions and flight time by solving
   *Lambert's problem*, with Izzo's method (2015), written from the paper. At a planet, a flyby
   turns the arrival velocity by an angle set by the closest distance, and a burn there makes up
   any difference in speed. Planet positions come from ERFA's `plan94` (Simon et al. 1994). The
   final leg is a hyperbola about the Sun, whose distance at any time has a closed form, so the
   crossing time against both readings is exact for that model. Thrust from a sail or an
   electric engine has no closed form; those samples go straight to stage 2.
2. **Refinement with every planet's pull, about 100,000 trajectories.** The best and the
   borderline samples from stage 1, in every layer and tier, are followed for 25 years with
   `solve_ivp(method="DOP853")`: the Sun, the eight planets and the thrust, if any, in the
   force function, with tolerances of 1e-10. An event records each time the distance from the
   Sun passes Voyager 1's under either reading, so one run answers all four bounds; further
   events record closest approaches and stop a run that passes closer to the Sun than its heat
   limit. A shooting step with `optimize.least_squares` adjusts the launch velocity so each
   flyby still hits its target closest distance.
3. **Dispersion runs around each hit**, the second Monte Carlo above, through stage 2's
   propagator.

Positions are in au, times in days of TDB, the time scale of solar-system ephemerides, and the
frame is ERFA's ICRS-aligned J2000.0 frame. The Sun's mass parameter is the IAU's nominal
1.3271244e20 m³/s².

## What Baryon has and lacks

A probe program, 70 lines, ran 1,024 random launches inside `prange`, each drawing from its own
`Philox` stream, following ten years of the Sun's and Jupiter's pull with
`solve_ivp(method="DOP853")`, Jupiter from `plan94` on every force call, and a terminal event at
30 au. It built and ran, giving the same count on every run.

| Need | Status in Baryon |
| --- | --- |
| Reproducible parallel random numbers | `random.Philox` and `uniform()`; built |
| Parallel loop over samples | `prange`; built, and `solve_ivp` runs inside it (probe) |
| Adaptive integrator with dense output and events | `solve_ivp` with RK45 and DOP853, `events=`, `terminal=`, `direction=`; built (rows 3.19.7 to 3.19.9) |
| Planet positions, approximate | `erfa.plan94`, good to 87″ for the giant planets; built |
| Earth's position and velocity | `erfa.epv00`; built |
| Planet positions, accurate | `get_body` with a [JPL ephemeris file](../reference/jpl-ephemeris.md) that the user names (row 4.2.4.7); built |
| Root finding and shooting | `optimize.brentq` and `optimize.least_squares`; built |
| Vectors that read as their formulas | Structs with operators ([decision 0081](../decisions/0081-operator-rules.md)); built |
| Dates and time scales | `erfa` calendar and time-scale routines, AstroBaryon `Time`; built |
| Results out | `DataFrame.to_csv`, Parquet, and `savefig` to PNG and PDF; built |
| Timing a phase | `time.perf_counter`, row 1.13.19; built |
| Lambert's problem | Not in the library; written in the program (row 4.11.2). A library version would be its own row, asked for once the program shows the shape |
| Where an application program lives | `bench/applications/`, by the amendment to [decision 0003](../decisions/0003-benchmark-suite.md); there |

The two limits the probe met in December are gone in 1.0.0: a two-dimensional `Fixed` value is built
row by row, `Mat3((1.0, 0.0, 0.0), ...)`, and `Array[f64, 1].zeros(n)` compiles.

`plan94`'s error at Jupiter, up to 87″ seen from the Sun, is about 330,000 km, a few Jupiter
radii. The survey is self-consistent, since every stage and the reference use the same planets,
so the answer to "how much does it take" stands. Flying a real flyby needs the JPL ephemeris.

## Checking the answers

Each reference runs outside the repository; the program's tests carry recorded values only.

| What | Reference | Licence | Agreement expected |
| --- | --- | --- | --- |
| Lambert solutions | `lamberthub` 1.0.0, Izzo's solver, on 10,000 random cases | Apache-2.0 | 1e-10 relative |
| Lambert solutions, second opinion | `hapsira` 0.18.0, the maintained fork of `poliastro` | MIT | 1e-10 relative |
| Propagation, step for step | SciPy's `solve_ivp`, DOP853, with `pyerfa`'s `plan94` in the force function | BSD-3-Clause | about 8 digits, as row 3.19.10 found |
| Independent physics | REBOUND 5.2.5, IAS15 integrator, same initial states | GPL-3.0 | 1e-6 au after ten years without close flybys |
| Patched-conic sequences | `pykep` 3.1.0 | MPL-2.0 | Same arrival speeds to 1e-8 |
| Known missions | Voyager 1 (launched 1977) and New Horizons (2006) from published launch states | Published facts | Distances at ten years within the planets model's error |

Licences, as the chief designer asked to see them in detail. Nothing here is copied or translated
into Baryon: Lambert's solver is written from Izzo's published paper. The Apache, MIT, BSD and MPL
tools could be read and adapted under their terms if ever needed. REBOUND is GPL-3.0: running it
and comparing its numbers imposes nothing, but its source must not be read for the program or
translated, which nothing here needs. Using REBOUND loses no accuracy; avoiding its code costs
nothing, since IAS15 is published.

Voyager 1's distance follows the orbit whose elements NASA publishes for the time after Saturn
([planetary voyage](https://science.nasa.gov/mission/voyager/planetary-voyage)). It gives 172.44 au
from the Sun for 2026 November 18 and the distances in the tables above.

## Run size and speed

Measured with release builds on the 4-core cloud machine, 2026-12-20:

| Probe: 1,024 ten-year flights, Sun and Jupiter | Time |
| --- | --- |
| Baryon, 4 cores | 0.14 s wall, 0.54 ms of processor time per flight |
| SciPy 1.18.1 `solve_ivp` with `pyerfa`, 1 core | 18 ms per flight |

So Baryon is 33 times faster on one core and about 130 times on four. Timed again on 2026-12-31
with the compiler after 1.0.0, on another machine of the same kind, a flight took 0.48 ms and
SciPy's 22.8 ms, 47 times as long; the estimates below keep the smaller figure. The force function
is called a few thousand times per flight, and Python pays its interpreter and array overheads on
every call; Baryon compiles the call into the integrator's loop. With all eight planets, each
force call costs about eight `plan94` calls, and every flight now runs 25 years, so a flight is
estimated at 8 to 12 ms, or less with planet positions tabulated once a day and interpolated.

Estimated full run, to be measured by row 4.11.6. The Python column is the Baryon column times
the probe's measured 33, an estimate until the twin of row 4.11.5 is timed:

| Stage | Size | Baryon, 4 cores | Python, 4 processes |
| --- | --- | --- | --- |
| 1, survey | 3 rounds of 10 million samples, 1 to 5 Lambert solves each | 2 to 5 minutes | 1 to 3 hours |
| 2, refinement | 100,000 flights of 25 years | 5 to 10 minutes | 3 to 6 hours |
| 3, dispersion | 500 runs for each of up to 500 candidates | 15 to 25 minutes | 8 to 14 hours |
| Whole run | | 20 to 40 minutes | 12 to 23 hours |

A compiled C++ comparison is REBOUND for stage 2's physics alone, which row 4.11.6 times too.

## Rows

In [`ROADMAP.md`](../../ROADMAP.md), Phase 4, in build order:

| Row | What |
| --- | --- |
| 4.11 | The whole program, in `bench/applications/fast_escape/` |
| 4.11.1 | This plan |
| 4.11.2 | Lambert's problem and the patched-conic survey, stage 1: flyby chains, powered flybys and Sun dives, in cross-entropy rounds |
| 4.11.3 | Refinement with every planet's pull over 25 years, stage 2, crossings against all four bounds, and the dispersion runs, stage 3 |
| 4.11.4 | Thrust: solar sail and electric engine force terms, and the sail, electric and hybrid layers |
| 4.11.5 | The Python reference twin and the validation table above |
| 4.11.6 | Measured benchmark, plots of the boundary, and the results report: top ten per bound, reading and tier, or the ten closest misses |

The prototype is stages 1 and 2 with the chemical and burn-at-the-Sun layers, rows 4.11.2 and
4.11.3, which already answer "can a launch do it in 10, 15, 20 or 25 years, and with how big a
burn". Thrust, the twin and the report follow.
