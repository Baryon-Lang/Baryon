//! Writing HDF5 files as h5py 3.16 writes them by default (decision 0052): the same calls give
//! the same bytes. h5py's default is the "earliest" layout, which every HDF5 library since
//! 1.8 reads: a version 0 superblock, version 1 object headers, symbol table groups and
//! version 1 B-trees.
//!
//! Matching h5py byte for byte means placing every structure where the HDF5 library places it,
//! and the library's choices depend on everything done to the file since it was created: how
//! its allocator handed out and took back space, which object headers grew. So an open file is
//! kept in memory as an emulation of the library (the submodules), a [`WritingFile`] that the
//! standard library's `h5by.File` owns (decision 0052, amendment of 2026-11-21). Each change
//! updates it, and the `disk` module writes only the structures the change touched, closed as
//! the library closes a file, with the new dataset's values. After each change the file on disk
//! is complete and closed, so nothing is lost when a program ends without closing it.
//!
//! A change is a line, fields separated by tabs, each path, name and text escaped as
//! `files::fields` escapes them, so a tab or a comma in one stays in its field:
//!
//! - `G`, a path: `create_group(path)`;
//! - `D`, a path, the element type as `NumPy` names it (`<f8`), and the lengths separated by
//!   commas, none for a single value: `create_dataset(path, data=values)`, stored in one block;
//! - the same with two more fields, the chunk's lengths, none to take h5py's guess, and the
//!   filters separated by commas, `shuffle`, `gzip=` and a level, and `fletcher32`, possibly
//!   none: `create_dataset(path, data=values, chunks=..., compression="gzip", ...)`, stored
//!   in chunks ([`chunked`]). With `gzip`, one more field lists the deflated chunks' sizes in
//!   C order of position, separated by commas, and the values are those chunks, one after
//!   another;
//! - `A`, the object's path, the attribute's name, then `str` and the text, the rest of the
//!   line; `int` or `float` and one number as Python prints it, stored as h5py stores a
//!   Python `int` (`<i8`) or `float` (`<f8`); or the element type, the lengths, and the
//!   values' bytes in hexadecimal, or none for values given with the change as a dataset's
//!   are: `attrs[name] = value`.
//!
//! Each change gives back the lines that describe what it added, as a file read is described
//! to the standard library (`files::hdf5::describe`): a `G` line for each group it made, a `D`
//! line for a dataset, an `A` line for an attribute set. A change h5py refuses fails with
//! h5py's message, which the standard library raises as h5py raises it, a `ValueError`.
//!
//! A path's names are separated by `/`; the root group's path is empty. Groups on the way to a
//! new name that are not there yet are made first, as h5py makes them.
//!
//! Cost: a change costs work in proportion to the structures it touches: the new object, the
//! group that gains it, the superblock and the global heap. Of a group, its heap of names and
//! its B-tree are encoded again, a few bytes per member, and only the symbol table nodes that
//! changed, 40 bytes per member; only the blocks whose bytes changed are written. In a release
//! build, 10,000 datasets made in one group take about 1.8 s, and 10,000 in groups of 100,
//! each with an attribute, about 2 s. The open file holds its metadata in memory twice, as
//! structures and as the bytes last written, a few hundred bytes per object each.

use super::OsFailure;
use crate::files::fields::unescaped;
use attributes::Value;
use chunked::Chunked;
use encode::Element;
use filters::Filters;
pub(super) use filters::fletcher32;
use objects::Writer;
use std::borrow::Cow;

mod attributes;
mod btree;
mod chunked;
mod chunks;
mod condense;
mod described;
mod disk;
mod encode;
mod filters;
mod groups;
mod header;
mod objects;
mod space;

/// An HDF5 file `h5by.File(path, "w")` opened: what compiled code's writing `File` points to.
/// It holds the emulation of the library's state in memory and the file on disk, which always
/// holds the emulation closed. Compiled code holds only a pointer to one and never reads inside
/// it; [`baryon_rt_hdf5_create`](crate::baryon_rt_hdf5_create) shows its life.
#[derive(Debug)]
pub struct WritingFile {
    /// The path the file was made at, for errors.
    path: String,
    /// The emulation of the library's state for the file.
    writer: Writer,
    /// The file on disk and what was last written to it.
    disk: disk::Disk,
}

