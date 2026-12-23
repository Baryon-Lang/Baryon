//! Which of a program's functions the linker sees (roadmap 2.25).
//!
//! A function LLVM may expect a caller for outside its module has to stay as its signature says,
//! and in the machine code even when every call of it was inlined. A program compiled as one module
//! has no such caller but the C runtime's of `main`, so its functions can be `internal`: LLVM
//! then fits a function to the calls it has, inlines one that is called once whatever its size,
//! and drops what nothing calls.

use crate::Module;
use crate::module::Definition;

/// How a function that only its own module calls is defined, in place of `define`.
const DEFINE: &str = "define internal";

impl Module<'_, '_> {
    /// Makes every function but the C `main` private to the program when the program is written as
    /// one module, as a release build's is, so LLVM can fit each function to its calls: inline
    /// one called from a single place whatever its size, and leave out one nothing calls. A
    /// program written as several modules keeps to one module only what no other calls, and only in
    /// a release build (the `optimized_parts` module).
    ///
    /// A function in a cycle of calls stays as it is, because LLVM must not draw conclusions
    /// from its body (the `cycles` module).
    ///
    /// Cost: none at run time. `zlib.compress` runs 11 to 27% faster for it and a program that
    /// uses much of the library is about 5% smaller, in the same build time.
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
    /// module.keep_private();
    /// module.entry("main.main", &[])?;
    /// assert!(module.finish().starts_with("define i32 @main()"));
    /// # Ok::<(), llvm_backend::Unsupported>(())
    /// ```
    pub fn keep_private(&mut self) {
        self.private = true;
    }
}

/// Defines each function but the C `main` as [`DEFINE`] says, unless its definition already names
/// a linkage, as one in a cycle of calls does.
pub(crate) fn define_private<'d>(definitions: impl IntoIterator<Item = &'d mut Definition>) {
    for definition in definitions {
        let text = &mut definition.text;
        let linked = ["define internal ", "define weak_odr "];
        if definition.symbol != "main"
            && text.starts_with("define ")
            && !linked.iter().any(|start| text.starts_with(start))
        {
            text.replace_range(.."define".len(), DEFINE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::define_private;
    use crate::module::Definition;
    use crate::split::Pieces;
    use std::collections::BTreeSet;

    /// The first line of `text`, the definition of `symbol`, once it is private.
    fn private(symbol: &str, text: &str) -> String {
        let mut definitions = [Definition {
            symbol: symbol.to_owned(),
            text: text.to_owned(),
            calls: BTreeSet::new(),
            pieces: Pieces {
                constants: Vec::new(),
                subprograms: Vec::new(),
                loops: Vec::new(),
            },
        }];
        define_private(&mut definitions);
        let [definition] = definitions;
        definition.text
    }

    #[test]
    fn only_a_function_without_a_linkage_becomes_internal() {
        assert_eq!(
            private("main.f", "define i64 @main.f(i64 %a1) {\n}\n"),
            "define internal i64 @main.f(i64 %a1) {\n}\n"
        );
        for (symbol, text) in [
            ("main", "define i32 @main() {\n}\n"),
            ("main.g", "define weak_odr hidden void @main.g() {\n}\n"),
            ("main.h", "define internal void @main.h() {\n}\n"),
        ] {
            assert_eq!(private(symbol, text), text);
        }
    }
}
