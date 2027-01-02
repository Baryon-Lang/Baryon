# 0136. `cluster` follows `scipy.cluster`

Status: Proposed
Date: 2027-01-02
Roadmap: 3.22.22, 3.22.23

## Context

Grouping points that lie close together is everyday work in astronomy, biology and the analysis of
surveys: stars that move together, spectra of one shape, samples of one kind. SciPy has it in
`scipy.cluster`, and Baryon has nothing for it. A module needs a name before its first function
ships, because every program then depends on it.

[Decision 0054](0054-scipy-module-names.md) names SciPy's parts by the last word of their names, and
`signal` ([0115](0115-signal-follows-scipy.md)) followed it. This module would be the first of them
to come after 1.0.0.

## Decision

The standard library gains `cluster`, as 0054 has it.

- **Modules.** `cluster.hierarchy` has the functions of `scipy.cluster.hierarchy`, and `cluster.vq`
  those of `scipy.cluster.vq`. `cluster` itself holds nothing else, as in SciPy. Moving a program
  over is dropping `scipy.` from its imports.
- **Results.** SciPy's names, arguments, defaults and numbers, with equally near clusters joined in
  SciPy's order. The dict of `dendrogram` is the struct `Dendrogram` with its keys as fields.
- **Failures.** A bad argument is a bug and panics with SciPy's message, as in 0040.
- **Drawing.** `dendrogram` draws on the axes it is given, `ax=`. Without them it returns the layout
  and the program carries no plotting code.
- **Programs with a `cluster` of their own.** Their file or folder wins, as
  [decision 0105](0105-what-1-0-0-promises.md), point 5, has it for every module added after 1.0.0.
  It wins as a whole: a program with a `cluster.byn` can't import `cluster.hierarchy`.

## Alternatives

- **In `stats` or `spatial`.** No new name, and nobody would look there. SciPy's users would have to
  learn a second place for each function.
- **A name of our own**, such as `grouping`. `cluster` is a word astronomers use for stars, so a
  program is likely to have a file of that name. Point 5 of 0105 takes care of that, and the name
  SciPy's users look for stays.
- **scikit-learn's classes**, `KMeans` and `AgglomerativeClustering`. They are what machine learning
  uses, and a module for them can come beside this one. SciPy's functions come first, since the rest
  of the library follows SciPy.

## Consequences

- `cluster` becomes a name of the standard library for good.
- What `scipy.cluster` has and `cluster` lacks is listed in the reference, on
  [Clusters in a tree](../reference/cluster-hierarchy.md) and
  [Clusters round centres](../reference/cluster-vq.md).
