//! What `clang` did with a program's loops, read from the two things it writes: its record of the
//! loops it changed, in YAML, and the optimized module itself.
//!
//! The record says how many elements a loop takes at a time. The optimized module says what is
//! left: an index check whose panic is gone from it costs nothing, and neither does a call that
//! was put in place of itself. Both point to lines of the program through the line tables every
//! module carries.

use std::collections::{BTreeMap, BTreeSet};

/// What `clang` made of one LLVM module of a program, for [`Loops::remarks`](super::Loops::remarks).
#[derive(Clone, Debug, Default)]
pub struct Optimized {
    /// Its record of what it did with each loop, as `-fsave-optimization-record` writes it.
    pub record: String,
    /// The module after optimization, in LLVM's textual IR.
    pub module: String,
}

/// A place in the program's source: a file's name in the package, a line and a column, both
/// counted from 1.
pub(super) type At = (String, u32, u32);

/// One entry of `clang`'s record that is about a loop or what is in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Entry {
    /// The pass that wrote it, such as `loop-vectorize`.
    pub(super) pass: String,
    /// What the pass says, in its own word, such as `Vectorized`.
    pub(super) name: String,
    /// Where.
    pub(super) at: At,
    /// How many elements the loop takes at a time, for a `Vectorized` loop.
    pub(super) width: Option<u32>,
}

/// What `clang` did with every module of a program.
#[derive(Debug, Default)]
pub(super) struct Evidence {
    /// Its records' entries, in order.
    pub(super) entries: Vec<Entry>,
    /// Where a check that can still fail is left.
    pub(super) checks: BTreeSet<At>,
    /// Where a call is left, other than of a failed check.
    pub(super) calls: BTreeSet<At>,
    /// Every place an instruction is left from.
    pub(super) places: BTreeSet<At>,
}

impl Evidence {
    /// Reads what `clang` wrote for each module.
    pub(super) fn read(modules: &[Optimized]) -> Self {
        let mut evidence = Self::default();
        for module in modules {
            let entries = module.record.split("\n...").filter_map(entry);
            evidence.entries.extend(entries);
            evidence.module(&module.module);
        }
        evidence
    }

    /// Reads which checks, calls and places are left in the optimized `module`.
    fn module(&mut self, module: &str) {
        let metadata = Metadata::read(module);
        for line in module.lines().filter(|line| line.starts_with(' ')) {
            let Some(at) = after(line, "!dbg !").and_then(|id| metadata.place(number(id)?)) else {
                continue;
            };
            let callee = line
                .split_once("call ")
                .and_then(|(_, call)| call.split_once('@'))
                .map(|(_, name)| name);
            match callee {
                Some(name) if name.starts_with("baryon_rt_panic") => {
                    self.checks.insert(at.clone());
                }
                Some(name) if !name.starts_with("llvm.") => {
                    self.calls.insert(at.clone());
                }
                _ => {}
            }
            self.places.insert(at);
        }
    }
}

/// The entry that `document`, one document of a record, holds; `None` when it is not about a place
/// in a file.
fn entry(document: &str) -> Option<Entry> {
    let field = |name: &str| {
        document
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .map(|value| value.trim().to_owned())
    };
    let place = after(document, "\nDebugLoc:")?;
    let place = &place[..place.find('}')?];
    let file = after(place, "File:")?.trim_start();
    // YAML puts a name in quotes only where it needs them.
    let file = match file.strip_prefix('\'') {
        Some(quoted) => quoted.split('\'').next()?,
        None => file.split(',').next()?,
    };
    let counted = |name: &str| number(after(place, name)?.trim_start());
    let width = after(document, "VectorizationFactor:")
        .and_then(|value| number(value.trim_start().trim_start_matches('\'')));
    Some(Entry {
        pass: field("Pass:")?,
        name: field("Name:")?,
        at: (file.to_owned(), counted("Line:")?, counted("Column:")?),
        width,
    })
}

/// What of a module's metadata leads from an instruction to a place in the source.
#[derive(Default)]
struct Metadata<'m> {
    /// Each location's line, column and scope.
    locations: BTreeMap<u32, (u32, u32, u32)>,
    /// The file of each scope.
    scopes: BTreeMap<u32, u32>,
    /// The name of each file.
    files: BTreeMap<u32, &'m str>,
}

