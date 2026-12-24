//! The module's shared constants: one per distinct message, file name, source location, format
//! specification, `dict` layout and table of list elements, written once however many places
//! use it. Failed checks (see the `panic` module), formatting, `dict`s and list literals refer
//! to them by name. The same value also
//! holds the module's debug information and loop metadata, which share its numbering.

use crate::debug::{Debug, FIRST_SUBPROGRAM};
use crate::split::Pieces;
use crate::text::FORMAT_SPEC;
use source::{FileId, Sources, Span};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use types::{Align, FormatSpec, Sign};

/// What a constant holds, which is also how a repeated one is found again.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    /// The bytes of a message or file name.
    Bytes(Vec<u8>),
    /// A format specification, by its text.
    Spec(String),
    /// A `dict` layout: the entry size, the key size, then each key part's offset and kind.
    Dict(Vec<u64>),
    /// A table of list elements, by its LLVM type and initializer.
    Table(String),
    /// The location of the byte at `offset` in `file`.
    Location {
        /// The file.
        file: FileId,
        /// The byte offset in it.
        offset: u32,
    },
}

/// The module's message, file name and location constants, written once each.
pub(crate) struct Constants<'a> {
    /// The source files, for file names, positions and the text of an `assert`.
    sources: &'a dyn Sources,
    /// Each constant's definition, in the order they were made; the constant's number is its
    /// position here.
    definitions: Vec<(Key, String)>,
    /// The number of each constant, by what it holds.
    numbers: BTreeMap<Key, usize>,
    /// The module's debug information, when the driver asked for it.
    pub(crate) debug: Option<Debug>,
    /// Whether integer overflow wraps, as in a release build, instead of panicking: overflow
    /// [`Assert`](mir::TerminatorKind::Assert)s are not written, and `prange` reductions
    /// combine with wrapping arithmetic (decision 0030).
    pub(crate) wraps: bool,
    /// Whether functions note where an error is raised and the calls it leaves (the `trail`
    /// module).
    pub(crate) traces: bool,
    /// The number and loop metadata node of each `simd` loop, in the order they were made.
    /// They share the numbering of the debug information's nodes, after which they are written.
    loops: Vec<(usize, String)>,
}

/// How many constants and subprograms there were, to roll back to.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mark {
    /// The number of constants.
    constants: usize,
    /// The number of subprograms.
    subprograms: usize,
    /// The number of loop metadata nodes and access groups.
    loops: usize,
}

impl<'a> Constants<'a> {
    /// No constants yet; file names, positions and source text are read from `sources`.
    pub(crate) fn new(sources: &'a dyn Sources) -> Self {
        Self {
            sources,
            definitions: Vec::new(),
            numbers: BTreeMap::new(),
            debug: None,
            wraps: false,
            traces: false,
            loops: Vec::new(),
        }
    }

    /// How many constants and subprograms there are, to [`roll_back`](Self::roll_back) to.
    pub(crate) fn mark(&self) -> Mark {
        Mark {
            constants: self.definitions.len(),
            subprograms: self.debug.as_ref().map_or(0, Debug::mark),
            loops: self.loops.len(),
        }
    }

    /// Forgets every constant and subprogram made after `mark`, when the function that made
    /// them failed.
    pub(crate) fn roll_back(&mut self, mark: Mark) {
        for (key, _) in self.definitions.drain(mark.constants..) {
            self.numbers.remove(&key);
        }
        if let Some(debug) = &mut self.debug {
            debug.roll_back(mark.subprograms);
        }
        self.loops.truncate(mark.loops);
    }

    /// A subprogram for the function `name` starting at `span`, as `!N`, or `None` without
    /// debug information.
    pub(crate) fn subprogram(&mut self, name: &str, span: Span) -> Option<String> {
        let sources = self.sources;
        let loops = self.loops.len();
        self.debug
            .as_mut()
            .map(|debug| debug.subprogram(sources, name, span, loops))
    }

    /// The subprogram of the C `main`, as `!N`, or `None` without debug information.
    pub(crate) fn entry_subprogram(&mut self) -> Option<String> {
        let sources = self.sources;
        let loops = self.loops.len();
        self.debug.as_mut().map(|debug| debug.entry(sources, loops))
    }

