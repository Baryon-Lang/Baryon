//! Splitting a program that `clang` optimizes into modules it can compile at once, without making
//! the program slower (roadmap 2.32).
//!
//! `clang -O2` works on one module, on one core. A program that opens and saves a picture holds
//! the readers and writers of 20 file formats, 31 MB of LLVM IR, and took 28 s to build that way
//! on a machine with four cores. Cut in seven, it takes 8 s, and a fifth more memory: 520 MB.
//!
//! A cut could cost speed where a function calls one in another module, since there LLVM sees only
//! a declaration. So:
//!
//! - **A function with one caller stays beside it**, with all that it alone calls in turn, since
//!   LLVM inlines such a one whatever its size once it is private to the module (the `linkage`
//!   module). Only a chain of calls too long for one module is cut.
//! - **A module has a copy of each small function it calls** that another module defines, and of
//!   the small ones those call, so LLVM inlines the same calls as in a whole program. A copy is
//!   `internal`: LLVM drops it once every call is inlined, and may conclude as much from its body
//!   as from the original's, which it does not for an `available_externally` one. Without these
//!   conclusions a loop that wrote a BMP file took half as long again. One that alone calls a
//!   large function has no copy: it is only as fast beside that one. A module that holds only one
//!   of a function's several calls is told of the others (the `second_calls` module).
//! - **The declaration of a large one says all that its definition promises**, not types alone:
//!   which arguments it only reads, that no other pointer reaches them, and that it keeps no
//!   pointer to them, which in a whole program LLVM works out from the body. A caller's array then
//!   stays as known after the call as before it, its shape above all.
//!
//! What is left is what LLVM concludes from all calls of a large function together, such as an
//! argument that is the same number in each: `zlib_deflate.deflate` takes 1.3% more instructions
//! where only the writers of pictures call it, and opening, saving and changing pictures in 21 ways
//! takes 0.3% more.
//!
//! The results are the same to the bit, as for any split (the `parts` module). The number of
//! modules depends on the program alone, never on the machine's cores, so a program is compiled to
//! the same machine code everywhere.

use crate::library_parts::{gather, library_count, may_part};
use crate::module::Definition;
use crate::second_calls::second_calls;
use crate::{Module, linkage, split};
use std::collections::{BTreeSet, HashMap};

/// The function text each module holds at least, in bytes, once a program has more than [`FEW`]:
/// one to two seconds of `clang -O2`. The smallest plot has 16 MB of text with all that `byplot`
/// gained after 1.0.0: as four modules, one of which took twice the time of the others, it built in
/// 5.3 s, and as six in 4.0 (roadmap 2.82).
const PART: usize = 2_500_000;

/// The number of modules that a program gets with [`SMALL_PART`] bytes of text in each, before each
/// must hold [`PART`]: the cores of a small computer. A program that reads a table, groups and
/// joins it has 6.5 MB of function text, and took 4.6 s to build as one module; as three it takes
/// 2.0 s.
pub(crate) const FEW: usize = 4;

/// The function text each module holds at least, in bytes, while a program has [`FEW`] or fewer:
/// about a second of `clang -O2`. A program with less than twice this stays whole: it takes about
/// two seconds as it is, and what LLVM concludes from all calls of a function together is worth
/// more to a small program. One of 3.9 MB that solves equations with `solve_ivp` took 1 to 7% more
/// instructions when it was cut in two. One that is mostly the library's code for
/// tables or FITS files is cut finer (the `library_parts` module).
const SMALL_PART: usize = 1_900_000;

/// The largest function a module gets a copy of, in bytes of text: about 200 instructions, or five
/// times what LLVM inlines at `-O2` once it has simplified it. Copies up to twice this size changed
/// no running time and took longer to compile.
const COPIED: usize = 20_000;

