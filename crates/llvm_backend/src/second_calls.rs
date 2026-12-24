//! Keeping LLVM from inlining a function because its module happens to hold one call of it
//! (roadmap 2.44).
//!
//! LLVM inlines a private function that is called from one place whatever its size, up to about
//! 3,000 instructions, since nothing is left of the original. In a program that is one module this
//! is right: the function has one caller. A program that is split has copies of small functions
//! (the `optimized_parts` module), so a module may hold one of the program's several calls of a
//! function that is private to it. Inlining that call made `re.search` 5% slower: a binary search
//! that is seldom needed went into the test of every character.
//!
//! So a module says that there are other calls: beside the function stands a second function that
//! calls it. That one is `available_externally`, which tells LLVM that its machine code is
//! elsewhere, so it is dropped after inlining and leaves nothing in the executable, and
//! `llvm.compiler.used` names it, so it is not dropped before. A program's calls are then inlined
//! as they are in one module: seven programs that sort, group, filter and transform run as many
//! instructions either way, to four digits.

use crate::module::Definition;
use crate::split::Pieces;
use std::collections::BTreeSet;

/// The definition that holds a second call of each of `private`, functions defined `internal` in
/// the module it is put in, or `None` when none is.
pub(crate) fn second_calls<'d>(
    private: impl IntoIterator<Item = &'d Definition>,
) -> Option<Definition> {
    let callers: Vec<(String, String)> = (private.into_iter().enumerate())
        .filter_map(|(number, function)| {
            let name = format!("@baryon.second.{number}");
            Some((caller(&name, &function.text)?, format!("ptr {name}")))
        })
        .collect();
    if callers.is_empty() {
        return None;
    }
    let (texts, names): (Vec<String>, Vec<String>) = callers.into_iter().unzip();
    let used = format!(
        "@llvm.compiler.used = appending global [{} x ptr] [{}], section \"llvm.metadata\"\n",
        names.len(),
        names.join(", ")
    );
    Some(Definition {
        symbol: "llvm.compiler.used".to_owned(),
        text: used + &texts.concat(),
        calls: BTreeSet::new(),
        pieces: Pieces {
            constants: Vec::new(),
            subprograms: Vec::new(),
            loops: Vec::new(),
        },
    })
}

/// The function `name` that takes what the internal function defined by `text` takes, calls it and
/// gives back what it gives. `None` for a text that does not start with such a definition.
fn caller(name: &str, text: &str) -> Option<String> {
    let line = text.lines().next()?.strip_prefix("define internal ")?;
    // A result's type holds no `@`, and a symbol with a parenthesis in it is in quotes.
    let (returned, rest) = line.split_at(line.find('@')?);
    let symbol = match rest.strip_prefix("@\"") {
        Some(quoted) => &rest[..quoted.find('"')? + 3],
        None => &rest[..rest.find('(')?],
    };
    let returned = returned.trim_end();
    // Up to the parenthesis that closes the arguments: one may be `dereferenceable(24)`.
    let arguments = &rest[symbol.len()..];
    let mut depth = 0_usize;
    let end = arguments.find(|character| {
        match character {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        depth == 0
    })?;
    let arguments = &arguments[..=end];
    let call = format!("call {returned} {symbol}{arguments} noinline");
    let body = if returned == "void" {
        format!("  {call}\n  ret void\n")
    } else {
        format!("  %result = {call}\n  ret {returned} %result\n")
    };
    Some(format!(
        "\ndefine available_externally {returned} {name}{arguments} noinline {{\n{body}}}\n"
    ))
}

#[cfg(test)]
mod tests {
    use super::{Definition, Pieces, second_calls};
    use std::collections::BTreeSet;

    /// The copy of a function whose first line is `line`.
    fn copy(line: &str) -> Definition {
        Definition {
            symbol: "main.f".to_owned(),
            text: format!("{line}\n  unreachable\n}}\n"),
            calls: BTreeSet::new(),
            pieces: Pieces {
                constants: Vec::new(),
                subprograms: Vec::new(),
                loops: Vec::new(),
            },
        }
    }

    #[test]
    fn a_second_call_passes_on_arguments_and_result() {
        let copies = [
            copy("define internal i64 @main.f(ptr align 8 dereferenceable(24) %a1, i64 %a2) {"),
            copy("define internal void @\"<std>.f[Fixed[f64, (2,)]]\"() uwtable !dbg !3 {"),
        ];
        let written = second_calls(&copies).map(|definition| definition.text);
        assert_eq!(
            written.as_deref(),
            Some(
                "@llvm.compiler.used = appending global [2 x ptr] \
                 [ptr @baryon.second.0, ptr @baryon.second.1], section \"llvm.metadata\"\n\
                 \n\
                 define available_externally i64 \
                 @baryon.second.0(ptr align 8 dereferenceable(24) %a1, i64 %a2) noinline {\n  \
                 %result = call i64 \
                 @main.f(ptr align 8 dereferenceable(24) %a1, i64 %a2) noinline\n  \
                 ret i64 %result\n\
                 }\n\
                 \n\
                 define available_externally void @baryon.second.1() noinline {\n  \
                 call void @\"<std>.f[Fixed[f64, (2,)]]\"() noinline\n  \
                 ret void\n\
                 }\n"
            )
        );
    }

    #[test]
    fn nothing_is_written_for_no_copies() {
        assert!(second_calls(&[]).is_none());
    }
}
