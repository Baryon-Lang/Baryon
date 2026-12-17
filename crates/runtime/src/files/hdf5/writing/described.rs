//! What a change added, as the lines that describe a file to the standard library: the lines
//! `files::hdf5::describe` writes for a file read, so that a `File` opened to write can be read
//! as it is written, with each change's lines added to the ones it already holds.

use super::Value;
use super::encode::Element;
use crate::files::fields::escaped;
use crate::files::hdf5::walk::parts;
use crate::files::netcdf::python_float;

impl Element {
    /// The name `NumPy` gives the element type: `<f8`, `<i4`, `|u1` and the rest.
    pub(super) fn name(self) -> String {
        let (letter, size) = match self {
            Self::Float(size) => ('f', size),
            Self::Signed(size) => ('i', size),
            Self::Unsigned(size) => ('u', size),
        };
        let order = if size == 1 { '|' } else { '<' };
        format!("{order}{letter}{size}")
    }
}

/// The path from the root of the object at `path`, as the reader writes it: `/` and the names
/// separated by `/`, with no `/` at the end and no `.` part; `/` alone for the root group.
pub(super) fn rooted(path: &str) -> String {
    let names: Vec<&str> = parts(path).collect();
    format!("/{}", names.join("/"))
}

/// The `G` lines of the last `count` groups on the way to `path` and of `path` itself, which a
/// change made, in the order it made them, parents first.
pub(super) fn groups(path: &str, count: usize) -> Vec<String> {
    let names: Vec<&str> = parts(path).collect();
    let first = names.len().saturating_sub(count);
    (first..names.len())
        .map(|last| format!("G\t{}", escaped(&format!("/{}", names[..=last].join("/")))))
        .collect()
}

/// The `D` line of a dataset at `path`, its `element` type and its `shape`.
pub(super) fn dataset(path: &str, element: Element, shape: &[u64]) -> String {
    format!(
        "D\t{}\t{}\t{}",
        escaped(&rooted(path)),
        element.name(),
        joined(shape)
    )
}

/// The `A` line of the attribute `name` of the object at `owner`, now `value`: its kind, `str`,
/// `int` or `float`, its shape, its name, then each value in its own field, text as stored and
/// numbers as Python prints them.
pub(super) fn attribute(owner: &str, name: &str, value: &Value) -> String {
    let (kind, shape, values) = match value {
        Value::Text(text) => ("str", String::new(), vec![text.clone()]),
        Value::Numbers(element, shape, bytes) => {
            let size = usize::from(element.size());
            let values = bytes
                .chunks_exact(size)
                .map(|bytes| number(*element, bytes))
                .collect();
            let kind = if matches!(element, Element::Float(_)) {
                "float"
            } else {
                "int"
            };
            (kind, joined(shape), values)
        }
    };
    let mut line = format!(
        "A\t{}\t{kind}\t{shape}\t{}",
        escaped(&rooted(owner)),
        escaped(name)
    );
    for value in values {
        line.push('\t');
        line.push_str(&escaped(&value));
    }
    line
}

/// The number of type `element` whose little-endian bytes are `bytes`, as Python prints it.
fn number(element: Element, bytes: &[u8]) -> String {
    match (element, bytes) {
        (Element::Float(_), &[a, b, c, d]) => {
            python_float(f64::from(f32::from_le_bytes([a, b, c, d])))
        }
        (Element::Float(_), bytes) => python_float(f64::from_le_bytes(word(bytes))),
        (Element::Signed(_), &[a]) => i8::from_le_bytes([a]).to_string(),
        (Element::Signed(_), &[a, b]) => i16::from_le_bytes([a, b]).to_string(),
        (Element::Signed(_), &[a, b, c, d]) => i32::from_le_bytes([a, b, c, d]).to_string(),
        (Element::Signed(_), bytes) => i64::from_le_bytes(word(bytes)).to_string(),
        (Element::Unsigned(_), bytes) => u64::from_le_bytes(word(bytes)).to_string(),
    }
}

/// `bytes`, at most 8, as the low bytes of a little-endian word, the rest zeros.
fn word(bytes: &[u8]) -> [u8; 8] {
    let mut word = [0; 8];
    let count = bytes.len().min(8);
    word[..count].copy_from_slice(&bytes[..count]);
    word
}

/// `lengths` separated by commas.
fn joined(lengths: &[u64]) -> String {
    let lengths: Vec<String> = lengths.iter().map(u64::to_string).collect();
    lengths.join(",")
}