impl WritingFile {
    /// Makes a new, empty file at `path`, replacing any there, as `h5by.File(path, "w")`
    /// makes one.
    ///
    /// # Errors
    ///
    /// Fails as the operating system does.
    pub(crate) fn create(path: &str) -> Result<Self, OsFailure> {
        let mut writer = Writer::new();
        let disk = disk::Disk::create(path, &mut writer)
            .map_err(|error| OsFailure::from_io(&error, path))?;
        Ok(Self {
            path: path.to_owned(),
            writer,
            disk,
        })
    }

    /// The path the file was made at.
    pub(crate) fn path(&self) -> &str {
        &self.path
    }

    /// Applies the change `line` to the file; `values` are the bytes of a new dataset's
    /// values, or of an attribute's numbers, little-endian in C order, and empty for any other
    /// change. Returns the lines that describe what the change added.
    ///
    /// # Errors
    ///
    /// [`ChangeFailure::Refused`] when the line is not one the module writes, the change is
    /// one h5py refuses, with h5py's message where it has one, or `values` does not fill the
    /// new dataset; the open file is then as it was. [`ChangeFailure::Os`] as the operating
    /// system fails otherwise, and the next change writes the whole file again.
    pub(crate) fn change(
        &mut self,
        line: &str,
        values: &[u8],
    ) -> Result<Vec<String>, ChangeFailure> {
        self.changed(line, values).map_err(|failure| match failure {
            ChangeFailure::Refused(message) => ChangeFailure::Refused(worded(line, &message)),
            failure @ ChangeFailure::Os(_) => failure,
        })
    }

    /// [`Self::change`], with HDF5's messages naming an object, not what the change makes.
    fn changed(&mut self, line: &str, values: &[u8]) -> Result<Vec<String>, ChangeFailure> {
        let change = parse(line).map_err(ChangeFailure::Refused)?;
        let size = change.values_size().map_err(ChangeFailure::Refused)?;
        if size.is_some_and(|size| size != values.len() as u64) {
            let what = if matches!(change, Change::Numbers(..)) {
                "attribute"
            } else {
                "dataset"
            };
            return Err(ChangeFailure::Refused(format!(
                "the {what} holds {} bytes of values, not {}",
                size.unwrap_or(0),
                values.len()
            )));
        }
        let change = match change {
            Change::Numbers(path, name, element, shape) => {
                Change::Attribute(path, name, Value::Numbers(element, shape, values.to_vec()))
            }
            change => change,
        };
        // What the change will add, described before it is applied, which takes it.
        let (groups, line) = match &change {
            Change::Group(path) => (path.to_string(), None),
            Change::Dataset(path, element, shape, _) => {
                let parent = path.trim_end_matches('/').rsplit_once('/');
                let parent = parent.map_or("", |(parent, _)| parent).to_owned();
                (parent, Some(described::dataset(path, *element, shape)))
            }
            Change::Attribute(path, name, value) => {
                (String::new(), Some(described::attribute(path, name, value)))
            }
            Change::Numbers(..) => (String::new(), None),
        };
        let before = self.writer.objects.len();
        let made = apply(&mut self.writer, change).map_err(ChangeFailure::Refused)?;
        let path = self.path.as_str();
        self.disk
            .update(&mut self.writer, made, values)
            .map_err(|error| ChangeFailure::Os(OsFailure::from_io(&error, path)))?;
        // Every object the change made is a group on the way, or the group made, but a new
        // dataset, made last.
        let count = self.writer.objects.len() - before - usize::from(made.is_some());
        let mut lines = described::groups(&groups, count);
        lines.extend(line);
        Ok(lines)
    }
}

