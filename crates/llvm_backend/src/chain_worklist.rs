//! The worklist of a loop that follows links: a `release` loop of the `chains` module, or a copy
//! of the `copies::links` module. It holds the values, and the states in them, that wait while
//! the loop works on the chain below a link. Its first [`INLINE`] entries are on
//! the stack; a push that finds them full moves them onto the heap at twice the room.

use crate::function::Function;

/// The LLVM type of a worklist entry: a value's pointer and the state to go on from.
const ENTRY: &str = "{ ptr, i64 }";

/// How many worklist entries a `release` loop holds on the stack before it moves them onto the
/// heap: enough for a balanced tree of 16 values. A larger tree allocates once or a few times,
/// which costs nothing measurable beside freeing its values; 32 entries, 512 bytes, cost a
/// debug build two thirds of the depth a `__del__` that clears its own link reaches (roadmap
/// 1.9.308).
const INLINE: u32 = 4;

/// The declaration of the intrinsic that copies the entries of a worklist that grows.
const MEMCPY: &str = "declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)";

/// The stack slots of a `release` loop: the value in hand and the state to go on from, and the
/// worklist, its entries, how many it holds and how many it has room for.
pub(crate) struct Worklist {
    /// The slot of the pointer to the value in hand.
    pub(crate) link: String,
    /// The slot of the state to go on from in that value.
    pub(crate) state: String,
    /// The slot of the pointer to the entries: the [`INLINE`] ones on the stack until a push
    /// finds them full, then a buffer on the heap.
    pub(crate) entries: String,
    /// The slot of the [`INLINE`] entries on the stack.
    pub(crate) inline: String,
    /// The slot of the number of entries waiting.
    pub(crate) length: String,
    /// The slot of the number of entries there is room for.
    pub(crate) capacity: String,
}

impl Function<'_, '_, '_> {
    /// The slots of a new, empty worklist. The caller sets the value in hand and its state.
    pub(crate) fn worklist(&mut self) -> Worklist {
        let list = Worklist {
            link: self.slot("ptr"),
            state: self.slot("i64"),
            entries: self.slot("ptr"),
            inline: self.slot(&format!("[{INLINE} x {ENTRY}]")),
            length: self.slot("i64"),
            capacity: self.slot("i64"),
        };
        self.line(&format!("store ptr {}, ptr {}", list.inline, list.entries));
        self.line(&format!("store i64 0, ptr {}", list.length));
        self.line(&format!("store i64 {INLINE}, ptr {}", list.capacity));
        list
    }

    /// Takes the last entry off the worklist as the value and the state in hand and goes to
    /// `top`, or goes to `done` when no entry waits.
    pub(crate) fn take_next(&mut self, list: &Worklist, top: &str, done: &str) {
        let length = self.emit(&format!("load i64, ptr {}", list.length));
        let waiting = self.emit(&format!("icmp ne i64 {length}, 0"));
        let take = self.fresh_block();
        self.line(&format!("br i1 {waiting}, label %{take}, label %{done}"));
        self.line_label(&take);
        let remaining = self.emit(&format!("sub i64 {length}, 1"));
        self.line(&format!("store i64 {remaining}, ptr {}", list.length));
        let entries = self.emit(&format!("load ptr, ptr {}", list.entries));
        let entry = self.emit(&format!(
            "getelementptr inbounds {ENTRY}, ptr {entries}, i64 {remaining}"
        ));
        let pointer = self.emit(&format!("load ptr, ptr {entry}"));
        let state_at = self.emit(&format!(
            "getelementptr inbounds {ENTRY}, ptr {entry}, i32 0, i32 1"
        ));
        let popped = self.emit(&format!("load i64, ptr {state_at}"));
        self.line(&format!("store ptr {pointer}, ptr {}", list.link));
        self.line(&format!("store i64 {popped}, ptr {}", list.state));
        self.line(&format!("br label %{top}"));
    }

    /// Pushes `pointer`, with the loop's `state` for it, onto the worklist, growing it first
    /// when it is full: onto
    /// the heap at twice its size, its entries copied over, the old ones freed unless they were
    /// the [`INLINE`] entries on the stack.
    pub(crate) fn push_box(&mut self, list: &Worklist, pointer: &str, state: &str) {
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
        self.line(&format!("store i64 {state}, ptr {tag_at}"));
        let longer = self.emit(&format!("add i64 {length}, 1"));
        self.line(&format!("store i64 {longer}, ptr {}", list.length));
    }

    /// Frees the worklist's entries, if a push moved them onto the heap.
    pub(crate) fn free_worklist(&mut self, list: &Worklist) {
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
}
