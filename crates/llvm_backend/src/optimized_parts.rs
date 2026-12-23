//! Splitting a program that `clang` optimizes into modules it can compile at once, without making
//! the program slower (roadmap 2.30).
//!
//! `clang -O2` works on one module, on one core. A program that opens and saves a picture holds
//! the readers and writers of 20 file formats, 28 MB of LLVM IR, and took 19.6 s to compile that
//! way on a machine with four cores. Cut in eight, it takes 4.9 s.
//!
//! A cut could cost speed where a function calls one in another module, since there LLVM sees only
//! a declaration. So:
//!
//! - **A function with one caller stays beside it** where it can, since LLVM inlines such a one
//!   whatever its size once it is private to the module (the `linkage` module).
//! - **A module has a copy of each small function it calls** that another module defines, and of
//!   the small ones those call, so LLVM inlines the same calls as in a whole program. A copy is
//!   `internal`: LLVM drops it once every call is inlined, and may conclude as much from its body
//!   as from the original's, which it does not for an `available_externally` one. Without these
//!   conclusions a loop that wrote a BMP file took half as long again.
//! - **The declaration of a large one says all that its definition promises**, not types alone:
//!   which arguments it only reads, that no other pointer reaches them, and that it keeps no
//!   pointer to them, which in a whole program LLVM works out from the body. A caller's array then
//!   stays as known after the call as before it, its shape above all.
//!
//! What is left is what LLVM concludes from a large body alone, such as an `InOut` argument that is
//! never changed. Opening, saving and changing pictures in 21 ways takes 1.2% more instructions
//! than the whole program does, and the nine cases of `bench/photutils` take the same time, within
//! the 2% that two runs differ by.
//!
//! The results are the same to the bit, as for any split (the `parts` module). The number of
//! modules depends on the program alone, never on the machine's cores, so a program is compiled to
//! the same machine code everywhere.

use crate::module::Definition;
use crate::{Module, linkage, split};
use std::collections::{BTreeSet, HashMap};

/// The function text one module holds, in bytes, before a program gets another: about a second of
/// `clang -O2`. A program with less than twice this stays whole.
const PART: usize = 2_000_000;

/// The largest function a module gets a copy of, in bytes of text: about 200 instructions, or five
/// times what LLVM inlines at `-O2` once it has simplified it. Copies up to twice this size changed
/// no running time and took longer to compile.
const COPIED: usize = 20_000;

/// The largest function kept beside its only caller, in bytes of text: about 1,000 instructions,
/// a third of what LLVM inlines of a function called once.
const FOLLOWS: usize = 400_000;

impl Module<'_, '_> {
    /// The program as at most `parts` modules that `clang` can optimize at once and link together,
    /// running as fast as one module would (the `optimized_parts` module says how). Each function
    /// is defined in one module, with internal copies of small ones where others call them. A
    /// program with less than 4 MB of function text comes back as one module, the same text
    /// [`finish`](Self::finish) writes.
    ///
    /// Splitting changes no result: each function's text is the same in any module.
    ///
    /// Cost: that of [`finish_parts`](Self::finish_parts), and the copies, about 3% more text.
    ///
    /// ```
    /// # #[salsa::db]
    /// # #[derive(Clone, Default)]
    /// # struct Database { storage: salsa::Storage<Self> }
    /// # #[salsa::db]
    /// # impl salsa::Database for Database {}
    /// # #[salsa::db]
    /// # impl database::Db for Database {
    /// #     fn parse(&self, _: database::File) -> &database::ParsedFile { unreachable!() }
    /// #     fn resolve(&self, _: database::Package, _: database::File) -> &database::Resolution {
    /// #         unreachable!()
    /// #     }
    /// # }
    /// let database = Database::default();
    /// let sources = source::SourceMap::new();
    /// let declared = |_: &types::Nominal<'_>| types::Declared::Struct(Vec::new());
    /// let symbol = |_: &types::Item<'_>, _: &[types::Type<'_>]| String::new();
    /// let names = |_: &types::Nominal<'_>| llvm_backend::ClassNames::default();
    /// let mut module =
    ///     llvm_backend::Module::new(&database, &sources, &declared, &names, &symbol);
    /// module.entry("main.main", &[])?;
    /// let parts = module.finish_optimized_parts(8);
    /// assert_eq!(parts.len(), 1, "a C `main` alone is too small to split");
    /// # Ok::<(), llvm_backend::Unsupported>(())
    /// ```
    #[must_use]
    pub fn finish_optimized_parts(mut self, parts: usize) -> Vec<String> {
        let sizes: Vec<usize> = (self.definitions.iter())
            .map(|definition| definition.text.len())
            .collect();
        let units = units(&sizes, &self.only_callers());
        let mut assigned = runs(&units, &sizes, parts);
        if assigned.len() < 2 {
            return self.split(&assigned);
        }
        self.define_cycles();
        for definition in &self.definitions {
            if let Some(text) = declaration(&definition.text) {
                self.declarations.insert(definition.symbol.clone(), text);
            }
        }
        self.copy_small(&mut assigned);
        if self.private {
            self.keep_uncalled_private(&assigned);
        }
        self.write_modules(&assigned)
    }

