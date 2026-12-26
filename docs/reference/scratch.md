# Arrays larger than memory: `scratch`

A program that calls `scratch.allow()` may make arrays that do not fit in the memory of the
computer. Such an array lies in a file on disk, and the system reads and writes the parts that the
program is using. Nothing else changes: it is an `Array` like any other. This works on Linux. The
module is a **preview**: [1.0.0 does not promise](README.md#what-100-promises) to keep it as it is.

```python
import scratch


def main() -> Raises[None, OSError]:
    scratch.allow()
    # 40 frames of 200 by 300 numbers. With 4,000 of 4,096 by 4,096 this takes 250 GiB, and the
    # program stays the same.
    frames, rows, columns = 40, 200, 300
    cube = Array.zeros((frames, rows, columns), f32)
    for k in range(frames):
        cube[k, :, :] = f32(k)
    # Frame after frame, in the order in which they lie on disk.
    mean = Array.zeros((rows, columns), f64)
    for k in range(frames):
        for i in prange(rows):
            for j in range(columns):
                mean[i, j] += f64(cube[k, i, j]) / f64(frames)
    print(mean[0, 0], mean[199, 299])
```

```text
19.5 19.5
```

## Who decides

| How | What it does |
| --- | --- |
| Neither of the below | Every array lies in memory, as always |
| `scratch.allow()` | Large arrays that do not fit go to `/var/tmp` from now on |
| `scratch.allow("/data")` | They go to a folder that the program names |
| `BARYON_SCRATCH=/data ./program` | They go to a folder that the person running the program names, whether the program asks or not, and whichever it names |
| `BARYON_SCRATCH= ./program` | None goes to disk, also when the program asks |

`allow` holds for the arrays made after it, and moves none that is there. A second call with another
folder holds for the arrays after that. If the folder in `BARYON_SCRATCH` cannot be used, the
program stops at its start with a message and the exit status 1.

`import scratch` reads the program's own `scratch.byn`, or its folder `scratch`, if there is one.

## Which arrays go to disk

An array of 64 MiB or more goes to disk when it is larger than what is left of the memory, less an
eighth of the whole memory, which stays free for the rest. In a container that limits its memory,
that limit counts. Large arrays that the program has made and not filled yet are counted in full.

Everything that holds its elements in one block counts as an array here: an `Array`, a `list`, a
column of a table, a picture. A text always stays in memory. So do arrays smaller than 64 MiB, and
many of those can still fill the memory together.

All arrays on disk together take at most half of what was free there before the first. The room is
reserved before the array is used, so a full disk shows where the array is made, and so does a limit
of your account on the size of a file (`ulimit -f`). If it fits neither in memory nor on disk, the
program stops there:

```text
panic: out of memory: an array of 250.0 GiB does not fit, and `/var/tmp`, the folder for large
arrays, cannot hold it: it is larger than what is left. 120.4 GiB are left of the most that arrays
may take there, half of what was free; BARYON_SCRATCH names another folder
```

An array of zeros that is hardly written to takes little memory, and would fit where its size does
not. With the disk allowed and full, the program stops there all the same.

## Which folder

`/var/tmp` lies on a disk on every Linux. `/tmp` is held in memory on many, so it is never chosen. A
folder that is held in memory is refused, and one whose disk cannot reserve room for a file.

A folder on another computer, such as the `/scratch` of a computing cluster, is taken only from
`BARYON_SCRATCH`: only the person who runs the program knows whether the connection bears it. If the
connection is lost, the program waits until it is back.

## Who can read what lies there

- The file has no name in the folder and only its user's rights, so no other user can open it. The
  computer's administrator can.
- It is **not encrypted**. It is gone when the array is freed and when the program ends, also after
  a crash. What was in it can stay on the disk until something else is written there, as with every
  file that is deleted.
- On another computer the file may have a name while the program runs, and may stay there if this
  computer loses its power.

For numbers that must not touch a disk, run the program with `BARYON_SCRATCH=`.

## Cost

An array on disk is as fast as the disk. Seconds for 48 frames of 4,096 by 4,096 `f32`, 3.2 GB, on 4
cores with a fast solid-state disk (3 GB a second), in memory and with a limit of 1.5 GB:

| What the loop does | In memory | On disk |
| --- | --- | --- |
| Fills the array frame by frame | 0.24 | 2.3 |
| Averages the frames, one after the other | 0.13 | 2.9 |
| Reads one number at a random place, in microseconds | 0.28 | 83 |

- **What suits it:** loops that go through the array in the order in which it lies, the last index
  fastest, and that do much with each part before they go on to the next. What fits in memory is
  read from the disk only once.
- **What does not:** loops that jump about, such as down the columns of a large matrix, a sort, or
  products of large matrices. They can take hundreds of times as long.
- **A program that does not ask pays nothing to speak of.** It reads one environment variable when
  it starts, and an array of 64 MiB or more takes about 70 more machine instructions, too few to
  measure beside the 0.2 milliseconds that the system takes for such an array. Smaller arrays take
  none.
- **A program that asks** pays about 0.3 milliseconds for each array of 64 MiB or more, to see how
  much memory is left.

## Errors

`allow` raises [`OSError`](files-and-processes.md#errors-oserror) when the folder does not exist, is
none, cannot be written to, is held in memory, is on another computer, or cannot reserve room. A
disk that breaks while the program reads from it stops the program without a message.

## On a Mac

`allow` does nothing and `BARYON_SCRATCH` is not read. macOS moves memory to its own disk space when
it runs short, up to what is free on the start volume.