/// `message`, a refusal of the change `line`, as HDF5 words it: "create object" names what
/// the change makes, "create group", "create dataset" or "create attribute", as h5py's
/// messages do (`Unable to synchronously create group (name already exists)`).
pub(crate) fn worded(line: &str, message: &str) -> String {
    let made = match line.split('\t').next() {
        Some("G") => "create group",
        Some("D") => "create dataset",
        Some("A") => "create attribute",
        _ => return message.to_owned(),
    };
    message.replacen("create object", made, 1)
}

/// Why a change failed.
#[derive(Debug)]
pub(crate) enum ChangeFailure {
    /// h5py refuses the change, or the line or the values are not a change: the message, h5py's
    /// where it has one. The open file and the file on disk are as they were.
    Refused(String),
    /// The operating system failed; the next change writes the whole file again.
    Os(OsFailure),
}

/// A change, parsed and checked as far as it can be without the file.
enum Change<'a> {
    /// `create_group(path)`.
    Group(Cow<'a, str>),
    /// `create_dataset`: its path, element type and shape, and its chunked storage if it has
    /// one.
    Dataset(Cow<'a, str>, Element, Vec<u64>, Option<Chunked>),
    /// `attrs[name] = value` on the object at the path.
    Attribute(Cow<'a, str>, Cow<'a, str>, Value),
    /// `attrs[name] = value` for numbers of the element type in the shape, whose bytes are the
    /// change's values rather than the line's.
    Numbers(Cow<'a, str>, Cow<'a, str>, Element, Vec<u64>),
}

impl Change<'_> {
    /// The bytes of values a dataset takes: its values, or for a deflated dataset its
    /// deflated chunks; `None` for a change that takes none.
    ///
    /// # Errors
    ///
    /// A message when the size is past 2^64 bytes.
    fn values_size(&self) -> Result<Option<u64>, String> {
        match self {
            Change::Dataset(_, _, _, Some(chunked)) => Ok(Some(chunked.values_size())),
            Change::Dataset(_, element, shape, None) | Change::Numbers(_, _, element, shape) => {
                shape
                    .iter()
                    .try_fold(u64::from(element.size()), |size, &length| {
                        size.checked_mul(length)
                    })
                    .map(Some)
                    .ok_or_else(|| "the values are too large".to_owned())
            }
            _ => Ok(None),
        }
    }
}

/// The change `line` spells, its paths, names and text unescaped (`files::fields`).
fn parse(line: &str) -> Result<Change<'_>, String> {
    let fields: Vec<&str> = line.splitn(5, '\t').collect();
    let (path, name) = (
        unescaped(fields.get(1).copied().unwrap_or_default()),
        unescaped(fields.get(2).copied().unwrap_or_default()),
    );
    match fields[..] {
        ["G", _] => Ok(Change::Group(path)),
        ["D", _, element, shape] => dataset(path, element, shape, None),
        ["D", _, element, shape, rest] => dataset(path, element, shape, Some(rest)),
        ["A", _, _, "str", text] => Ok(Change::Attribute(
            path,
            name,
            Value::Text(unescaped(text).into_owned()),
        )),
        ["A", _, _, "int", number] => {
            let number: i64 = number
                .parse()
                .map_err(|_| format!("not an int: {number:?}"))?;
            let value = Value::Numbers(Element::Signed(8), Vec::new(), number.to_le_bytes().into());
            Ok(Change::Attribute(path, name, value))
        }
        ["A", _, _, "float", number] => {
            let number: f64 = number
                .parse()
                .map_err(|_| format!("not a float: {number:?}"))?;
            let value = Value::Numbers(Element::Float(8), Vec::new(), number.to_le_bytes().into());
            Ok(Change::Attribute(path, name, value))
        }
        ["A", _, _, element, rest] => {
            let element = Element::parse(element).ok_or("an element type")?;
            Ok(match rest.split_once('\t') {
                Some((shape, hex)) => {
                    let value = Value::Numbers(element, lengths(shape)?, from_hex(hex)?);
                    Change::Attribute(path, name, value)
                }
                None => Change::Numbers(path, name, element, lengths(rest)?),
            })
        }
        _ => Err(format!("not a change to an HDF5 file: {line:?}")),
    }
}