    /// For each definition, the one definition that calls it, or `None` when several do or none.
    fn only_callers(&self) -> Vec<Option<usize>> {
        let numbers = self.numbers();
        let mut callers: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); self.definitions.len()];
        for (caller, definition) in self.definitions.iter().enumerate() {
            for symbol in &definition.calls {
                if let Some(&callee) = numbers.get(symbol) {
                    callers[callee].insert(caller);
                }
            }
        }
        (callers.iter())
            .map(|callers| callers.first().copied().filter(|_| callers.len() == 1))
            .collect()
    }

    /// The index of each definition, by its symbol.
    fn numbers(&self) -> HashMap<String, usize> {
        (self.definitions.iter().enumerate())
            .map(|(index, definition)| (definition.symbol.clone(), index))
            .collect()
    }

    /// Makes every function that no module of `assigned` calls in another private to the module
    /// that defines it, as [`keep_private`](Self::keep_private) does for a program that is one.
    fn keep_uncalled_private(&mut self, assigned: &[Vec<usize>]) {
        let mut shared: BTreeSet<String> = BTreeSet::new();
        for part in assigned {
            let calls = (part.iter())
                .map(|&index| &self.definitions[index])
                .map(|definition| (definition.symbol.as_str(), &definition.calls));
            shared.extend(split::declared(calls).into_iter().map(str::to_owned));
        }
        let private =
            (self.definitions.iter_mut()).filter(|definition| !shared.contains(&definition.symbol));
        linkage::define_private(private);
    }

    /// Adds to each of `assigned`, one module's definitions, an internal copy of every small
    /// function they reach in another module through small ones alone.
    fn copy_small(&mut self, assigned: &mut [Vec<usize>]) {
        let numbers = self.numbers();
        // Where each definition's copy is in `definitions`, once a module needed one.
        let mut copies: HashMap<usize, usize> = HashMap::new();
        for part in assigned {
            let mut held: BTreeSet<usize> = part.iter().copied().collect();
            let mut unread = part.clone();
            while let Some(index) = unread.pop() {
                let called: Vec<usize> = (self.definitions[index].calls.iter())
                    .filter_map(|symbol| numbers.get(symbol).copied())
                    .collect();
                for callee in called {
                    if held.contains(&callee) {
                        continue;
                    }
                    let Some(copy) = internal(&self.definitions[callee]) else {
                        continue;
                    };
                    held.insert(callee);
                    unread.push(callee);
                    let next = self.definitions.len();
                    let place = *copies.entry(callee).or_insert(next);
                    if place == next {
                        self.definitions.push(copy);
                    }
                    part.push(place);
                }
            }
        }
    }
}

/// Groups the definitions whose text lengths are `sizes` so that one with an only caller, `callers`,
/// stays beside it: LLVM inlines a private function that is called from one place whatever its
/// size, up to about 3,000 instructions. Without this a program's `zlib.compress` lost the fifth of
/// its time that roadmap 2.25 won.
///
/// A program is a tree of such calls in large part, so a group takes no function longer than
/// [`FOLLOWS`] and grows to half of [`PART`] at most.
fn units(sizes: &[usize], callers: &[Option<usize>]) -> Vec<Vec<usize>> {
    let mut units: Vec<Vec<usize>> = Vec::new();
    let mut lengths: Vec<usize> = Vec::new();
    // The group of each definition so far. A caller comes before what only it calls, except in a
    // cycle of calls, where nothing is gained by following.
    let mut held: Vec<usize> = Vec::with_capacity(sizes.len());
    for (index, &size) in sizes.iter().enumerate() {
        let followed = callers[index]
            .and_then(|caller| held.get(caller).copied())
            .filter(|&unit| size <= FOLLOWS && lengths[unit] + size <= PART / 2);
        let unit = followed.unwrap_or(units.len());
        if unit == units.len() {
            units.push(Vec::new());
            lengths.push(0);
        }
        units[unit].push(index);
        lengths[unit] += size;
        held.push(unit);
    }
    units
}

/// Assigns the groups `units` of definitions, whose text lengths are `sizes`, to at most `parts`
/// runs of about equal length, [`PART`] or more each, and returns each run's definition indices.
///
/// A program's definitions come in the order their calls were found, so a run keeps most functions
/// beside those they call, and the modules need half the copies that parts balanced by size alone
/// do. A group goes to the run its middle falls in.
fn runs(units: &[Vec<usize>], sizes: &[usize], parts: usize) -> Vec<Vec<usize>> {
    let total: usize = sizes.iter().sum();
    let count = parts.min(total / PART).max(1);
    let mut runs = vec![Vec::new(); count];
    let mut before = 0;
    for unit in units {
        let size: usize = unit.iter().map(|&index| sizes[index]).sum();
        let run = (before + size / 2) * count / total.max(1);
        runs[run.min(count - 1)].extend(unit);
        before += size;
    }
    for run in &mut runs {
        run.sort_unstable();
    }
    runs.retain(|run| !run.is_empty());
    runs
}