impl Module<'_, '_> {
    /// The program as at most `parts` modules that `clang` can optimize at once and link together,
    /// running as fast as one module would (the `optimized_parts` module says how). Each function
    /// is defined in one module, with internal copies of small ones where others call them. A
    /// program with less than 3.8 MB of function text, and less than 1.5 MB of the library's for
    /// tables and FITS files, comes back as one module, the same text [`finish`](Self::finish)
    /// writes.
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
        let total: usize = sizes.iter().sum();
        let library: Vec<bool> = (self.definitions.iter())
            .map(|definition| may_part(&definition.symbol))
            .collect();
        let shared: usize = (sizes.iter().zip(&library))
            .filter(|(_, library)| **library)
            .map(|(size, _)| size)
            .sum();
        let whole = module_count(total, parts);
        let count = library_count(shared, total).min(parts).max(whole);
        let callers = self.only_callers();
        let mut units = units(&sizes, &callers, total / count / 2);
        if count > whole {
            units = gather(units, &library);
        }
        let mut assigned = runs(&units, &sizes, count);
        if assigned.len() < 2 {
            return self.split(&assigned);
        }
        self.define_cycles();
        for definition in &self.definitions {
            if let Some(text) = declaration(&definition.text) {
                self.declarations.insert(definition.symbol.clone(), text);
            }
        }
        // A small function that alone calls a large one is only as fast beside it.
        let mut stays = vec![false; sizes.len()];
        for (&size, &caller) in sizes.iter().zip(&callers) {
            if let Some(caller) = caller.filter(|_| size > COPIED) {
                stays[caller] = true;
            }
        }
        self.copy_small(&mut assigned, &stays);
        if self.private {
            self.keep_uncalled_private(&assigned);
        }
        self.add_second_calls(&mut assigned, &callers);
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

    /// Adds to each of `assigned`, one module's definitions, a second call of every function private
    /// to it that one function calls there and others elsewhere in the program: those without an
    /// only caller in `callers`.
    fn add_second_calls(&mut self, assigned: &mut [Vec<usize>], callers: &[Option<usize>]) {
        let shared: BTreeSet<String> = (self.definitions.iter().zip(callers))
            .filter(|(_, caller)| caller.is_none())
            .map(|(definition, _)| definition.symbol.clone())
            .collect();
        for part in assigned {
            let mut calls: HashMap<&str, usize> = HashMap::new();
            for &index in &*part {
                for symbol in &self.definitions[index].calls {
                    *calls.entry(symbol).or_default() += 1;
                }
            }
            let lone = (part.iter())
                .map(|&index| &self.definitions[index])
                .filter(|definition| {
                    let symbol = definition.symbol.as_str();
                    calls.get(symbol) == Some(&1) && shared.contains(symbol)
                });
            if let Some(second) = second_calls(lone) {
                part.push(self.definitions.len());
                self.definitions.push(second);
            }
        }
    }

