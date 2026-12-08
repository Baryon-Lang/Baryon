# Parquet files for the reader's tests

The build tests in [`../../build/frame_parquet.rs`](../../build/frame_parquet.rs) read these
files with `DataFrame.read_parquet` (roadmap 3.14.6.3) and compare what `to_parquet` writes
(roadmap 3.14.6.4) with one of them, so the tests show that Baryon reads
the files another library writes without that library running in the tests. The `types_*`
files, `other.parquet`, `dates.parquet` and `decimals.parquet` were written by polars 2.1.0
on Python 3.12, Linux x86-64. The `pages_v2*` files were put together by hand, since polars
writes data pages of version 1 only; polars reads from them the values the tests expect.

- `types_uncompressed.parquet`, `types_snappy.parquet`, `types_gzip.parquet`,
  `types_zstd.parquet` and `types_lz4.parquet` hold the same 120 rows, one file for each
  codec, in three row groups whose pages hold a few values each. The columns: `f` (`DOUBLE`,
  with missing values, infinities, signed zero, the smallest and the largest values), `g`
  (`FLOAT`), `a` to `d` (`INT32` and `INT64` marked as 8, 16, 32 and 64 bits, signed), `p` to
  `s` (the same, unsigned), `t` and `u` (`BOOLEAN`), `w` and `x` (text with commas, quotes,
  line ends and letters of several bytes), `z` (nothing but missing values) and `extra`,
  which the tests' schema leaves out. The whole numbers and `x` go through dictionaries and
  the rest are stored plainly.
- `types.csv` is those rows as CSV, written by the same script from the values it gave
  polars, with `<none>` for a missing value. The tests compare what Baryon reads, written
  with `to_csv`, with it byte for byte.
- `types_written.parquet` is what `to_parquet` wrote for the frame read from
  `types_snappy.parquet`, less `extra`. polars 2.1.0 reads it as a table equal to that one,
  with the same type for every column and every float the same bit for bit. Its two columns
  of text, `w` and `x`, and four of its columns of numbers each have a dictionary page, the
  others being too varied to gain from one, and the statistics of every column
  are those polars writes for the same table. The test that
  writes the frame again compares its bytes with this file, so a change to the writer shows.
  After a change that is meant, write the file again with the test's program and check it
  with polars: `a.equals(b, null_equal=True)` and `a.schema == b.schema`, where `a` is
  `types_snappy.parquet` without `extra` and `b` the new file.
- `statistics.parquet` is what `to_parquet` wrote for the nine columns of three rows in
  `tests/build/frame_parquet_statistics.rs`, kept for its statistics: zeros of each sign,
  NaN, missing values, a negative whole number, booleans and text. polars 2.1.0 read it and
  wrote the table again with `statistics=True`, and the missing count, the smallest value
  and the largest value of every column were the same bytes in both files, as was the
  `column_orders` entry of the metadata. After a change that is meant, write the file again
  with the test's program and make the same comparison; a short script that walks the
  Thrift metadata is enough.
- `pages_v2.parquet` and `pages_v2_gzip.parquet` hold ten rows in data pages of version 2:
  `n`, an `INT64` through a dictionary, in one page of bit-packed runs and one of repeated
  runs; `s`, text in two pages; `b`, booleans stored as runs; and `x`, a `DOUBLE` whose
  pages say they are not compressed, though the gzip file's other pages are.
- `delta.parquet` holds 300 rows in the encodings writers choose for the format's version 2,
  each column in two pages of version 2: `n`, `m` and `k` as `DELTA_BINARY_PACKED`, with the
  ends of the `INT64` and `INT32` ranges, whose differences wrap around, and one column of
  a single value; `s` as `DELTA_BYTE_ARRAY`; `t` as `DELTA_LENGTH_BYTE_ARRAY`, with missing
  values; and `x` and `y`, a `DOUBLE` and a `FLOAT`, as `BYTE_STREAM_SPLIT`. polars writes
  none of these, so the file is put together by hand; polars reads from it the values in
  `delta.csv`, which the same script writes.
- `other.parquet` holds three rows of what a schema can get wrong: a date, a timestamp, a
  decimal, a list, a column of whole numbers with a missing value, and one with a value
  past a `u8`.