    /// A new loop metadata node for a loop's back edge, as `!N`. It asks LLVM to vectorize the
    /// loop because it is a `simd` loop (decision 0011), or for its calls that compute `eight`
    /// iterations at once (the `eight_lanes` module), which is a request LLVM does not warn about
    /// when it cannot follow it; and it says that iterations do not depend on each other through
    /// the loads and stores in the access `group` (the `independent` module). LLVM wants each
    /// loop's node distinct and naming itself first.
    pub(crate) fn loop_node(&mut self, simd: bool, eight: bool, group: Option<&str>) -> String {
        let mut properties = String::new();
        if simd {
            properties.push_str(", !{!\"llvm.loop.vectorize.enable\", i1 true}");
        }
        if eight {
            properties.push_str(", !{!\"llvm.loop.vectorize.width\", i32 8}");
        }
        if let Some(group) = group {
            let _ = write!(
                properties,
                ", !{{!\"llvm.loop.parallel_accesses\", {group}}}"
            );
        }
        self.node(|number| format!("!{number} = distinct !{{!{number}{properties}}}"))
    }

    /// A new access group, as `!N`: what the loads and stores of one loop are marked with for the
    /// loop's node to name them.
    pub(crate) fn access_group(&mut self) -> String {
        self.node(|number| format!("!{number} = distinct !{{}}"))
    }

    /// Adds the metadata node that `text` gives for its number, and returns it as `!N`.
    fn node(&mut self, text: impl FnOnce(usize) -> String) -> String {
        let number = self.debug.as_ref().map_or(0, Debug::next_number) + self.loops.len();
        self.loops.push((number, text(number)));
        format!("!{number}")
    }

    /// The `!dbg` location of `span` in the subprogram `scope`.
    pub(crate) fn debug_location(&self, scope: &str, span: Span) -> String {
        Debug::location(self.sources, scope, span)
    }

    /// A new, empty set of constants for one definition, with this one's sources, overflow
    /// behavior and debug information settings. Each definition numbers its own constants and
    /// metadata nodes from the start, and the `split` module numbers them again for the
    /// module that holds it, so a definition's text never depends on another's.
    pub(crate) fn local(&self) -> Self {
        Self {
            sources: self.sources,
            definitions: Vec::new(),
            numbers: BTreeMap::new(),
            debug: self.debug.as_ref().map(Debug::local),
            wraps: self.wraps,
            traces: self.traces,
            loops: Vec::new(),
        }
    }

    /// The file the compile unit names, the first function's, when there is debug
    /// information and a function.
    pub(crate) fn first_file(&self) -> Option<FileId> {
        self.debug.as_ref().and_then(Debug::first_file)
    }

    /// Takes `file`, the first function's file in a definition written apart, as the file the
    /// compile unit names, when no earlier definition gave one.
    pub(crate) fn adopt(&mut self, file: Option<FileId>) {
        if let Some(debug) = &mut self.debug {
            debug.adopt(file);
        }
    }

    /// The compile unit and module flags every module carries with debug information, and the
    /// metadata numbers they take; empty and 0 without debug information.
    pub(crate) fn header(&self) -> (String, usize) {
        self.debug.as_ref().map_or((String::new(), 0), |debug| {
            (debug.header(self.sources), FIRST_SUBPROGRAM)
        })
    }

    /// The constants and metadata nodes of one definition, made by a set from
    /// [`local`](Self::local), for the `split` module to number in the module that holds it.
    pub(crate) fn pieces(self) -> Pieces {
        let subprograms = self
            .debug
            .as_ref()
            .map(|debug| {
                debug
                    .nodes()
                    .map(|(number, node)| (number, node.to_owned()))
                    .collect()
            })
            .unwrap_or_default();
        Pieces {
            constants: self
                .definitions
                .into_iter()
                .map(|(_, definition)| definition)
                .collect(),
            subprograms,
            loops: self.loops,
        }
    }

