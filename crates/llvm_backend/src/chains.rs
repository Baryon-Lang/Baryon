//! The drop of a struct that holds itself (decision 0076), written so a long chain of links does
//! not use one stack frame per link.
//!
//! A struct that holds itself is dropped by two [outlined](Function::outlined) functions: `drop`
//! runs its `__del__`, if it has one, and calls `fields`, which drops each field that owns
//! memory, in order. A field that holds the struct itself through a boxed `T | None`, the `next`
//! of a linked list, is not dropped by calling `drop` again, which would recurse once per link
//! and overflow the stack on a list of a few hundred thousand links. `fields` walks the chain in
//! a loop instead:
//!
//! ```text
//! link = value.next; value.next = null
//! while link is not null:
//!     link.__del__()                  # sees its own `next`, as Python's would
//!     after = link.next; link.next = null
//!     fields(link)                    # its `next` is null now, so this does not recurse
//!     free(link)
//!     link = after
//! ```
//!
//! The links are dropped front to back, each one's `__del__` before its fields, as the recursive
//! drop orders them.
//!
//! A chain need not go through the struct's own field. Two structs may hold each other, `A.b:
//! B | None` and `B.a: A | None`; the `T | None` may sit in a struct held by value or in a
//! tuple, `rest: tuple[int, Tup | None]`. For a struct with no `T | None` field of its own type,
//! `fields` looks for the shortest *cycle* of boxes back to it ([`Function::cycle`]), each a
//! [`Hop`]: in a value of one type, the path of fields and tuple items to the box that holds the
//! next value. It takes the first box off the field that holds it, drops that field, now without
//! its chain, and walks the cycle in the same loop, a value of each type in turn, each one's
//! `__del__`, then its box taken off, its fields, and its memory freed (roadmap 1.9.221). A
//! `__del__` of a struct held by value on the way, the `Inner` of `Outer.inner: Inner` with
//! `Inner.next: Outer | None`, runs after its box is taken off, so it sees `None` there.
//!
//! A structure that nests through a `list` or a `dict`, a tree, still recurses once per level
//! of nesting, which a tree's depth rarely makes deep.

use crate::Unsupported;
use crate::function::Function;
use std::collections::VecDeque;
use std::fmt::Write as _;
use types::{Type, TypeKind};

/// The most boxes a cycle back to a struct goes through, past which its drop recurses as before:
/// a cycle through more types than this is not a shape programs write.
const MOST_HOPS: usize = 4;

/// One step of a chain: in a value of type `from`, the box at the field path `path`, which holds
/// the next value, of type `to`.
#[derive(Clone)]
struct Hop<'db> {
    /// The type of the value the box is in.
    from: Type<'db>,
    /// The positions of the fields and tuple items from that value to the box.
    path: Vec<u32>,
    /// The type of the value in the box.
    to: Type<'db>,
}

impl<'db> Function<'_, '_, 'db> {
    /// Drops the struct of type `ty`, which holds itself, at `address`: calls the outlined
    /// `drop` function of `ty`, writing it and `fields` on first use.
    ///
    /// # Errors
    ///
    /// Fails when a field's drop needs what the backend does not build.
    pub(crate) fn drop_holding_itself(
        &mut self,
        address: &str,
        ty: Type<'db>,
    ) -> Result<(), Unsupported> {
        let drop = self.outlined("drop", ty, "ptr %value", &mut |function| {
            function.destroy("%value", ty)?;
            let fields = function.chain_fields(ty)?;
            function.line(&format!("call void {fields}(ptr %value)"));
            Ok(())
        })?;
        self.line(&format!("call void {drop}(ptr {address})"));
        Ok(())
    }