- `dates.parquet` holds five rows of what `read_parquet` reads as raw numbers
  ([`../../build/frame_parquet_dates.rs`](../../build/frame_parquet_dates.rs)): dates from
  year 1 to year 9999, on both sides of 1970, with and without missing values; timestamps in
  milliseconds, microseconds and nanoseconds, one column with a time zone; decimals stored
  as `INT32` (`small`) and as `INT64` (`money`, `money_gap`, `units`), one value of 18
  digits; a decimal of 30 digits stored as bytes (`huge`), which the test reads into the
  wrong type; and a time (`clock`), which no field reads. The rows the test expects, read
  back by polars, equal the file's columns cast to `Int32`, `Int64` and `Float64`.
- `decimals.parquet` holds six rows of decimals stored as bytes
  ([`../../build/frame_parquet_decimals.rs`](../../build/frame_parquet_decimals.rs)), which
  is how polars writes a decimal of more than 18 digits and pyarrow every decimal: `price`
  and `price_gap` of 20 digits with 2 after the point, in 9 bytes, the second with missing
  values; `huge` of 38 digits with 10 after the point, `tiny` with 30 and `whole` with none,
  in 16 bytes, with values on both sides of zero, past 64 bits and at the largest 38 digits
  hold. The rows the test expects are Python's `float(Decimal(...))` of each value, but for
  the two of `huge` the test names.
- `decimals_delta.parquet` is `decimals.parquet` written again by pyarrow 26.0.1 with every
  column in `DELTA_BYTE_ARRAY` and no dictionary. pyarrow reads it as a table equal to the
  one in `decimals.parquet`, and the test expects the same rows from it.

The scripts that wrote these files, to record one again, are in
[`RECORDING.md`](RECORDING.md).

## `apache/`: files of other writers

Ten files of Apache's [`parquet-testing`](https://github.com/apache/parquet-testing)
collection, copied unchanged from its `data/` directory at commit
`0e00127a431f83388d38eebb22cf644d06e86a15`. They are licensed under the Apache License 2.0
and listed in [`THIRD-PARTY-NOTICES.md`](../../../../../THIRD-PARTY-NOTICES.md); the chief
designer agreed to carry about ten of them on 2026-11-21. They are the reader's check against
files it had no part in writing.

| File | Written by | Holds |
| --- | --- | --- |
| `alltypes_plain.parquet` | Impala 1.3.0 | 8 rows of plain values, not compressed |
| `alltypes_plain.snappy.parquet` | Impala 1.3.0 | 2 rows of plain values, Snappy |
| `alltypes_dictionary.parquet` | Impala 1.3.0 | 2 rows through dictionaries (`PLAIN_DICTIONARY`) |
| `datapage_v2.snappy.parquet` | parquet-mr 1.8.1 | 5 rows in version 2 pages, with a missing text and a list column |
| `delta_binary_packed.parquet` | parquet-mr 1.10.0 | 200 rows of `DELTA_BINARY_PACKED`, one column for each bit width from 0 to 64 |
| `delta_byte_array.parquet` | parquet-mr 1.10.0 | 1,000 rows of text as `DELTA_BYTE_ARRAY`, with missing values |
| `delta_encoding_optional_column.parquet` | parquet-mr 1.10.0 | 100 rows, whole numbers and text in the delta encodings, with missing values |
| `delta_length_byte_array.parquet` | not named in the file | 1,000 rows of text as `DELTA_LENGTH_BYTE_ARRAY`, Zstandard |
| `lz4_raw_compressed.parquet` | Arrow's C++ library (parquet-cpp 1.5.1) | 4 rows, `LZ4_RAW` |
| `rle_boolean_encoding.parquet` | not named in the file | 68 booleans as `RLE` in a version 2 page, with missing values, gzip |

Beside each is a `.csv` of the same name: the frame `read_parquet` gives, written by `to_csv`
with `na_rep="<none>"`. The schema of each is in the test,
`tests/build/frame_parquet_apache.rs`: every column a frame has a type for, each with
`| None`, less the `INT96` timestamp of the `alltypes` files and the list of `datapage_v2`.
Two files are read in part to keep the CSV files small: ten of the 66 columns of
`delta_binary_packed` (bit widths 0, 1, 7, 8, 31, 32, 33, 63 and 64, and `int_value`) and
three of the nine of `delta_byte_array`.

Each CSV was written by Baryon, not by polars, so it is only as good as this check, made
when it was written: the same program also wrote each frame with `to_parquet`, and polars
2.1.0 read that file as a table equal to the columns it reads from the Apache file, missing
values included. The check was run for every readable column of the two wide files as well.
