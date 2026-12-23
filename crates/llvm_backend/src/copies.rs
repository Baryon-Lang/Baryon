//! `x.copy()`: [`Builtin::Copy`](mir::Builtin::Copy), a new value that owns memory of its own
//! (roadmap 1.9.60 and 1.9.428, decision 0066). Lowering writes this one call for a list, a
//! `dict`, a struct with no `copy` of its own, and any value whose type is a type parameter;
//! the backend, which sees each instance's own type, writes the copy that type needs.
//!
//! | Type | The copy |
//! | --- | --- |
//! | a number, `bool`, enum, `Fixed` array, `Copy` struct | the value itself |
//! | `str` | a new `str` with the same bytes, through the runtime's string builder |
//! | `list` | a new buffer of exactly its elements, one `llvm.memcpy`, then each element's parts |
//! | `Array` | a new array of the same shape, its elements in row-major order |
//! | `dict` | a new table with the same entries, copied by the runtime, then each entry's parts |
//! | a struct with its own `copy` | what that method returns ([`Module::copiers`]) |
//! | another struct, or a tuple | each field or item, in order |
//! | `T \| None`, or a union | the value it holds |
//!
//! A copy is made in two steps. The value's own bytes are copied to where the copy goes, so
//! each `str`, list and box in it still points at the original's memory; then
//! [`own_parts`](Function::own_parts) walks the copy and replaces each such part with a copy of
//! its own, in place. A value that owns nothing needs the first step alone, and so does each
//! element of a list or a `dict` of them, whose bytes are copied all at once.
//!
//! A struct that holds itself, a linked list or a tree, is copied by a loop rather than one
//! call per link (the `links` module). A file, a random generator, a device array and a struct
//! whose class has `__del__` but no `copy` have no copy; the checker refuses them, and one that
//! reaches here through a type parameter is reported by name.
//!
//! Cost: one allocation per `str`, list, array and box, two per `dict`, and one pass over the
//! bytes.

mod containers;
mod links;

use crate::call::call_word;
use crate::function::{Function, block_label};
use crate::ty::Repr;
use crate::{Module, Unsupported};
use links::Links;
use mir::{Argument, BlockId, Place};
use types::{Nominal, Type, TypeKind};

/// The callback a module without [`Module::copiers`] uses: no struct has its own `copy`.
pub(crate) fn none(_: &Nominal<'_>) -> Option<String> {
    None
}

impl<'a, 'db> Module<'a, 'db> {
    /// Calls the function `copier` names, for a struct whose class defines `copy`, whenever a
    /// value of the struct inside another one is copied: `def copy(self) -> Name`, which
    /// borrows the value and cannot fail. Without it, every struct is copied field by field.
    /// Call it before [`define`](Self::define).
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
    /// let copier = |_: &types::Nominal<'_>| Some("main.Grid.copy".to_owned());
    /// let mut module =
    ///     llvm_backend::Module::new(&database, &sources, &declared, &names, &symbol);
    /// module.copiers(&copier);
    /// // Nothing is copied yet, so nothing calls it.
    /// assert!(!module.finish().contains("main.Grid.copy"));
    /// ```
    pub fn copiers(&mut self, copier: &'a dyn Fn(&Nominal<'db>) -> Option<String>) {
        self.types.copier = copier;
    }
}

impl<'db> Function<'_, '_, 'db> {
    /// Writes `Builtin::Copy`: the value its one argument borrows, copied into `destination`;
    /// then goes to `target`.
    pub(crate) fn copy_built(
        &mut self,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
    ) -> Result<(), Unsupported> {
        let [Argument::Borrow(source)] = arguments else {
            return Err(Unsupported::new("a copy with these arguments"));
        };
        let (from, ty) = self.place(source)?;
        let (to, _) = self.place(destination)?;
        self.copy_bytes(&from, &to, ty)?;
        self.own_parts(&to, ty, None)?;
        self.line(&format!("br label %{}", block_label(target)));
        Ok(())
    }