/// Applies `change` to `writer`. Returns a new dataset's index.
fn apply(writer: &mut Writer, change: Change<'_>) -> Result<Option<usize>, String> {
    match change {
        Change::Group(path) => writer.create_group(&path).map(|()| None),
        Change::Dataset(path, element, shape, chunked) => writer
            .create_dataset(&path, element, &shape, chunked)
            .map(|(index, _)| Some(index)),
        Change::Attribute(path, name, value) => {
            writer.set_attribute(&path, &name, &value).map(|()| None)
        }
        Change::Numbers(..) => Err("an attribute's numbers are not given".to_owned()),
    }
}

/// Parses a `D` line: its path, element type and shape as the line spells them, and for a
/// chunked dataset the rest of the line, `chunked`: the chunk's lengths, none to let h5py's
/// guess pick them, the filters, and for a deflated dataset the deflated chunks' sizes.
/// Refuses what h5py refuses, with its messages.
fn dataset<'a>(
    path: Cow<'a, str>,
    element: &str,
    shape: &str,
    chunked: Option<&str>,
) -> Result<Change<'a>, String> {
    let element = Element::parse(element).ok_or("an element type")?;
    let shape = lengths(shape)?;
    let Some(chunked) = chunked else {
        return Ok(Change::Dataset(path, element, shape, None));
    };
    let fields: Vec<&str> = chunked.split('\t').collect();
    let (chunk, filters, deflated) = match fields[..] {
        [chunk, filters] => (chunk, filters, None),
        [chunk, filters, deflated] => (chunk, filters, Some(deflated)),
        _ => return Err("a dataset's chunks and filters".to_owned()),
    };
    let filters = Filters::parse(filters)?;
    if shape.is_empty() {
        return Err("Scalar datasets don't support chunk/filter options".to_owned());
    }
    let chunk = if chunk.is_empty() {
        filters::guess(&shape, element.size())
    } else {
        let chunk = lengths(chunk)?;
        if chunk.len() != shape.len() {
            return Err("'chunks' must have same rank as dataset shape".to_owned());
        }
        if chunk
            .iter()
            .zip(&shape)
            .any(|(length, total)| length > total)
        {
            return Err(format!(
                "Chunk shape must not be greater than data shape in any dimension. \
                 {} is not compatible with {}",
                python_tuple(&chunk),
                python_tuple(&shape)
            ));
        }
        if chunk.contains(&0) {
            return Err("All chunk dimensions must be positive \
                        (all chunk dimensions must be positive)"
                .to_owned());
        }
        chunk
    };
    let mut chunked = Chunked::new(&shape, &chunk, element.size(), filters);
    match (filters.deflate, deflated) {
        (Some(_), Some(sizes)) => chunked.set_deflated(lengths(sizes)?)?,
        (None, None) => {}
        _ => return Err("deflated chunk sizes go with gzip and only with it".to_owned()),
    }
    Ok(Change::Dataset(path, element, shape, Some(chunked)))
}

/// `lengths` as Python prints a tuple of them: `(4,)`, `(2, 3)`.
fn python_tuple(lengths: &[u64]) -> String {
    let items: Vec<String> = lengths.iter().map(u64::to_string).collect();
    if items.len() == 1 {
        format!("({},)", items[0])
    } else {
        format!("({})", items.join(", "))
    }
}

/// The lengths `text` lists, separated by commas.
fn lengths(text: &str) -> Result<Vec<u64>, String> {
    text.split(',')
        .filter(|length| !length.is_empty())
        .map(|length| {
            length
                .parse()
                .map_err(|_| format!("not a length: {length:?}"))
        })
        .collect()
}

/// The bytes the hexadecimal `text` spells.
fn from_hex(text: &str) -> Result<Vec<u8>, String> {
    let digits = text.as_bytes();
    if !digits.len().is_multiple_of(2) {
        return Err("an odd number of hexadecimal digits".to_owned());
    }
    digits
        .chunks_exact(2)
        .map(|pair| {
            std::str::from_utf8(pair)
                .ok()
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
                .ok_or_else(|| "not hexadecimal".to_owned())
        })
        .collect()
}

#[cfg(test)]
mod tests;
