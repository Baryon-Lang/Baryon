//! `AstroBaryon`'s blocks of pixels, bit flags, `add_array`, `subpixel_indices`,
//! `discretize_model` and `kernel_arithmetics` (roadmap 4.2.15.6), against the results `AstroPy`
//! 8.0.3 recorded in `tests/fixtures/astrobaryon_nddata_tools/`, and `AstroPy`'s errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// 168 recorded cases give `AstroPy`'s results and messages to the bit.
#[test]
fn image_tools_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_nddata_tools/tools.byn");
    let directory = package("astrobaryon-nddata-tools", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let recorded = fixtures.join("astrobaryon_nddata_tools/tools.txt");
    fs::copy(recorded, directory.join("tools.txt"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "168 cases done\n");
    Ok(())
}

/// Settings `AstroPy` refuses raise its messages, a flag given twice its warning, and a file
/// `fits_ccddata_writer` writes reads back.
#[test]
fn bad_image_tool_settings_raise_astropy_s_errors() -> io::Result<()> {
    prints(
        "astrobaryon-nddata-tools-errors",
        include_str!("../fixtures/astrobaryon_nddata_tools/errors.byn"),
        "block_size elements must be strictly positive\n\
         block_size elements must be strictly positive\n\
         0 [[12.]]\n\
         None\n\
         None\n\
         28\n\
         -29\n\
         12\n\
         1\n\
         Bitwise-NOT must precede bit flag list.\n\
         Unbalanced parentheses in bit flag list.\n\
         Incorrect syntax (incorrect use of parenthesis) in bit flag list.\n\
         Only one type of bit flag separator may be used in one expression. Allowed separators are: '+', '|', or ','.\n\
         Empty bit flag lists not allowed when either bitwise-NOT or parenthesis are present.\n\
         Input list contains invalid (not powers of two) bit flag: 3\n\
         0\n\
         Input list contains invalid (not powers of two) bit flag: 0\n\
         KeyError: 'HOT'\n\
         invalid literal for int() with base 10: 'CR'\n\
         invalid literal for int() with base 10: ''\n\
         5 1\n\
         Duplicate bit flags will be ignored\n\
         Duplicate bit flags will be ignored\n\
         0 -1\n\
         [ True  True  True]\n\
         [nan  0. -1.  0.]\n\
         The difference between the upper and lower limit of 'x_range' must be a whole number.\n\
         The difference between the upper and lower limit of 'x_range' must be a whole number.\n\
         Invalid (mode, ndim) combination for discretize_model. Got mode='integral', ndim=1\n\
         []\n\
         Kernel operation not supported. Maybe you want to use convolve(kernel1, kernel2) instead.\n\
         Kernel operation not supported.\n\
         Kernel operation not supported.\n\
         adu 16.0\n\
         not written: True\n",
    )
}

/// The reference page's example of blocks and flags runs and prints the output the page shows.
#[test]
fn the_nddata_page_s_tools_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-nddata.md");
    let section = page.split("## Blocks and flags").nth(1).unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-nddata-tools-page", program, shown)
}

/// `FlagCollection` keeps arrays by name, refuses another shape with `AstroPy`'s message, changes
/// one in place, and holds whole numbers when it is declared to.
#[test]
fn flags_are_kept_by_name() -> io::Result<()> {
    prints(
        "astrobaryon-nddata-flags",
        include_str!("../fixtures/nddata/flags.byn"),
        include_str!("../fixtures/nddata/flags.txt"),
    )
}

/// The reference page's example of `FlagCollection` runs and prints the output the page shows.
#[test]
fn the_reference_s_example_of_flags_by_name_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-nddata.md");
    let section = page.split("\n### Flags by name\n").nth(1);
    let section = section.unwrap_or_default();
    let program = section.split("```python\n").nth(1).unwrap_or_default();
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    prints(
        "astrobaryon-nddata-flags-page",
        &program[..program.find("```").unwrap_or_default()],
        &shown[..shown.find("```").unwrap_or_default()],
    )
}
