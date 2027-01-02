//! Long ECSV and CSV files read by `Table.read` on every core (roadmap 4.2.6.29): the file is cut
//! into parts, and each row has to be the one that was written, wherever the cuts fall.

use super::{baryon_build, package, stderr};
use std::path::Path;
use std::process::Command;
use std::{fs, io};

/// Writes a table of 20,000 rows line by line in seven ways and reads each back: with spaces and
/// with commas between the fields, with each kind of line end, with line ends inside quotes, with
/// lines to skip, and with doubled quotes, which only the reading of one row after another
/// takes out. Then it spoils a row in the middle.
const PROGRAM: &str = r##"
from astrobaryon import units as u
from astrobaryon.table import Table

ROWS: Final = 20000


class Row(Struct):
    name: str
    id: int
    ra: Quantity[u.deg]


def name_of(row: int, way: int) -> str:
    """The text of row `row`: every third holds separators, and in some ways a line end or a
    quote."""
    if row % 3 != 0:
        return f"M{row}"
    if way == 4 and row % 7 == 0:
        return f"two\nlines, {row}"
    if way == 6 and row % 7 == 0:
        return f"a \"quoted\" {row}"
    return f"NGC {row}, é"


def write(way: int, spoiled: int) -> Raises[None, OSError]:
    """Writes the file in the way `way`, with one field too few in the row `spoiled`."""
    end = "\r\n" if way == 2 else "\r" if way == 3 else "\n"
    split = "," if way % 2 == 1 else " "
    lines = ["# %ECSV 1.0", "# ---"]
    if split == ",":
        lines.append("# delimiter: ','")
    lines.append("# datatype:")
    lines.append("# - {name: id, datatype: int64}")
    lines.append("# - {name: name, datatype: string}")
    lines.append("# - {name: ra, unit: arcmin, datatype: float64}")
    lines.append("# schema: astropy-2.0")
    lines.append(split.join(["id", "name", "ra"]))
    for row in range(ROWS):
        name = name_of(row, way)
        if row % 3 == 0:
            name = "\"" + name.replace("\"", "\"\"") + "\""
        fields = [str(row), name, str(60.0 * float(row) + 30.0)]
        if row == spoiled:
            fields.pop()
        lines.append(split.join(fields))
        if way == 5 and row % 11 == 0:
            lines.append("  # a remark" if row % 2 == 0 else "")
    with open("long.ecsv", "w", newline="") as out:
        out.write(end.join(lines) + end)


def main() -> Raises[None, OSError | ValueError]:
    for way in range(7):
        write(way, -1)
        table: DataFrame[Row] = Table.read("long.ecsv")
        wrong = 0
        for row in range(len(table)):
            same = table["id"][row] == row and table["name"][row] == name_of(row, way)
            if not same or table["ra"][row] != (float(row) + 0.5) * u.deg:
                wrong += 1
        print(way, len(table), wrong)
    write(0, 12345)
    try:
        spoiled: DataFrame[Row] = Table.read("long.ecsv")
        print(len(spoiled))
    except ValueError as error:
        print(error.message)
"##;

/// The command that runs `executable` on `one_core`, which is how a program gets one thread: the
/// runtime takes a thread for each core that the system lends the process, and reads no variable.
/// Only Linux can lend a process one core, so elsewhere the program runs on all of them.
fn run_on(executable: &Path, one_core: bool) -> io::Result<Command> {
    if !(one_core && cfg!(target_os = "linux")) {
        return Ok(Command::new(executable));
    }
    let status = fs::read_to_string("/proc/self/status")?;
    let allowed = (status.lines()).find_map(|line| line.strip_prefix("Cpus_allowed_list:"));
    let first = allowed.and_then(|list| list.trim().split(['-', ',']).next());
    let mut command = Command::new("taskset");
    command.args(["-c", first.unwrap_or("0")]).arg(executable);
    Ok(command)
}

/// Every row of a long file is read as it was written, and a row with a field too few is named,
/// with the file cut in parts for several threads and read by one.
#[test]
fn a_long_ecsv_file_is_read_whole() -> io::Result<()> {
    let directory = package("table-ecsv-parts", &[("main.byn", PROGRAM.trim_start())])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    for one_core in [true, false] {
        let run = run_on(&executable, one_core)?
            .current_dir(&directory)
            .output()?;
        assert_eq!(stderr(&run), "");
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            concat!(
                "0 20000 0\n1 20000 0\n2 20000 0\n3 20000 0\n4 20000 0\n5 20000 0\n6 20000 0\n",
                "long.ecsv: row 12346 has 2 fields, and the table has 3 columns\n",
            )
        );
    }
    Ok(())
}
