//! Long `VOTable`s, whose cells are found on every core (roadmap 4.2.6.30): the rows are those
//! written, and a mistake far down is told of as in a short table.

use super::time_columns::run;
use std::io;

/// 9,000 rows as text, with comments, sections and references among them, and as bytes, read back
/// equal, with no invalid access and no memory lost; five damaged files are refused by the row and
/// the line of the mistake.
#[test]
fn long_votables_read_as_written_and_name_their_mistakes() -> io::Result<()> {
    let program = include_str!("../fixtures/votable_parts/main.byn");
    let (printed, _) = run("table-votable-parts", program, &[], &[])?;
    assert_eq!(
        printed,
        "0\n0\n\
         few.vot: row 8001 has 4 cells, and the table has 5 columns\n\
         tag.vot: the table's rows are not well formed: line 9602, column 54\n\
         word.vot: the text of a cell cannot be read: undefined entity\n\
         cut.vot: row 9001 is cut short\n\
         two.vot: the file holds 2 tables; choose one with `table_id=`: 0 to 1, or 'stars', 'b'\n"
    );
    Ok(())
}