/// The copy of `definition` for a module that only calls it, or `None` when it is too large to be
/// inlined, or in a cycle of calls, from whose body LLVM must conclude nothing (the `cycles`
/// module).
fn internal(definition: &Definition) -> Option<Definition> {
    let text = definition.text.strip_prefix("define ")?;
    if text.len() > COPIED || text.starts_with("weak_odr ") {
        return None;
    }
    Some(Definition {
        text: format!("define internal {text}"),
        ..definition.clone()
    })
}

/// The declaration of the function whose definition is `text`, with all that its first line
/// promises about its arguments, and that it keeps no pointer to one.
///
/// A Baryon function cannot keep a pointer to an argument, nor give one back: a borrow lasts as
/// long as the call (decision 0006), and a `__getitem__` that lends an element returns where it is,
/// not a pointer to it (decision 0101).
///
/// `None` for the C `main`, which nothing calls.
fn declaration(text: &str) -> Option<String> {
    let line = text.lines().next()?.strip_suffix(" {")?;
    let line = line.strip_prefix("define ")?;
    let line = line.strip_prefix("weak_odr hidden ").unwrap_or(line);
    let end = line.rfind(')')?;
    let signature = match line[end..].strip_prefix(") uwtable !dbg ") {
        Some(_) => &line[..=end],
        None => line,
    };
    Some(format!(
        "declare {}",
        signature.replace("ptr noalias", "ptr noalias nocapture")
    ))
}

#[cfg(test)]
mod tests {
    use super::{COPIED, Definition, FOLLOWS, PART, declaration, internal, runs, units};
    use crate::split::Pieces;
    use std::collections::BTreeSet;

    /// A definition with the text `text` that calls nothing.
    fn definition(text: String) -> Definition {
        Definition {
            symbol: "main.f".to_owned(),
            text,
            calls: BTreeSet::new(),
            pieces: Pieces {
                constants: Vec::new(),
                subprograms: Vec::new(),
                loops: Vec::new(),
            },
        }
    }

    /// Each definition in a group of its own.
    fn alone(sizes: &[usize]) -> Vec<Vec<usize>> {
        units(sizes, &vec![None; sizes.len()])
    }

    #[test]
    fn a_program_is_cut_into_even_runs_in_order() {
        let cut = |sizes: &[usize], parts| runs(&alone(sizes), sizes, parts);
        assert_eq!(cut(&[PART, PART - 1], 8), [[0, 1]], "too small to cut");
        assert_eq!(
            cut(&[PART; 6], 3),
            [[0, 1], [2, 3], [4, 5]],
            "at most three"
        );
        assert_eq!(
            cut(&[10, 4 * PART, 10], 8),
            [[0], [1], [2]],
            "a large one is alone"
        );
        assert!(cut(&[], 8).is_empty());
    }

    #[test]
    fn a_function_stays_beside_its_only_caller() {
        assert_eq!(
            units(&[10, 10, 10, 10], &[None, None, Some(0), Some(2)]),
            [vec![0, 2, 3], vec![1]]
        );
        let long = FOLLOWS + 1;
        assert_eq!(
            units(&[10, long], &[None, Some(0)]),
            [[0], [1]],
            "too long to be inlined"
        );
        assert_eq!(
            units(&[PART / 2, 1], &[None, Some(0)]),
            [[0], [1]],
            "the group is full"
        );
        assert_eq!(
            units(&[10, 10], &[Some(1), Some(0)]),
            [[0, 1]],
            "a cycle of two calls"
        );
        let sizes = [PART, 10, PART, 10, PART, PART];
        let groups = units(&sizes, &[None, None, None, Some(1), None, None]);
        assert_eq!(runs(&groups, &sizes, 2), [vec![0, 1, 2, 3], vec![4, 5]]);
    }

    #[test]
    fn small_functions_outside_cycles_are_copied() {
        let copied = |text: String| internal(&definition(text)).map(|copy| copy.text);
        let small = "define i64 @main.f() {\n  ret i64 1\n}\n";
        assert_eq!(
            copied(small.to_owned()),
            Some(small.replace("define", "define internal"))
        );
        assert_eq!(
            copied(small.replace("define", "define weak_odr hidden")),
            None
        );
        assert_eq!(copied(format!("define {}", "x".repeat(COPIED + 1))), None);
    }

    #[test]
    fn a_declaration_keeps_what_the_definition_promises() {
        let read = "i64 @main.f(ptr noalias readonly align 8 dereferenceable(24) %a1, i64 %a2)";
        let kept = read.replace("noalias", "noalias nocapture");
        for text in [
            format!("define {read} {{\nstart:"),
            format!("define {read} uwtable !dbg !3 {{\nstart:"),
            format!("define weak_odr hidden {read} uwtable !dbg !3 {{\nstart:"),
        ] {
            assert_eq!(
                declaration(&text),
                Some(format!("declare {kept}")),
                "{text}"
            );
        }
    }
}