    /// Copies the bytes of the value of type `ty` at `from` to `to`.
    fn copy_bytes(&mut self, from: &str, to: &str, ty: Type<'db>) -> Result<(), Unsupported> {
        if let Some(value) = self.load(from, ty)? {
            let llvm = self.types.value(ty)?;
            self.store_from(to, (ty, &llvm), &value, None)?;
            self.zero_padding(to, ty)?;
        }
        Ok(())
    }

    /// Replaces each part of the value of type `ty` at `address` that points at memory with a
    /// copy of its own. The value is a copy of another one's bytes, so its parts are still the
    /// other's. `links` is the loop that copies a struct that holds itself, when the value is in
    /// one: it takes each box the value holds, rather than a call.
    fn own_parts(
        &mut self,
        address: &str,
        ty: Type<'db>,
        links: Option<&Links<'db>>,
    ) -> Result<(), Unsupported> {
        if !self.has_parts(ty) {
            return Ok(());
        }
        if let TypeKind::Struct(nominal) = ty.kind(self.types.db) {
            if let Some(symbol) = (self.types.copier)(nominal) {
                return self.call_copier(&symbol, address, ty);
            }
            if self.has_destructor(ty) {
                return Err(self.no_copy(ty));
            }
        }
        match ty.kind(self.types.db) {
            TypeKind::Str => {
                let value = self.emit(&format!("load {}, ptr {address}", crate::text::TEXT));
                let copy = self.copy_text(&value);
                self.line(&format!(
                    "store {} {copy}, ptr {address}",
                    crate::text::TEXT
                ));
                Ok(())
            }
            TypeKind::List(_) => self.copy_list(address, ty),
            TypeKind::Dict { .. } => self.copy_dict(address, ty),
            TypeKind::Array { element, .. } if !self.has_parts(*element) => {
                let copy = self.copy_array(address, ty)?;
                let llvm = self.types.value(ty)?;
                self.line(&format!("store {llvm} {copy}, ptr {address}"));
                Ok(())
            }
            TypeKind::Struct(_)
                if links.is_none()
                    && types::holds_itself(self.types.db, ty, self.types.declared) =>
            {
                self.copy_holding_itself(address, ty)
            }
            TypeKind::Tuple(_) | TypeKind::Struct(_) => self.own_fields(address, ty, links),
            TypeKind::Optional(value) if self.types.boxed(ty) => {
                self.copy_box(address, *value, links)
            }
            TypeKind::Optional(value) => {
                let container = self.types.value(ty)?;
                let [inside, flag] = [0, 1].map(|index| {
                    self.emit(&format!(
                        "getelementptr inbounds {container}, ptr {address}, i32 0, i32 {index}"
                    ))
                });
                let present = self.emit(&format!("load i1, ptr {flag}"));
                let [copy, done] = [(); 2].map(|()| self.fresh_block());
                self.line(&format!("br i1 {present}, label %{copy}, label %{done}"));
                self.line_label(&copy);
                self.own_parts(&inside, *value, links)?;
                self.line(&format!("br label %{done}"));
                self.line_label(&done);
                Ok(())
            }
            TypeKind::Union(_) => self.each_member(
                address,
                ty,
                &Self::has_parts,
                &mut |function, at, member| function.own_parts(at, member, links),
            ),
            _ => Err(self.no_copy(ty)),
        }
    }

    /// Replaces the parts of each field or item of the struct or tuple of type `ty` at
    /// `address`, in order, as [`own_parts`](Self::own_parts) does.
    fn own_fields(
        &mut self,
        address: &str,
        ty: Type<'db>,
        links: Option<&Links<'db>>,
    ) -> Result<(), Unsupported> {
        let container = self.types.value(ty)?;
        let slots = match ty.kind(self.types.db) {
            TypeKind::Struct(nominal) => {
                let names = (self.types.names)(nominal);
                names.members.len()..names.members.len() + names.kept
            }
            _ => 0..0,
        };
        let mut position = 0;
        while let Ok(field) = self.types.field(ty, position) {
            if self.has_parts(field) {
                let at = self.emit(&format!(
                    "getelementptr inbounds {container}, ptr {address}, i32 0, i32 {position}"
                ));
                if slots.contains(&(position as usize)) {
                    self.empty_slot(&at);
                } else {
                    self.own_parts(&at, field, links)?;
                }
            }
            position += 1;
        }
        Ok(())
    }

