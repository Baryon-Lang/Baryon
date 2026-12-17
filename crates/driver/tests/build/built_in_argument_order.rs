//! Built-in calls compute their arguments left to right, as the reference promises and Python does
//! (roadmap 1.9.1135 to 1.9.1145, 1.9.1154 and 1.9.1175). Before, lowering computed some arguments
//! of built-in methods, slices, comparisons and keyword calls out of source order: a later argument
//! that moves a value ran before an earlier one that raises, so the handler read or dropped a value
//! that was already gone. This sweep puts every such form through one program: in each, a call that
//! raises comes first and a call that moves `s` second, and the handler moves `s` again. An
//! assignment computes its value before its target, so there the raising call is the value. Each
//! argument is computed once: `h5by.File(path, "w")` computed its path twice (roadmap 1.9.867). The
//! program runs in its package's directory, where it writes three small files. Under Valgrind,
//! where there is one, nothing is read after it is freed, freed twice or lost.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// Every built-in form in [`PROGRAM`] leaves `s` alone when an earlier argument raises.
#[test]
fn a_raising_argument_runs_before_a_later_move() {
    let directory = package("built-in-argument-order", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let ran = if there {
        Command::new("valgrind")
            .args([
                "--quiet",
                "--error-exitcode=99",
                "--leak-check=full",
                "--errors-for-leak-kinds=definite",
                "--show-leak-kinds=definite",
            ])
            .arg(&executable)
            .current_dir(&directory)
            .output()
            .unwrap()
    } else {
        Command::new(&executable)
            .current_dir(&directory)
            .output()
            .unwrap()
    };
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), PRINTED);
}

/// One function per built-in form; each prints its name and the length of the moved text.
const PROGRAM: &str = r#"import fits
import h5by
import os
import special
import subprocess
from netCDF4 import Dataset


class Boom(Exception):
    pass


class Row(Struct):
    name: str


class Pair(Struct):
    a: i64 | None
    b: i64 | None


class Point(Struct):
    x: i64


def owned() -> str:
    return f"heap_allocated_string_payload_{12345}"


def fail_int() -> Raises[int, Boom]:
    raise Boom()


def fail_str() -> Raises[str, Boom]:
    raise Boom()


def fail_bool() -> Raises[bool, Boom]:
    raise Boom()


def fail_array() -> Raises[Array[f64, 1], Boom]:
    raise Boom()


def fail_frame() -> Raises[DataFrame[Point], Boom]:
    raise Boom()


def fail_float() -> Raises[float, Boom]:
    raise Boom()


def fail_header() -> Raises[fits.Header, Boom]:
    raise Boom()


def take(s: Owned[str]) -> str:
    return s + "!"


def take_int(s: Owned[str]) -> int:
    return len(s) - len(s)


def take_bool(s: Owned[str]) -> bool:
    return len(s) > 0


def take_float(s: Owned[str]) -> float:
    return float(len(s))


def take_step(s: Owned[str]) -> int:
    return len(s) - len(s) + 1


def take_frame(s: Owned[str]) -> DataFrame[Row]:
    return DataFrame([Row(s)])


def take_array(s: Owned[str]) -> Array[f64, 1]:
    return Array([1.0, float(len(s))])


def take_column(s: Owned[str]) -> Array[i64, 1]:
    return Array([len(s)])


def append():
    lists: list[list[str]] = [["a"]]
    s = owned()
    try:
        lists[fail_int()].append(take(s))
    except Boom:
        print("append", len(take(s)))


def membership():
    dicts: list[dict[str, int]] = [{"a": 1}]
    s = owned()
    try:
        print(fail_str() in dicts[take_int(s)])
    except Boom:
        print("membership", len(take(s)))


def fill_with_a_dictionary():
    frame = DataFrame([Pair(1, None), Pair(None, 2)])
    s = owned()
    try:
        print(len(frame.fillna({"b": fail_int(), "a": take_int(s)})))
    except Boom:
        print("fillna", len(take(s)))


def list_slice():
    numbers: list[int] = [10, 20, 30, 40]
    s = owned()
    try:
        print(len(numbers[fail_int():3:take_step(s)]))
    except Boom:
        print("list slice", len(take(s)))


def text_slice():
    word = "abcdef"
    s = owned()
    try:
        print(word[fail_int():3:take_step(s)])
    except Boom:
        print("text slice", len(take(s)))


def text_column_compare():
    s = owned()
    try:
        print(len(fail_str() == take_frame(s)["name"]))
    except Boom:
        print("compare", len(take(s)))


def print_keywords():
    s = owned()
    try:
        print("a", "b", flush=fail_bool(), sep=take(s))
    except Boom:
        print("print", len(take(s)))


def replace_keywords():
    s = owned()
    try:
        print("hello world".replace(new=fail_str(), old=take(s)))
    except Boom:
        print("replace", len(take(s)))


def special_keywords():
    s = owned()
    try:
        print(len(special.xlogy(y=fail_array(), x=take_array(s))))
    except Boom:
        print("xlogy", len(take(s)))


def array_arithmetic():
    s = owned()
    try:
        print(len(fail_array() + take_array(s)))
    except Boom:
        print("array add", len(take(s)))


def assign():
    s = owned()
    try:
        print(len(fail_frame().assign(y=take_column(s))))
    except Boom:
        print("assign", len(take(s)))


def array_fill():
    arrays = [Array([1.0, 2.0])]
    s = owned()
    try:
        arrays[fail_int()].fill(take_float(s))
    except Boom:
        print("fill", len(take(s)))


def array_clip():
    arrays = [Array([1.0, 2.0])]
    s = owned()
    try:
        print(len(arrays[fail_int()].clip(take_float(s), 100.0)))
    except Boom:
        print("clip", len(take(s)))


