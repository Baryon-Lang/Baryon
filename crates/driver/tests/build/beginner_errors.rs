//! What a program prints when it ends with one of the errors a beginner meets first (roadmap
//! 4.2.19.37): a file that is not there, a folder that is not there, a file that is there already,
//! a column the file does not have, and two arrays of different lengths. Each says what to do.

use super::{baryon_build, error_report, package, stderr};
use std::process::Command;
use std::{fs, io};

/// Runs a `main` with the lines `body`, after `imports`, in a folder of its own, and returns what
/// it printed to standard error, without the calls and with `HERE` for the path of that folder.
fn report(name: &str, imports: &str, body: &[&str]) -> io::Result<String> {
    let lines = format!("    {}\n", body.join("\n    "));
    let program =
        format!("{imports}\n\n\ndef main() -> Raises[None, OSError | ValueError]:\n{lines}");
    let directory = package(name, &[("main.byn", &program)])?;
    fs::write(directory.join("stars.csv"), "ra,dec\n1.5,2.5\n")?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(!ran.status.success());
    let here = fs::canonicalize(&directory)?;
    Ok(error_report(&ran).replace(&here.display().to_string(), "HERE"))
}

/// A missing file is looked for where the program was started, which the report names. A path from
/// the root says it already.
#[test]
fn a_missing_file_says_where_it_was_looked_for() -> io::Result<()> {
    assert_eq!(
        report(
            "missing-fits-file",
            "import fits",
            &["print(fits.getdata(\"m31.fits\").shape)"]
        )?,
        "error: OSError: [Errno 2] No such file or directory: 'm31.fits'\n  \
         = note: there is no such file in HERE, where the program was started\n"
    );
    assert_eq!(
        report(
            "missing-rooted-file",
            "",
            &["print(open(\"/m31.txt\").read())"]
        )?,
        "error: OSError: [Errno 2] No such file or directory: '/m31.txt'\n"
    );
    Ok(())
}

/// A program's own class called `OSError`, whose `errno` and `filename` are of other types, is
/// reported as any error is, without the note.
#[test]
fn a_class_called_oserror_of_the_program_gets_no_note() -> io::Result<()> {
    let program = "\
class OSError(Exception):
    errno: str
    filename: int

    def __str__(self) -> str:
        return f\"{self.errno} on page {self.filename}\"


def main() -> Raises[None, OSError]:
    raise OSError(\"torn\", 2)
";
    let directory = package("own-oserror", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(error_report(&ran), "error: OSError: torn on page 2\n");
    Ok(())
}

/// A plot saved in a folder that was never made names the folder.
#[test]
fn a_missing_folder_is_named() -> io::Result<()> {
    let body = [
        "ax = plt.axes()",
        "ax.plot(Array([1.0, 2.0]), Array([3.0, 4.0]))",
        "ax.savefig(\"plots/m31.png\")",
    ];
    assert_eq!(
        report("missing-plot-folder", "import byplot as plt", &body)?,
        "error: OSError: [Errno 2] No such file or directory: 'plots/m31.png'\n  \
         = note: there is no folder plots in HERE, where the program was started\n"
    );
    Ok(())
}

/// Writing an image over a file gives `AstroPy`'s message, which says how.
#[test]
fn an_image_over_a_file_says_how_to_replace_it() -> io::Result<()> {
    assert_eq!(
        report(
            "image-over-a-file",
            "import fits",
            &["fits.writeto(\"stars.csv\", Array.zeros((2, 2)))"]
        )?,
        "error: OSError: File stars.csv already exists. If you mean to replace it then use the \
         argument \"overwrite=True\".\n"
    );
    Ok(())
}

/// A column that a CSV file does not have is answered with those it has.
#[test]
fn a_missing_column_lists_the_others() -> io::Result<()> {
    let imports = "class Star(Struct):\n    ra: f64\n    decl: f64";
    let body = [
        "stars: DataFrame[Star] = DataFrame.read_csv(\"stars.csv\")",
        "print(stars)",
    ];
    assert_eq!(
        report("missing-csv-column", imports, &body)?,
        "error: ValueError: stars.csv: the header has no column 'decl'; it has ra, dec\n"
    );
    Ok(())
}

/// A plot of arrays of different lengths says both.
#[test]
fn a_plot_of_uneven_arrays_says_both_lengths() -> io::Result<()> {
    let body = [
        "ax = plt.axes()",
        "ax.plot(Array([1.0, 2.0]), Array([3.0, 4.0, 5.0]))",
    ];
    let found = report("uneven-plot", "import byplot as plt", &body)?;
    assert_eq!(
        found.lines().next(),
        Some("panic: assertion failed: plot needs x and y of the same length: x has 2 and y has 3")
    );
    Ok(())
}
