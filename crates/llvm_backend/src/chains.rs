//! The drop of a struct that holds itself (decision 0076), written so a long chain of links does
//! not use one stack frame per link.
//!
//! A struct that holds itself holds a *box*, a boxed `T | None` that points to the next value
//! on the heap or is null: in a field of its own, as the `next` of a linked list or the `left`
//! and `right` of a tree, or inside a struct or tuple it holds by value, as in `Outer.inner:
//! Inner` with `Inner.next: Outer | None`. The box may hold another type, so two structs may
//! hold each other, `A.b: B | None` and `B.a: A | None`. Dropping what a box holds by calling
//! the drop again would take one stack frame per link and overflow the stack on a chain of a
//! few hundred thousand links. So each type has three [outlined](Function::outlined)
//! functions:
//!
//! - `drop` drops a value in place: its `__del__`, then every box taken off it, then its
//!   fields, then what each box held, through `release`;
//! - `fields` drops each field that owns memory, in order, its boxes empty by then;
//! - `release` drops a value on the heap and everything its boxes reach, in one loop with a
//!   stack of its own on the heap, a *worklist*, of the boxes still to drop.
//!
//! ```text
//! release(first):
//!     link = first
//!     loop:
//!         link.__del__()              # sees its own boxes, as Python's would
//!         boxes = take every box off link
//!         fields(link); free(link)
//!         push every box but the first that is not empty, the last first
//!         link = the first box that is not empty, else pop one, else stop
//! ```
//!
//! An entry of the worklist is the pointer and a tag for its type, one of the types the boxes of
//! the first value's type reach, so one loop drops every type of a chain. The worklist's first 32
//! entries are on the stack; past them it moves to the heap, grows by doubling, and is freed at the
//! end, so a chain or a small tree allocates nothing for it. So any structure of boxes drops in
//! constant stack: a chain whatever fields and types its links go through, and a tree whatever its
//! shape (roadmap 1.9.221, 1.9.254 and 1.9.279). Each value's `__del__` runs before what it holds,
//! children in field order, as the recursive drop orders them: the first child and all below it are
//! dropped next, and the others wait on the worklist, the second on top. The worklist holds at most
//! one entry for each child still waiting, 16 bytes each: none for a chain, the height of a
//! balanced tree, and at most one per value for a tree whose every node waits on a sibling. A
//! `__del__` of a struct held by value on the way, the `Inner` of `Outer.inner`, runs after its
//! boxes are taken off, so it sees `None` there.
//!
//! A structure that nests through a `list` or a `dict`, a tree, still recurses once per level
//! of nesting, which a tree's depth rarely makes deep.

use crate::Unsupported;
use crate::function::Function;
use std::fmt::Write as _;
use types::{Type, TypeKind};

/// A box taken off a value: the pointer it held, null for `None`, and the type it points to.
type Taken<'db> = (String, Type<'db>);

/// The LLVM type of a worklist entry: a box's pointer and its type's tag.
const ENTRY: &str = "{ ptr, i64 }";

/// How many worklist entries a `release` loop holds on the stack before it moves them onto the
/// heap: enough for a balanced tree of 2**32 values, so only a lopsided tree allocates.
const INLINE: u32 = 32;

/// The declaration of the intrinsic that copies the entries of a worklist that grows.
const MEMCPY: &str = "declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)";

/// The stack slots of a `release` loop: the value in hand and its tag, and the worklist, its
/// entries, how many it holds and how many it has room for.
struct Worklist {
    /// The slot of the pointer to the value to drop next, null when none.
    link: String,
    /// The slot of that value's tag, its type's position among the types reached.
    tag: String,
    /// The slot of the pointer to the entries: the [`INLINE`] ones on the stack until a push
    /// finds them full, then a buffer on the heap.
    entries: String,
    /// The slot of the [`INLINE`] entries on the stack.
    inline: String,
    /// The slot of the number of entries waiting.
    length: String,
    /// The slot of the number of entries there is room for.
    capacity: String,
}