    /// The symbol of the outlined `fields` function of `ty`, which drops each field of a `ty`
    /// that owns memory, in order, walking a chain of links in a loop.
    fn chain_fields(&mut self, ty: Type<'db>) -> Result<String, Unsupported> {
        self.outlined("fields", ty, "ptr %value", &mut |function| {
            let container = function.types.value(ty)?;
            let own = (0..)
                .map_while(|position| function.field(ty, position).ok())
                .any(|field| function.is_link(field, ty));
            let cycle = if own { None } else { function.cycle(ty) };
            let mut position = 0;
            while let Ok(field) = function.field(ty, position) {
                if function.owns_memory(field) {
                    let at = function.emit(&format!(
                        "getelementptr inbounds {container}, ptr %value, i32 0, i32 {position}"
                    ));
                    if function.is_link(field, ty) {
                        function.walk_chain(&at, ty, position)?;
                    } else if let Some(cycle) =
                        cycle.as_ref().filter(|cycle| cycle[0].path[0] == position)
                    {
                        let first = function.take_box("%value", &cycle[0])?;
                        function.drop_value(&at, field)?;
                        function.walk_cycle(&first, cycle)?;
                    } else {
                        function.drop_value(&at, field)?;
                    }
                }
                position += 1;
            }
            Ok(())
        })
    }