    /// The constant holding the parts of `spec` as the runtime's `FormatSpec` lays them out, as
    /// `@baryon.spec.N`, made the first time it is asked for: the fill's code point, the
    /// alignment, sign, `#`, `0`, grouping and type as bytes, 0 where left out, then the width
    /// and precision, -1 where left out.
    pub(crate) fn format_spec(&mut self, spec: &FormatSpec) -> String {
        let key = Key::Spec(spec.to_string());
        if let Some(&number) = self.numbers.get(&key) {
            return format!("@baryon.spec.{number}");
        }
        let name = format!("@baryon.spec.{}", self.definitions.len());
        let align = match spec.align {
            None => 0,
            Some(Align::Left) => b'<',
            Some(Align::Right) => b'>',
            Some(Align::Center) => b'^',
            Some(Align::AfterSign) => b'=',
        };
        let sign = match spec.sign {
            Sign::Negative => b'-',
            Sign::Always => b'+',
            Sign::Space => b' ',
        };
        let byte = |character: Option<char>| character.map_or(0, |character| character as u32);
        let number = |value: Option<u32>| value.map_or(-1, i64::from);
        let definition = format!(
            "{name} = private unnamed_addr constant {FORMAT_SPEC} {{ i32 {}, i8 {align}, i8 {sign}, \
             i8 {}, i8 {}, i8 {}, i8 {}, i64 {}, i64 {} }}",
            u32::from(spec.fill),
            u8::from(spec.alternate),
            u8::from(spec.zero),
            byte(spec.grouping),
            byte(spec.presentation.letter()),
            number(spec.width),
            number(spec.precision),
        );
        self.push(key, definition);
        name
    }

    /// The layout constant of a `dict` type, as `@baryon.dict.N`, made the first time it is
    /// asked for: the runtime's `DictLayout`, `{ i64 entry_size, i64 key_size, i64 part_count,
    /// ptr parts }`, pointing to an array of `{ i64 offset, i64 kind }` key parts, kind 0 for a
    /// `str` and the size in bytes for an integer.
    pub(crate) fn dict_layout(
        &mut self,
        entry_size: u64,
        key_size: u64,
        parts: &[(u64, u64)],
    ) -> String {
        let mut words = vec![entry_size, key_size];
        words.extend(parts.iter().flat_map(|&(offset, kind)| [offset, kind]));
        let key = Key::Dict(words);
        if let Some(&number) = self.numbers.get(&key) {
            return format!("@baryon.dict.{number}");
        }
        let number = self.definitions.len();
        let name = format!("@baryon.dict.{number}");
        let items: Vec<String> = parts
            .iter()
            .map(|(offset, kind)| format!("{{ i64, i64 }} {{ i64 {offset}, i64 {kind} }}"))
            .collect();
        let count = parts.len();
        let definition = format!(
            "@baryon.dict.parts.{number} = private unnamed_addr constant [{count} x {{ i64, i64 }}]              [{}]\n{name} = private unnamed_addr constant {{ i64, i64, i64, ptr }}              {{ i64 {entry_size}, i64 {key_size}, i64 {count}, ptr @baryon.dict.parts.{number} }}",
            items.join(", ")
        );
        self.push(key, definition);
        name
    }

    /// The constant array of `values`, each a constant of the LLVM type `llvm`, as
    /// `@baryon.table.N`, made the first time it is asked for. A list literal whose elements
    /// are all constants copies its elements from it in one `llvm.memcpy`: storing them one by
    /// one makes a basic block as long as the literal, and LLVM's instruction selection takes
    /// time that grows faster than linearly in a block's length, minutes for 10,000 elements
    /// (roadmap 1.9.74).
    pub(crate) fn table(&mut self, llvm: &str, values: &[String]) -> String {
        let items: Vec<String> = values
            .iter()
            .map(|value| format!("{llvm} {value}"))
            .collect();
        self.constant(&format!(
            "[{} x {llvm}] [{}]",
            values.len(),
            items.join(", ")
        ))
    }

    /// The constant of type and value `initializer`, as `@baryon.table.N`.
    fn constant(&mut self, initializer: &str) -> String {
        let key = Key::Table(initializer.to_owned());
        if let Some(&number) = self.numbers.get(&key) {
            return format!("@baryon.table.{number}");
        }
        let name = format!("@baryon.table.{}", self.definitions.len());
        let definition = format!("{name} = private unnamed_addr constant {initializer}");
        self.push(key, definition);
        name
    }