impl<'db> Function<'_, '_, 'db> {
    /// Drops the struct of type `ty`, which holds itself, at `address`, in place: calls the
    /// outlined `drop` function of `ty`, writing it, `fields` and `release` on first use.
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
            let taken = function.take_boxes("%value", ty)?;
            let fields = function.chain_fields(ty)?;
            function.line(&format!("call void {fields}(ptr %value)"));
            for (pointer, to) in &taken {
                let present = function.emit(&format!("icmp ne ptr {pointer}, null"));
                let [call, done] = [(); 2].map(|()| function.fresh_block());
                function.line(&format!("br i1 {present}, label %{call}, label %{done}"));
                function.line_label(&call);
                let release = function.release(*to)?;
                function.line(&format!("call void {release}(ptr {pointer})"));
                function.line(&format!("br label %{done}"));
                function.line_label(&done);
            }
            Ok(())
        })?;
        self.line(&format!("call void {drop}(ptr {address})"));
        Ok(())
    }

    /// The symbol of the outlined `fields` function of `ty`, which drops each field of a `ty`
    /// that owns memory, in order.
    fn chain_fields(&mut self, ty: Type<'db>) -> Result<String, Unsupported> {
        self.outlined("fields", ty, "ptr %value", &mut |function| {
            let container = function.types.value(ty)?;
            let mut position = 0;
            while let Ok(field) = function.field(ty, position) {
                if function.owns_memory(field) {
                    let at = function.emit(&format!(
                        "getelementptr inbounds {container}, ptr %value, i32 0, i32 {position}"
                    ));
                    function.drop_value(&at, field)?;
                }
                position += 1;
            }
            Ok(())
        })
    }

    /// The symbol of the outlined `release` function of `ty`, which drops the `ty` on the heap
    /// at its parameter and everything its boxes reach, in one loop with a worklist, as the
    /// module explains.
    fn release(&mut self, ty: Type<'db>) -> Result<String, Unsupported> {
        self.outlined("release", ty, "ptr %value", &mut |function| {
            function.sweep(ty)
        })
    }

    /// The body of `release` for `root`: the loop over the values the boxes reach, a block for
    /// each of their types, chosen by the tag of the value in hand.
    fn sweep(&mut self, root: Type<'db>) -> Result<(), Unsupported> {
        let kinds = self.reached(root);
        let worklist = Worklist {
            link: self.slot("ptr"),
            tag: self.slot("i64"),
            entries: self.slot("ptr"),
            inline: self.slot(&format!("[{INLINE} x {ENTRY}]")),
            length: self.slot("i64"),
            capacity: self.slot("i64"),
        };
        self.line(&format!("store ptr %value, ptr {}", worklist.link));
        self.line(&format!("store i64 0, ptr {}", worklist.tag));
        self.line(&format!(
            "store ptr {}, ptr {}",
            worklist.inline, worklist.entries
        ));
        self.line(&format!("store i64 0, ptr {}", worklist.length));
        self.line(&format!("store i64 {INLINE}, ptr {}", worklist.capacity));
        let [top, next, done] = [(); 3].map(|()| self.fresh_block());
        let bodies: Vec<String> = kinds.iter().map(|_| self.fresh_block()).collect();
        self.line(&format!("br label %{top}"));
        self.line_label(&top);
        let link = self.emit(&format!("load ptr, ptr {}", worklist.link));
        let tag = self.emit(&format!("load i64, ptr {}", worklist.tag));
        let mut cases = String::new();
        for (index, body) in bodies.iter().enumerate().skip(1) {
            let _ = write!(cases, " i64 {index}, label %{body}");
        }
        self.line(&format!(
            "switch i64 {tag}, label %{} [{cases} ]",
            bodies[0]
        ));
        for (ty, body) in kinds.iter().zip(&bodies) {
            self.line_label(body);
            self.release_one(&link, *ty, &kinds, &worklist)?;
            self.line(&format!("br label %{next}"));
        }
        // The value to drop next: the first box of the last value, else one off the worklist.
        self.line_label(&next);
        let following = self.emit(&format!("load ptr, ptr {}", worklist.link));
        let more = self.emit(&format!("icmp ne ptr {following}, null"));
        let pop = self.fresh_block();
        self.line(&format!("br i1 {more}, label %{top}, label %{pop}"));
        self.line_label(&pop);
        let length = self.emit(&format!("load i64, ptr {}", worklist.length));
        let waiting = self.emit(&format!("icmp ne i64 {length}, 0"));
        let take = self.fresh_block();
        self.line(&format!("br i1 {waiting}, label %{take}, label %{done}"));
        self.line_label(&take);
        let last = self.emit(&format!("sub i64 {length}, 1"));
        self.line(&format!("store i64 {last}, ptr {}", worklist.length));
        let entries = self.emit(&format!("load ptr, ptr {}", worklist.entries));
        let entry = self.emit(&format!(
            "getelementptr inbounds {ENTRY}, ptr {entries}, i64 {last}"
        ));
        let pointer = self.emit(&format!("load ptr, ptr {entry}"));
        let tag_at = self.emit(&format!(
            "getelementptr inbounds {ENTRY}, ptr {entry}, i32 0, i32 1"
        ));
        let popped = self.emit(&format!("load i64, ptr {tag_at}"));
        self.line(&format!("store ptr {pointer}, ptr {}", worklist.link));
        self.line(&format!("store i64 {popped}, ptr {}", worklist.tag));
        self.line(&format!("br label %{top}"));
        self.line_label(&done);
        self.free_worklist(&worklist);
        Ok(())
    }

    /// Drops the `ty` at `link` in the loop of [`sweep`](Self::sweep): its `__del__`, its boxes
    /// taken off, its fields and its memory; then sets the link to its first box that is not
    /// empty and pushes the others onto the worklist, the last first, each tagged by its type's
    /// position in `kinds`.
    fn release_one(
        &mut self,
        link: &str,
        ty: Type<'db>,
        kinds: &[Type<'db>],
        list: &Worklist,
    ) -> Result<(), Unsupported> {
        let layout = types::layout(self.types.db, ty, self.types.declared)
            .map_err(|_| self.types.unsupported(ty))?;
        self.destroy(link, ty)?;
        let taken = self.take_boxes(link, ty)?;
        let fields = self.chain_fields(ty)?;
        self.line(&format!("call void {fields}(ptr {link})"));
        self.deallocate(link, &layout.size().to_string(), layout);
        let present: Vec<String> = taken
            .iter()
            .map(|(pointer, _)| self.emit(&format!("icmp ne ptr {pointer}, null")))
            .collect();
        let tag = |to: Type<'db>| kinds.iter().position(|&kind| kind == to).unwrap_or(0);
        // The others wait, the last pushed first, so the second comes off first.
        for index in (1..taken.len()).rev() {
            let earlier = present[..index]
                .iter()
                .cloned()
                .reduce(|left, right| self.emit(&format!("or i1 {left}, {right}")))
                .unwrap_or_else(|| "false".to_owned());
            let both = self.emit(&format!("and i1 {}, {earlier}", present[index]));
            let [push, skip] = [(); 2].map(|()| self.fresh_block());
            self.line(&format!("br i1 {both}, label %{push}, label %{skip}"));
            self.line_label(&push);
            let (pointer, to) = &taken[index];
            self.push_box(list, pointer, tag(*to));
            self.line(&format!("br label %{skip}"));
            self.line_label(&skip);
        }
        let (mut following, mut following_tag) = ("null".to_owned(), "0".to_owned());
        for ((pointer, to), present) in taken.iter().zip(&present).rev() {
            following = self.emit(&format!(
                "select i1 {present}, ptr {pointer}, ptr {following}"
            ));
            following_tag = self.emit(&format!(
                "select i1 {present}, i64 {}, i64 {following_tag}",
                tag(*to)
            ));
        }
        self.line(&format!("store ptr {following}, ptr {}", list.link));
        self.line(&format!("store i64 {following_tag}, ptr {}", list.tag));
        Ok(())
    }

    /// Pushes `pointer`, tagged `tag`, onto the worklist, growing it first when it is full: onto
    /// the heap at twice its size, its entries copied over, the old ones freed unless they were
    /// the [`INLINE`] entries on the stack.
    fn push_box(&mut self, list: &Worklist, pointer: &str, tag: usize) {
        let length = self.emit(&format!("load i64, ptr {}", list.length));
        let capacity = self.emit(&format!("load i64, ptr {}", list.capacity));
        let full = self.emit(&format!("icmp eq i64 {length}, {capacity}"));
        let [grow, store] = [(); 2].map(|()| self.fresh_block());
        self.line(&format!("br i1 {full}, label %{grow}, label %{store}"));
        self.line_label(&grow);
        let grown = self.emit(&format!("shl i64 {capacity}, 1"));
        let location = self.constants.location(self.span);
        self.declare(
            "baryon_rt_allocate_array",
            "declare noalias nonnull ptr @baryon_rt_allocate_array(i64, i64, i64, ptr) nounwind",
        );
        let buffer = self.emit(&format!(
            "call ptr @baryon_rt_allocate_array(i64 {grown}, i64 16, i64 8, ptr {location})"
        ));
        let old = self.emit(&format!("load ptr, ptr {}", list.entries));
        let bytes = self.emit(&format!("shl i64 {length}, 4"));
        self.declare("llvm.memcpy.p0.p0.i64", MEMCPY);
        self.line(&format!(
            "call void @llvm.memcpy.p0.p0.i64(ptr {buffer}, ptr {old}, i64 {bytes}, i1 false)"
        ));
        self.free_heap_entries(list, &old, &capacity);
        self.line(&format!("store ptr {buffer}, ptr {}", list.entries));
        self.line(&format!("store i64 {grown}, ptr {}", list.capacity));
        self.line(&format!("br label %{store}"));
        self.line_label(&store);
        let entries = self.emit(&format!("load ptr, ptr {}", list.entries));
        let entry = self.emit(&format!(
            "getelementptr inbounds {ENTRY}, ptr {entries}, i64 {length}"
        ));
        self.line(&format!("store ptr {pointer}, ptr {entry}"));
        let tag_at = self.emit(&format!(
            "getelementptr inbounds {ENTRY}, ptr {entry}, i32 0, i32 1"
        ));
        self.line(&format!("store i64 {tag}, ptr {tag_at}"));
        let longer = self.emit(&format!("add i64 {length}, 1"));
        self.line(&format!("store i64 {longer}, ptr {}", list.length));
    }

    /// Frees the worklist's entries, if a push moved them onto the heap.
    fn free_worklist(&mut self, list: &Worklist) {
        let entries = self.emit(&format!("load ptr, ptr {}", list.entries));
        let capacity = self.emit(&format!("load i64, ptr {}", list.capacity));
        self.free_heap_entries(list, &entries, &capacity);
    }

    /// Frees the `capacity` worklist entries at `entries`, aligned to 8 bytes as [`ENTRY`] is,
    /// unless they are the [`INLINE`] entries on the stack.
    fn free_heap_entries(&mut self, list: &Worklist, entries: &str, capacity: &str) {
        let heap = self.emit(&format!("icmp ne ptr {entries}, {}", list.inline));
        let [free, done] = [(); 2].map(|()| self.fresh_block());
        self.line(&format!("br i1 {heap}, label %{free}, label %{done}"));
        self.line_label(&free);
        let bytes = self.emit(&format!("shl i64 {capacity}, 4"));
        self.declare(
            "baryon_rt_deallocate",
            "declare void @baryon_rt_deallocate(ptr, i64, i64) nounwind",
        );
        self.line(&format!(
            "call void @baryon_rt_deallocate(ptr {entries}, i64 {bytes}, i64 8)"
        ));
        self.line(&format!("br label %{done}"));
        self.line_label(&done);
    }

    /// The types of the values the boxes of a `root` reach, through boxes of each of them in
    /// turn: `root` first, so its tag is 0, then each in the order first met.
    fn reached(&self, root: Type<'db>) -> Vec<Type<'db>> {
        let mut kinds = vec![root];
        let mut at = 0;
        while let Some(&ty) = kinds.get(at) {
            for (_, to) in self.boxes(ty) {
                if !kinds.contains(&to) {
                    kinds.push(to);
                }
            }
            at += 1;
        }
        kinds
    }

    /// Takes every box off the value of `ty` at `address`, in field order: returns each one's
    /// pointer and type, and leaves null, `None`, in its place.
    fn take_boxes(&mut self, address: &str, ty: Type<'db>) -> Result<Vec<Taken<'db>>, Unsupported> {
        let container = self.types.value(ty)?;
        let mut taken = Vec::new();
        for (path, to) in self.boxes(ty) {
            let mut indices = String::new();
            for position in &path {
                let _ = write!(indices, ", i32 {position}");
            }
            let at = self.emit(&format!(
                "getelementptr inbounds {container}, ptr {address}, i32 0{indices}"
            ));
            let pointer = self.emit(&format!("load ptr, ptr {at}"));
            self.line(&format!("store ptr null, ptr {at}"));
            taken.push((pointer, to));
        }
        Ok(taken)
    }

    /// Every box in a value of `ty`, reached through its fields and tuple items without passing
    /// another box: each one's path of field positions and the type in it.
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
}