    /// Adds to each of `assigned`, one module's definitions, an internal copy of every small
    /// function they reach in another module through small ones alone, but for those that `stays`
    /// marks.
    fn copy_small(&mut self, assigned: &mut [Vec<usize>], stays: &[bool]) {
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
                    if held.contains(&callee) || stays[callee] {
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

/// How many modules a program with `total` bytes of function text is written as: at most `parts`.
fn module_count(total: usize, parts: usize) -> usize {
    let few = (total / SMALL_PART).min(FEW);
    few.max(total / PART).min(parts).max(1)
}

/// Groups the definitions whose text lengths are `sizes` so that one with an only caller, `callers`,
/// stays beside it: LLVM inlines a private function that is called from one place whatever its
/// size, up to about 3,000 instructions. Without this a program's `zlib.compress` lost the fifth of
/// its time that roadmap 2.25 won.
///
/// A program is a tree of such calls in large part, so a group holds at most `limit` bytes. Where a
/// caller has no room for a function, that one starts a group of its own with all that it alone
/// calls.
fn units(sizes: &[usize], callers: &[Option<usize>], limit: usize) -> Vec<Vec<usize>> {
    let mut alone_calls: Vec<Vec<usize>> = vec![Vec::new(); sizes.len()];
    for (index, caller) in callers.iter().enumerate() {
        // A caller comes before what only it calls, except in a cycle of calls, where nothing is
        // gained by following.
        if let Some(caller) = caller.filter(|&caller| caller < index) {
            alone_calls[caller].push(index);
        }
    }
    // Each definition's length with all that follows it. The last come first, so what a function
    // alone calls is complete before the function joins its own caller.
    let mut lengths = sizes.to_vec();
    let mut followed = vec![None; sizes.len()];
    for (caller, called) in alone_calls.iter_mut().enumerate().rev() {
        // The shortest join first, since more of them fit. In the order found, finding sources
        // in a picture took 4% more instructions: a longer function had taken their place.
        called.sort_by_key(|&index| lengths[index]);
        for &mut index in called {
            if lengths[caller] + lengths[index] <= limit {
                lengths[caller] += lengths[index];
                followed[index] = Some(caller);
            }
        }
    }
    let mut units: Vec<Vec<usize>> = Vec::new();
    // The group of each definition so far.
    let mut held: Vec<usize> = Vec::with_capacity(sizes.len());
    for (index, caller) in followed.into_iter().enumerate() {
        let unit = caller.map_or(units.len(), |caller| held[caller]);
        if unit == units.len() {
            units.push(Vec::new());
        }
        units[unit].push(index);
        held.push(unit);
    }
    units
}

/// Assigns the groups `units` of definitions, whose text lengths are `sizes`, to `count` runs of
/// about equal length, and returns each run's definition indices. A run that no group's middle
/// falls in is left out.
///
/// A program's definitions come in the order their calls were found, so a run keeps most functions
/// beside those they call, and the modules need half the copies that parts balanced by size alone
/// do. A group goes to the run its middle falls in.
fn runs(units: &[Vec<usize>], sizes: &[usize], count: usize) -> Vec<Vec<usize>> {
    let total: usize = sizes.iter().sum();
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
    // A declaration takes no debug information, which follows the attributes.
    let signature = match line.split_once(") uwtable") {
        Some((before, _)) => &line[..=before.len()],
        None => line,
    };
    // The arguments say so already; the slot for a value that is returned does not.
    let promised = signature
        .replace("ptr noalias nocapture", "ptr noalias")
        .replace("ptr noalias", "ptr noalias nocapture");
    Some(format!("declare {promised}"))
}

#[cfg(test)]
mod tests {
    use super::{
        COPIED, Definition, PART, SMALL_PART, declaration, internal, module_count, runs, units,
    };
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
        units(sizes, &vec![None; sizes.len()], PART)
    }

    #[test]
    fn a_program_is_cut_into_even_runs_in_order() {
        let cut = |sizes: &[usize], count| runs(&alone(sizes), sizes, count);
        assert_eq!(cut(&[PART, PART], 1), [[0, 1]]);
        assert_eq!(cut(&[PART; 6], 3), [[0, 1], [2, 3], [4, 5]]);
        assert_eq!(
            cut(&[10, 4 * PART, 10], 4),
            [[0], [1], [2]],
            "a large one is alone"
        );
        assert!(cut(&[], 1).is_empty());
    }

    #[test]
    fn a_program_gets_four_small_modules_before_large_ones() {
        assert_eq!(module_count(0, 8), 1);
        assert_eq!(module_count(2 * SMALL_PART - 1, 8), 1, "too small to cut");
        assert_eq!(module_count(2 * SMALL_PART, 8), 2);
        assert_eq!(module_count(4 * SMALL_PART, 8), 4);
        assert_eq!(module_count(5 * PART - 1, 8), 4, "no fifth small one");
        assert_eq!(module_count(5 * PART, 8), 5);
        assert_eq!(module_count(100 * PART, 8), 8, "at most eight");
        assert_eq!(module_count(100 * PART, 0), 1);
    }

    #[test]
    fn a_function_stays_beside_its_only_caller() {
        assert_eq!(
            units(&[10; 4], &[None, None, Some(0), Some(2)], 30),
            [vec![0, 2, 3], vec![1]]
        );
        assert_eq!(
            units(&[10; 4], &[None, Some(0), Some(0), Some(1)], 30),
            [vec![0, 2], vec![1, 3]],
            "the longer one leaves, with what it alone calls"
        );
        assert_eq!(
            units(&[10, 10], &[Some(1), Some(0)], 30),
            [[0, 1]],
            "a cycle of two calls"
        );
        let sizes = [PART, 10, PART, 10, PART, PART];
        let groups = units(&sizes, &[None, None, None, Some(1), None, None], PART);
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
        let read = "void @main.f(ptr noalias align 8 dereferenceable(24) %_0, \
                    ptr noalias nocapture readonly align 8 dereferenceable(24) %a1, i64 %a2)";
        let kept = read.replace("noalias align", "noalias nocapture align");
        for text in [
            format!("define {read} {{\nstart:"),
            format!("define {read} uwtable !dbg !3 {{\nstart:"),
            format!("define weak_odr hidden {read} uwtable !dbg !3 {{\nstart:"),
            format!("define {read} uwtable \"probe-stack\"=\"inline-asm\" !dbg !3 {{\nstart:"),
            format!(
                "define {read} uwtable(sync) \"frame-pointer\"=\"non-leaf\" !dbg !3 {{\nstart:"
            ),
        ] {
            assert_eq!(
                declaration(&text),
                Some(format!("declare {kept}")),
                "{text}"
            );
        }
    }
}