    /// The runtime's `DeviceKernel`, `{ ptr words, i64 length, i32 group, i32 reductions }`, for
    /// the `length` words of the [`table`](Self::table) `words`, as `@baryon.table.N`.
    pub(crate) fn kernel(
        &mut self,
        words: &str,
        length: usize,
        group: u32,
        reductions: usize,
    ) -> String {
        let initializer = format!(
            "{{ ptr, i64, i32, i32 }} {{ ptr {words}, i64 {length}, i32 {group}, \
             i32 {reductions} }}"
        );
        self.constant(&initializer)
    }

    /// The runtime's `Site`, `{ ptr location, ptr function, i64 length, ptr directory, i64
    /// length }`, of the `span` in the function `name`, as `@baryon.table.N`.
    pub(crate) fn site(&mut self, span: Span, name: &str) -> String {
        let location = self.location(span);
        let directory =
            (self.debug.as_ref()).map_or_else(String::new, |debug| debug.directory.clone());
        let function = self.bytes(name.as_bytes());
        let root = self.bytes(directory.as_bytes());
        self.constant(&format!(
            "{{ ptr, ptr, i64, ptr, i64 }} {{ ptr {location}, ptr {function}, i64 {}, \
             ptr {root}, i64 {} }}",
            name.len(),
            directory.len()
        ))
    }

    /// Whether `span` is that of a `raise` statement.
    pub(crate) fn is_raise(&self, span: Span) -> bool {
        let text = self.sources.file(span.file()).text();
        let text = usize::try_from(span.start()).map_or(None, |start| text.get(start..));
        text.and_then(|text| text.strip_prefix("raise"))
            .is_some_and(|rest| {
                !rest.starts_with(|next: char| next == '_' || next.is_alphanumeric())
            })
    }

    /// The constant holding `bytes`, as `@baryon.str.N`, made the first time it is asked for.
    pub(crate) fn bytes(&mut self, bytes: &[u8]) -> String {
        let key = Key::Bytes(bytes.to_vec());
        if let Some(&number) = self.numbers.get(&key) {
            return format!("@baryon.str.{number}");
        }
        let name = format!("@baryon.str.{}", self.definitions.len());
        let mut escaped = String::new();
        for &byte in bytes {
            if byte == b'"' || byte == b'\\' || !(0x20..0x7f).contains(&byte) {
                let _ = write!(escaped, "\\{byte:02X}");
            } else {
                escaped.push(char::from(byte));
            }
        }
        let definition = format!(
            "{name} = private unnamed_addr constant [{} x i8] c\"{escaped}\"",
            bytes.len()
        );
        self.push(key, definition);
        name
    }

    /// The `Location` constant of where `span` starts, as `@baryon.loc.N`.
    pub(crate) fn location(&mut self, span: Span) -> String {
        let key = Key::Location {
            file: span.file(),
            offset: span.start(),
        };
        if let Some(&number) = self.numbers.get(&key) {
            return format!("@baryon.loc.{number}");
        }
        let file = self.sources.file(span.file());
        let position = file.position(span.start());
        let name_bytes = file.name().as_bytes().to_vec();
        let file_name = self.bytes(&name_bytes);
        let name = format!("@baryon.loc.{}", self.definitions.len());
        let definition = format!(
            "{name} = private unnamed_addr constant {{ ptr, i64, i32, i32 }} \
             {{ ptr {file_name}, i64 {}, i32 {}, i32 {} }}",
            name_bytes.len(),
            position.line,
            position.column
        );
        self.push(key, definition);
        name
    }

    /// The source text of `span` with its whitespace runs made single spaces, so a statement
    /// written over several lines reads as one.
    pub(crate) fn source(&self, span: Span) -> String {
        let text = self.sources.file(span.file()).text();
        text.get(span.start() as usize..span.end() as usize)
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Records a new constant.
    fn push(&mut self, key: Key, definition: String) {
        self.numbers.insert(key.clone(), self.definitions.len());
        self.definitions.push((key, definition));
    }
}