impl<'m> Metadata<'m> {
    /// Reads the metadata of `module`.
    fn read(module: &'m str) -> Self {
        let mut metadata = Self::default();
        for line in module.lines() {
            let Some((id, node)) = line
                .strip_prefix('!')
                .and_then(|line| line.split_once(" = "))
                .and_then(|(id, node)| Some((number(id)?, node)))
            else {
                continue;
            };
            let field = |name: &str| after(node, name).and_then(number);
            if node.contains("!DILocation(") {
                let place = (field("line: "), field("column: "), field("scope: !"));
                if let (Some(line), column, Some(scope)) = place {
                    // A column of 0 is not written.
                    let place = (line, column.unwrap_or(0), scope);
                    metadata.locations.insert(id, place);
                }
            } else if node.contains("!DIFile(") {
                let name = after(node, "filename: \"").and_then(|name| name.split('"').next());
                metadata.files.insert(id, name.unwrap_or_default());
            } else if let Some(file) = field("file: !") {
                metadata.scopes.insert(id, file);
            }
        }
        metadata
    }

    /// The place in the source of the location `id`.
    fn place(&self, id: u32) -> Option<At> {
        let &(line, column, scope) = self.locations.get(&id)?;
        let file = self.files.get(self.scopes.get(&scope)?)?;
        Some(((*file).to_owned(), line, column))
    }
}

/// What follows the first `name` in `text`.
fn after<'t>(text: &'t str, name: &str) -> Option<&'t str> {
    text.split_once(name).map(|(_, rest)| rest)
}

/// The number `text` starts with.
fn number(text: &str) -> Option<u32> {
    text.split(|character: char| !character.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_gives_the_width_of_a_vectorized_loop() {
        let record = "--- !Passed\nPass:            loop-vectorize\nName:            Vectorized\n\
                      DebugLoc:        { File: main.byn, Line: 7, Column: 14 }\n\
                      Function:        main.heat\nArgs:\n  - String:          'vectorized '\n  \
                      - VectorizationFactor: '4'\n...\n--- !Missed\nPass:            licm\n\
                      Name:            Lost\nFunction:        main.heat\n...\n";
        let entries: Vec<Entry> = record.split("\n...").filter_map(entry).collect();
        let expected = Entry {
            pass: "loop-vectorize".to_owned(),
            name: "Vectorized".to_owned(),
            at: ("main.byn".to_owned(), 7, 14),
            width: Some(4),
        };
        assert_eq!(entries, [expected]);
    }

    #[test]
    fn a_long_name_in_a_record_may_be_quoted_and_wrapped() {
        let record = "--- !Missed\nPass:            loop-vectorize\nName:            UnsafeDep\n\
                      DebugLoc:        { File: 'solvers/heat flow.byn', \n                   \
                      Line: 31, Column: 2 }\nFunction:        main\n";
        let place = entry(record).unwrap().at;
        assert_eq!(place, ("solvers/heat flow.byn".to_owned(), 31, 2));
    }

    #[test]
    fn an_optimized_module_tells_the_checks_and_calls_that_are_left() {
        let module = "define void @main.f() !dbg !3 {\n  \
                      tail call void @baryon_rt_panic_index(i64 1), !dbg !5\n  \
                      tail call void @llvm.assume(i1 true), !dbg !6\n  \
                      %1 = tail call double @main.g(double %0) #2, !dbg !7\n}\n\
                      !1 = !DIFile(filename: \"main.byn\", directory: \"/p\")\n\
                      !3 = distinct !DISubprogram(name: \"f\", file: !1, line: 1)\n\
                      !5 = !DILocation(line: 2, column: 9, scope: !3)\n\
                      !6 = !DILocation(line: 3, scope: !3)\n\
                      !7 = distinct !DILocation(line: 4, column: 5, scope: !3, inlinedAt: !5)\n";
        let mut evidence = Evidence::default();
        evidence.module(module);
        let at = |line, column| ("main.byn".to_owned(), line, column);
        assert_eq!(evidence.checks, BTreeSet::from([at(2, 9)]));
        assert_eq!(evidence.calls, BTreeSet::from([at(4, 5)]));
        assert_eq!(
            evidence.places,
            BTreeSet::from([at(2, 9), at(3, 0), at(4, 5)])
        );
    }
}
