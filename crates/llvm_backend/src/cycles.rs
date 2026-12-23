//! Functions that call themselves, directly or through others, and how they are defined so that
//! LLVM draws no conclusion from their bodies (roadmap 1.9.1437).
//!
//! LLVM works out what memory a function touches from its body, then uses that at each call: a
//! function that reads only what its arguments point to gives the same result again as long as
//! that memory stays the same. In `clang` 15 to 17 the pass that does this leaves out the calls a
//! function makes to itself. For a function that walks a tree it so misses that the inner calls
//! read the nodes further down, and an optimized program keeps the answer from before a change
//! to such a node:
//!
//! ```python
//! def count(node: Node) -> int:
//!     total = 1
//!     for kid in node.kids:
//!         total += count(kid)     # reads memory that `node` does not point to itself
//!     return total
//! ```
//!
//! So each function in a cycle of calls is defined as `weak_odr hidden`. `weak_odr` tells LLVM
//! that the linker may pick another copy of the same function, optimized differently, so it
//! concludes nothing from the body and takes a call to touch any memory. It still inlines the
//! function. There is no second copy: each function is defined in one module. `hidden` keeps the
//! symbol inside the program, as every program's symbols are in practice.
//!
//! Every `clang` gets the same text, since the fault is not in what this backend writes and a
//! test on a version would miss a vendor's own numbering, such as Apple's.
//!
//! The functions written beside a definition need nothing of this. A `prange` loop's body and
//! chunk function are reached through the runtime, which is no call that LLVM sees, and the
//! [outlined](crate::function::Function::outlined) function that drops or prints a struct that
//! holds itself calls the runtime, which LLVM already takes to touch any memory.

use crate::Module;
use crate::module::Definition;
use std::collections::HashMap;

/// How a function in a cycle of calls is defined, in place of `define`.
const DEFINE: &str = "define weak_odr hidden";

impl Module<'_, '_> {
    /// Defines each function that is in a cycle of calls as [`DEFINE`] says. A module's text is
    /// written after this, when every function of the program is known.
    pub(crate) fn define_cycles(&mut self) {
        for index in in_cycles(&self.definitions) {
            let text = &mut self.definitions[index].text;
            if text.starts_with("define ") {
                text.replace_range(.."define".len(), DEFINE);
            }
        }
    }
}

/// The indices of the definitions that can call themselves, directly or through others, in
/// increasing order.
///
/// The definitions are split into groups whose members all reach one another (strongly
/// connected components, by Kosaraju's method): a group of several is a cycle, and so is one
/// definition that calls itself. The walks keep their own stacks, so a long chain of calls in a
/// program cannot overflow the compiler's.
///
/// Cost: two passes over the calls.
fn in_cycles(definitions: &[Definition]) -> Vec<usize> {
    let numbers: HashMap<&str, usize> = definitions
        .iter()
        .enumerate()
        .map(|(index, definition)| (definition.symbol.as_str(), index))
        .collect();
    let mut calls: Vec<Vec<usize>> = Vec::with_capacity(definitions.len());
    let mut callers: Vec<Vec<usize>> = vec![Vec::new(); definitions.len()];
    for (index, definition) in definitions.iter().enumerate() {
        let called: Vec<usize> = definition
            .calls
            .iter()
            .filter_map(|symbol| numbers.get(symbol.as_str()).copied())
            .collect();
        for &callee in &called {
            callers[callee].push(index);
        }
        calls.push(called);
    }
    let mut found = Vec::new();
    let mut seen = vec![false; definitions.len()];
    for root in finished(&calls).into_iter().rev() {
        let group = reached(root, &callers, &mut seen);
        if group.len() > 1 || calls[root].contains(&root) {
            found.extend(group);
        }
    }
    found.sort_unstable();
    found
}

/// Every index, each after the ones it reaches first through `edges`: the order a depth-first
/// walk leaves them in.
fn finished(edges: &[Vec<usize>]) -> Vec<usize> {
    let mut order = Vec::with_capacity(edges.len());
    let mut seen = vec![false; edges.len()];
    for root in 0..edges.len() {
        if seen[root] {
            continue;
        }
        seen[root] = true;
        // Each index being walked, with how many of its edges have been followed.
        let mut walk = vec![(root, 0)];
        while let Some((index, followed)) = walk.pop() {
            let Some(&next) = edges[index].get(followed) else {
                order.push(index);
                continue;
            };
            walk.push((index, followed + 1));
            if !seen[next] {
                seen[next] = true;
                walk.push((next, 0));
            }
        }
    }
    order
}

/// The indices not yet `seen` that `root` reaches through `edges`, itself included, which are
/// then seen; none when `root` was.
fn reached(root: usize, edges: &[Vec<usize>], seen: &mut [bool]) -> Vec<usize> {
    let mut group = Vec::new();
    let mut waiting = vec![root];
    while let Some(index) = waiting.pop() {
        if !seen[index] {
            seen[index] = true;
            group.push(index);
            waiting.extend(&edges[index]);
        }
    }
    group
}

#[cfg(test)]
mod tests {
    use super::in_cycles;
    use crate::module::Definition;
    use crate::split::Pieces;

    /// The definition of a function that calls the functions named in `calls`.
    fn definition(symbol: &str, calls: impl Iterator<Item = String>) -> Definition {
        Definition {
            symbol: symbol.to_owned(),
            text: String::new(),
            calls: calls.collect(),
            pieces: Pieces {
                constants: Vec::new(),
                subprograms: Vec::new(),
                loops: Vec::new(),
            },
        }
    }

    /// The names of the functions in a cycle, among functions given as their name, a colon and
    /// the one-letter names of what they call.
    fn cycles(program: &[&str]) -> Vec<String> {
        let definitions: Vec<Definition> = program
            .iter()
            .map(|function| {
                let (name, calls) = function.split_once(':').unwrap();
                definition(name, calls.chars().map(String::from))
            })
            .collect();
        in_cycles(&definitions)
            .into_iter()
            .map(|index| definitions[index].symbol.clone())
            .collect()
    }

    #[test]
    fn a_function_that_calls_itself_is_in_a_cycle() {
        assert_eq!(cycles(&["m:f", "f:fg", "g:"]), ["f"]);
    }

    #[test]
    fn functions_that_call_one_another_are_in_a_cycle() {
        assert_eq!(
            cycles(&["m:a", "a:b", "b:c", "c:ad", "d:"]),
            ["a", "b", "c"]
        );
    }

    #[test]
    fn a_function_between_two_cycles_is_in_neither() {
        assert_eq!(cycles(&["b:b", "c:b", "a:ac", "m:a"]), ["b", "a"]);
    }

    #[test]
    fn a_program_without_recursion_has_no_cycle() {
        // `x` is the runtime's: called and not defined.
        assert_eq!(cycles(&["m:abx", "a:b", "b:x"]), [""; 0]);
    }

    #[test]
    fn a_long_chain_of_calls_does_not_overflow_the_stack() {
        let length = 200_000;
        let definitions: Vec<Definition> = (0..length)
            .map(|index| {
                let next = (index + 1) % length;
                definition(&index.to_string(), std::iter::once(next.to_string()))
            })
            .collect();
        assert_eq!(in_cycles(&definitions).len(), length);
    }
}