    /// Replaces the struct of type `ty` at `address` with what its own `copy`, the function
    /// `symbol`, returns for it.
    fn call_copier(
        &mut self,
        symbol: &str,
        address: &str,
        ty: Type<'db>,
    ) -> Result<(), Unsupported> {
        let callee = crate::literal::global(symbol);
        let Repr::Value(llvm) = self.types.repr(ty)? else {
            self.declare(symbol, &format!("declare void {callee}()"));
            self.line(&format!("call void {callee}()"));
            return Ok(());
        };
        if self.types.large(ty) {
            // The method returns through its first parameter, and reads the value it copies.
            let copy = self.slot(&llvm);
            self.declare(symbol, &format!("declare void {callee}(ptr, ptr)"));
            self.line(&format!("call void {callee}(ptr {copy}, ptr {address})"));
            let copied = self.large_copy(address, &copy, ty)?;
            self.line(&copied);
            return self.zero_padding(address, ty);
        }
        self.declare(symbol, &format!("declare {llvm} {callee}(ptr)"));
        let word = call_word(&llvm);
        let copy = self.emit(&format!("{word} {llvm} {callee}(ptr {address})"));
        self.line(&format!("store {llvm} {copy}, ptr {address}"));
        self.zero_padding(address, ty)
    }

    /// Whether a copy of a value of `ty` is more than its bytes: it owns memory, or holds a
    /// struct with its own `copy`.
    fn has_parts(&self, ty: Type<'db>) -> bool {
        // A type that owns nothing holds no list and no box, so this ends.
        self.owns_memory(ty)
            || match ty.kind(self.types.db) {
                TypeKind::Struct(nominal) if (self.types.copier)(nominal).is_some() => true,
                TypeKind::Tuple(_) | TypeKind::Struct(_) => (0..)
                    .map_while(|position| self.types.field(ty, position).ok())
                    .any(|field| self.has_parts(field)),
                TypeKind::Optional(value) => self.has_parts(*value),
                TypeKind::Union(members) => members.iter().any(|&member| self.has_parts(member)),
                _ => false,
            }
    }

    /// The error for a type with no copy.
    fn no_copy(&self, ty: Type<'db>) -> Unsupported {
        Unsupported::new(format!("copying `{}`", ty.display(self.types.db)))
    }

    /// Runs `body` once for each index from 0 up to `count`, an `i64`, passing the index.
    pub(crate) fn counted_loop(
        &mut self,
        count: &str,
        body: &mut dyn FnMut(&mut Self, &str) -> Result<(), Unsupported>,
    ) -> Result<(), Unsupported> {
        let [enter, test, inside, step, done] = [(); 5].map(|()| self.fresh_block());
        let (index, next) = (self.fresh(), self.fresh());
        self.line(&format!("br label %{enter}"));
        self.line_label(&enter);
        self.line(&format!("br label %{test}"));
        self.line_label(&test);
        self.line(&format!(
            "{index} = phi i64 [ 0, %{enter} ], [ {next}, %{step} ]"
        ));
        let more = self.emit(&format!("icmp slt i64 {index}, {count}"));
        self.line(&format!("br i1 {more}, label %{inside}, label %{done}"));
        self.line_label(&inside);
        body(self, &index)?;
        self.line(&format!("br label %{step}"));
        self.line_label(&step);
        self.line(&format!("{next} = add i64 {index}, 1"));
        self.line(&format!("br label %{test}"));
        self.line_label(&done);
        Ok(())
    }
}