def array_round():
    arrays = [Array([1.0, 2.0])]
    s = owned()
    try:
        print(len(arrays[fail_int()].round(take_int(s))))
    except Boom:
        print("round", len(take(s)))


def frame_head():
    frames = [DataFrame([Point(1)])]
    s = owned()
    try:
        print(len(frames[fail_int()].head(take_int(s))))
    except Boom:
        print("head", len(take(s)))


def frame_sort():
    frames = [DataFrame([Point(1)])]
    s = owned()
    try:
        print(len(frames[fail_int()].sort_values("x", ascending=take_bool(s))))
    except Boom:
        print("sort_values", len(take(s)))


def frame_fill():
    frames = [DataFrame([Pair(1, None)])]
    s = owned()
    try:
        print(len(frames[fail_int()].fillna(take_int(s))))
    except Boom:
        print("fillna scalar", len(take(s)))


def array_slice():
    numbers = Array([1.0, 2.0, 3.0])
    s = owned()
    try:
        print(len(numbers[fail_int():3:take_step(s)]))
    except Boom:
        print("array slice", len(take(s)))


def run_keywords() -> Raises[None, OSError]:
    s = owned()
    try:
        done = subprocess.run(["true"], timeout=fail_float(), input=take(s))
        print(done.returncode)
    except Boom:
        print("run", len(take(s)))


def make_directories() -> Raises[None, OSError]:
    s = owned()
    try:
        os.makedirs(fail_str(), exist_ok=take_bool(s))
    except Boom:
        print("makedirs", len(take(s)))


def read_csv() -> Raises[None, OSError | ValueError]:
    s = owned()
    try:
        frame: DataFrame[Point] = DataFrame.read_csv(fail_str(), nrows=take_int(s))
        print(len(frame))
    except Boom:
        print("read_csv", len(take(s)))
    s = owned()
    try:
        later: DataFrame[Point] = DataFrame.read_csv(
            "in.csv", nrows=fail_int(), skiprows=take_int(s)
        )
        print(len(later))
    except Boom:
        print("read_csv keywords", len(take(s)))


def to_csv() -> Raises[None, OSError]:
    frame = DataFrame([Point(1)])
    s = owned()
    try:
        frame.to_csv("out.csv", header=fail_bool(), na_rep=take(s))
    except Boom:
        print("to_csv", len(take(s)))


def fits_table() -> Raises[None, OSError | ValueError]:
    s = owned()
    try:
        frame: DataFrame[Point] = fits.getdata(fail_str(), take_int(s))
        print(len(frame))
    except Boom:
        print("getdata", len(take(s)))


def fits_write_table() -> Raises[None, OSError | ValueError]:
    s = owned()
    try:
        fits.writeto(fail_str(), take_frame(s))
    except Boom:
        print("writeto table", len(take(s)))


def fits_write_image() -> Raises[None, OSError]:
    s = owned()
    try:
        fits.writeto("image.fits", Array([1.0]), header=fail_header(), overwrite=take_bool(s))
    except Boom:
        print("writeto image", len(take(s)))


def save_text() -> Raises[None, OSError]:
    s = owned()
    try:
        Array.savetxt(fail_str(), take_array(s))
    except Boom:
        print("savetxt", len(take(s)))


def hdf5() -> Raises[None, OSError | KeyError | ValueError]:
    f = h5by.File("out.h5", "w")
    s = owned()
    try:
        f.create_dataset("x", data=fail_array(), shuffle=take_bool(s))
    except Boom:
        print("create_dataset", len(take(s)))
    s = owned()
    try:
        f.attrs[take(s)] = fail_array()
    except Boom:
        print("attrs", len(take(s)))


def next_path(counter: InOut[list[int]]) -> Raises[str, Boom]:
    counter.append(1)
    if len(counter) >= 2:
        raise Boom()
    return f"once_{len(counter)}.h5"


def open_once() -> Raises[None, OSError]:
    counter: list[int] = []
    try:
        f = h5by.File(next_path(counter), "w")
        print("h5by.File", len(counter))
    except Boom:
        print("h5by.File raised", len(counter))


def netcdf() -> Raises[None, OSError | ValueError]:
    ds = Dataset("out.nc", "w", format="NETCDF3_CLASSIC")
    ds.createDimension("t", 2)
    ds.createVariable(datatype="f8", varname="temp", dimensions=("t",))
    print("createVariable keywords")
    s = owned()
    try:
        ds.createVariable(dimensions=fail_str(), varname=take(s), datatype="f8")
    except Boom:
        print("createVariable", len(take(s)))


def main() -> Raises[None, OSError | ValueError | KeyError]:
    append()
    membership()
    fill_with_a_dictionary()
    list_slice()
    text_slice()
    text_column_compare()
    print_keywords()
    replace_keywords()
    special_keywords()
    array_arithmetic()
    assign()
    array_fill()
    array_clip()
    array_round()
    frame_head()
    frame_sort()
    frame_fill()
    array_slice()
    run_keywords()
    make_directories()
    read_csv()
    to_csv()
    fits_table()
    fits_write_table()
    fits_write_image()
    save_text()
    hdf5()
    netcdf()
    open_once()
"#;

/// What [`PROGRAM`] prints: every handler ran and still owned `s`.
const PRINTED: &str = "\
append 36
membership 36
fillna 36
list slice 36
text slice 36
compare 36
print 36
replace 36
xlogy 36
array add 36
assign 36
fill 36
clip 36
round 36
head 36
sort_values 36
fillna scalar 36
array slice 36
run 36
makedirs 36
read_csv 36
read_csv keywords 36
to_csv 36
getdata 36
writeto table 36
writeto image 36
savetxt 36
create_dataset 36
attrs 36
createVariable keywords
createVariable 36
h5by.File 1
";