    /// The shortest cycle of boxes from a value of `ty` back to one of `ty`, through at most
    /// [`MOST_HOPS`] of them, or `None`. The boxes of each value are tried in field order, so
    /// the cycle found is always the same.
    fn cycle(&self, ty: Type<'db>) -> Option<Vec<Hop<'db>>> {
        let mut queue = VecDeque::from([(ty, Vec::new())]);
        let mut seen = vec![ty];
        while let Some((at, hops)) = queue.pop_front() {
            for (path, to) in self.boxes(at) {
                let mut next: Vec<Hop<'db>> = hops.clone();
                next.push(Hop { from: at, path, to });
                if to == ty {
                    return Some(next);
                }
                if !seen.contains(&to) && next.len() < MOST_HOPS {
                    seen.push(to);
                    queue.push_back((to, next));
                }
            }
        }
        None
    }

    /// Every box of a struct that holds itself in a value of `ty`, reached through its fields
    /// and tuple items without passing another box: each one's path and the type in it.
    fn boxes(&self, ty: Type<'db>) -> Vec<(Vec<u32>, Type<'db>)> {
        let mut found = Vec::new();
        self.boxes_within(ty, &mut Vec::new(), &mut found);
        found
    }

    /// The boxes of [`boxes`](Self::boxes) inside the value of `ty` at `path`, added to `found`.
    /// A struct holds no struct by value that holds it by value, so this ends.
    fn boxes_within(
        &self,
        ty: Type<'db>,
        path: &mut Vec<u32>,
        found: &mut Vec<(Vec<u32>, Type<'db>)>,
    ) {
        let mut position = 0;
        while let Ok(field) = self.field(ty, position) {
            path.push(position);
            match field.kind(self.types.db) {
                TypeKind::Optional(value) if self.types.boxed(field) => {
                    found.push((path.clone(), *value));
                }
                TypeKind::Tuple(_) | TypeKind::Struct(_) => self.boxes_within(field, path, found),
                _ => {}
            }
            path.pop();
            position += 1;
        }
    }

    /// Takes the box of `hop` off the value at `address`, a value of `hop.from`: returns the
    /// pointer it held and leaves null, `None`, in its place.
    fn take_box(&mut self, address: &str, hop: &Hop<'db>) -> Result<String, Unsupported> {
        let container = self.types.value(hop.from)?;
        let mut indices = String::new();
        for position in &hop.path {
            let _ = write!(indices, ", i32 {position}");
        }
        let at = self.emit(&format!(
            "getelementptr inbounds {container}, ptr {address}, i32 0{indices}"
        ));
        let pointer = self.emit(&format!("load ptr, ptr {at}"));
        self.line(&format!("store ptr null, ptr {at}"));
        Ok(pointer)
    }

    /// Drops the chain whose first value, of type `cycle[0].to`, is at `first`, taken off its
    /// box: one pass of the loop per turn of the cycle, a value of each of its types in turn,
    /// each one's `__del__`, its box taken off, its fields and its memory, until a box is empty.
    fn walk_cycle(&mut self, first: &str, cycle: &[Hop<'db>]) -> Result<(), Unsupported> {
        let [enter, done] = [(); 2].map(|()| self.fresh_block());
        let start = self.fresh_block();
        let back = self.fresh_block();
        self.line(&format!("br label %{enter}"));
        self.line_label(&enter);
        self.line(&format!("br label %{start}"));
        self.line_label(&start);
        let mut link = self.fresh();
        let mut after = String::new();
        // `after` of the last value is not written yet, so the `phi` names it by a name taken
        // now.
        let last = self.fresh();
        self.line(&format!(
            "{link} = phi ptr [ {first}, %{enter} ], [ {last}, %{back} ]"
        ));
        for (index, hop) in cycle.iter().enumerate() {
            let ty = hop.to;
            let outgoing = &cycle[(index + 1) % cycle.len()];
            let layout = types::layout(self.types.db, ty, self.types.declared)
                .map_err(|_| self.types.unsupported(ty))?;
            let body = self.fresh_block();
            let more = self.emit(&format!("icmp ne ptr {link}, null"));
            self.line(&format!("br i1 {more}, label %{body}, label %{done}"));
            self.line_label(&body);
            self.destroy(&link, ty)?;
            after = self.take_box(&link, outgoing)?;
            let fields = self.chain_fields(ty)?;
            self.line(&format!("call void {fields}(ptr {link})"));
            self.deallocate(&link, &layout.size().to_string(), layout);
            if index + 1 < cycle.len() {
                link.clone_from(&after);
            }
        }
        self.line(&format!("{last} = getelementptr i8, ptr {after}, i64 0"));
        self.line(&format!("br label %{back}"));
        self.line_label(&back);
        self.line(&format!("br label %{start}"));
        self.line_label(&done);
        Ok(())
    }

    /// Whether `field` is a boxed `ty | None`, a link to another `ty`.
    fn is_link(&self, field: Type<'db>, ty: Type<'db>) -> bool {
        matches!(field.kind(self.types.db), TypeKind::Optional(value) if *value == ty)
            && self.types.boxed(field)
    }

    /// Drops the chain of `ty`s whose first link is at `at`, field `position` of each: one loop
    /// iteration per link, as the module explains.
    fn walk_chain(&mut self, at: &str, ty: Type<'db>, position: u32) -> Result<(), Unsupported> {
        let layout = types::layout(self.types.db, ty, self.types.declared)
            .map_err(|_| self.types.unsupported(ty))?;
        let container = self.types.value(ty)?;
        let first = self.emit(&format!("load ptr, ptr {at}"));
        self.line(&format!("store ptr null, ptr {at}"));
        let [enter, test, body, done] = [(); 4].map(|()| self.fresh_block());
        let (link, after) = (self.fresh(), self.fresh());
        self.line(&format!("br label %{enter}"));
        self.line_label(&enter);
        self.line(&format!("br label %{test}"));
        self.line_label(&test);
        // The loop's back edge comes from the end of `body`, which `destroy` may split into
        // several blocks, so the edge names the block that ends it, `step`.
        let step = self.fresh_block();
        self.line(&format!(
            "{link} = phi ptr [ {first}, %{enter} ], [ {after}, %{step} ]"
        ));
        let more = self.emit(&format!("icmp ne ptr {link}, null"));
        self.line(&format!("br i1 {more}, label %{body}, label %{done}"));
        self.line_label(&body);
        self.destroy(&link, ty)?;
        let next = self.emit(&format!(
            "getelementptr inbounds {container}, ptr {link}, i32 0, i32 {position}"
        ));
        self.line(&format!("{after} = load ptr, ptr {next}"));
        self.line(&format!("store ptr null, ptr {next}"));
        let fields = self.chain_fields(ty)?;
        self.line(&format!("call void {fields}(ptr {link})"));
        self.deallocate(&link, &layout.size().to_string(), layout);
        self.line(&format!("br label %{step}"));
        self.line_label(&step);
        self.line(&format!("br label %{test}"));
        self.line_label(&done);
        Ok(())
    }
}
