//! The drop of a struct that holds itself (decision 0076), written so a long chain of links does
//! not use one stack frame per link.
//!
//! A struct that holds itself holds a *link*, a boxed `T | None` that points to the next value
//! on the heap or is null: in a field of its own, as the `next` of a linked list or the `left`
//! and `right` of a tree, or inside what it holds by value, a struct, a tuple, a union or a
//! `T | None`, as in `Outer.inner: Inner` with `Inner.next: Outer | None`. The link may hold
//! another type, so two structs may hold each other, `A.b: B | None` and `B.a: A | None`.
//! Dropping what a link holds by calling the drop again would take one stack frame per link and
//! overflow the stack on a chain of a few hundred thousand links. So each type has one
//! [outlined](Function::outlined) function, `release`, that drops a value and everything its
//! links reach in one loop, with a stack of its own on the heap, a *worklist*.
//!
//! The loop runs the [steps](crate::chain_steps) of each value in Python's order: its `__del__`,
//! then its fields in declared order, each link's whole chain where the link is declared, a
//! struct held by value with its own `__del__` before its fields. Where the loop is in a value
//! is a *state*: the start of a value of one of the types the links reach, in place or on the
//! heap, or the step after a link. A link with steps after it pushes the value and the state
//! after the link onto the worklist before the loop follows it, and the loop comes back to that
//! state when the chain below the link is dropped:
//!
//! ```text
//! release(value, state):
//!     loop:
//!         run the steps of value from state:
//!             at a link that holds a child:
//!                 if steps follow it: push (value, the state after the link)
//!                 value, state = child, the start of the child's type; continue loop
//!         free value, unless it is the one dropped in place
//!         value, state = pop one, else stop
//! ```
//!
//! Two cases need no entry for the value. A link that is its value's last step frees the value
//! and follows the link, as a quiet field after a link is dropped before it: so a chain drops
//! with an empty worklist. When only links follow a link, the links after it that hold a child
//! are pushed, the last first, the value is freed, and the loop follows the first: so a binary
//! tree waits with one entry per right child, as many as its height when it is balanced. The
//! worklist's first 32 entries are on the stack; past them it moves to the heap, grows by
//! doubling, and is freed at the end, so a chain or a small tree allocates nothing for it. So
//! any structure of links drops in constant stack, whatever fields, types and shape it has
//! (roadmap 1.9.221, 1.9.254, 1.9.279 and 1.9.282), with each `__del__` where Python runs it
//! (roadmap 1.9.281 and 1.9.283).
//!
//! A structure that nests through a `list` or a `dict`, a tree, still recurses once per level
//! of nesting, which a tree's depth rarely makes deep.

use crate::Unsupported;
use crate::chain_steps::{Guard, Hop, Step};
use crate::function::Function;
use std::fmt::Write as _;
use types::Type;

/// The LLVM type of a worklist entry: a value's pointer and the state to go on from.
const ENTRY: &str = "{ ptr, i64 }";

/// How many worklist entries a `release` loop holds on the stack before it moves them onto the
/// heap: enough for a balanced tree of 2**32 values, so only a lopsided tree allocates.
const INLINE: u32 = 32;

/// The declaration of the intrinsic that copies the entries of a worklist that grows.
const MEMCPY: &str = "declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)";

/// The state of a `release` loop at the start of its first value, dropped in place: its memory
/// is not freed.
const IN_PLACE: u32 = 1;

/// The stack slots of a `release` loop: the value in hand and the state to go on from, and the
/// worklist, its entries, how many it holds and how many it has room for.
struct Worklist {
    /// The slot of the pointer to the value in hand.
    link: String,
    /// The slot of the state to go on from in that value.
    state: String,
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

/// What a `release` loop knows while it writes the steps of its types.
struct Sweep<'db> {
    /// The slots of the loop.
    list: Worklist,
    /// The types the links of the first value reach, that type first.
    kinds: Vec<Type<'db>>,
    /// The block at the top of the loop, which goes to the state in hand.
    top: String,
    /// The states after a link, each with its block.
    resumes: Vec<(u32, String)>,
}

impl Sweep<'_> {
    /// The state at the start of a value on the heap of the type at `index` of the kinds: 0 for
    /// the first, then past [`IN_PLACE`].
    fn start(index: usize) -> u32 {
        if index == 0 {
            0
        } else {
            u32::try_from(index).map_or(u32::MAX, |index| index + IN_PLACE)
        }
    }
}

impl<'db> Function<'_, '_, 'db> {
    /// Drops the struct of type `ty`, which holds itself, at `address`, in place: calls the
    /// outlined `release` function of `ty`, writing it on first use.
    ///
    /// # Errors
    ///
    /// Fails when a field's drop needs what the backend does not build.
    pub(crate) fn drop_holding_itself(
        &mut self,
        address: &str,
        ty: Type<'db>,
    ) -> Result<(), Unsupported> {
        let release = self.outlined("release", ty, "ptr %value, i64 %state", &mut |function| {
            function.sweep(ty)
        })?;
        self.line(&format!(
            "call void {release}(ptr {address}, i64 {IN_PLACE})"
        ));
        Ok(())
    }

    /// The body of `release` for `root`: the steps of each type the links reach, then the top
    /// of the loop, which goes to the state in hand, and the block that pops the next entry.
    fn sweep(&mut self, root: Type<'db>) -> Result<(), Unsupported> {
        let list = Worklist {
            link: self.slot("ptr"),
            state: self.slot("i64"),
            entries: self.slot("ptr"),
            inline: self.slot(&format!("[{INLINE} x {ENTRY}]")),
            length: self.slot("i64"),
            capacity: self.slot("i64"),
        };
        self.line(&format!("store ptr %value, ptr {}", list.link));
        self.line(&format!("store i64 %state, ptr {}", list.state));
        self.line(&format!("store ptr {}, ptr {}", list.inline, list.entries));
        self.line(&format!("store i64 0, ptr {}", list.length));
        self.line(&format!("store i64 {INLINE}, ptr {}", list.capacity));
        let [top, next, done] = [(); 3].map(|()| self.fresh_block());
        self.line(&format!("br label %{top}"));
        let kinds = self.reached(root);
        let mut sweep = Sweep {
            list,
            kinds: kinds.clone(),
            top: top.clone(),
            resumes: Vec::new(),
        };
        // The first type twice, on the heap and in place, then the others on the heap.
        let mut starts = Vec::new();
        let variants = [(0, true), (0, false)]
            .into_iter()
            .chain((1..kinds.len()).map(|i| (i, true)));
        for (index, heap) in variants {
            let block = self.fresh_block();
            self.line_label(&block);
            let state = if heap { Sweep::start(index) } else { IN_PLACE };
            starts.push((state, block));
            let steps = self.chain_steps(kinds[index]);
            self.run_steps(&steps, &mut sweep, true, heap.then_some(kinds[index]))?;
            if heap {
                self.free_link(&sweep.list, kinds[index])?;
            }
            self.line(&format!("br label %{next}"));
        }
        self.line_label(&top);
        let state = self.emit(&format!("load i64, ptr {}", sweep.list.state));
        let mut cases = String::new();
        for (state, block) in starts.iter().skip(1).chain(&sweep.resumes) {
            let _ = write!(cases, " i64 {state}, label %{block}");
        }
        self.line(&format!(
            "switch i64 {state}, label %{} [{cases} ]",
            starts[0].1
        ));
        // The next value: one off the worklist, else the end.
        self.line_label(&next);
        let list = &sweep.list;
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
        self.line_label(&done);
        self.free_worklist(&sweep.list);
        Ok(())
    }

    /// Writes `steps` of the value in hand. `closing` says no step follows them in the value;
    /// `heap` is the value's type when it is on the heap, to be freed, and `None` in place.
    fn run_steps(
        &mut self,
        steps: &[Step<'db>],
        sweep: &mut Sweep<'db>,
        closing: bool,
        heap: Option<Type<'db>>,
    ) -> Result<(), Unsupported> {
        for (index, step) in steps.iter().enumerate() {
            let rest = &steps[index + 1..];
            let last = closing && rest.is_empty();
            match step {
                Step::Destroy(path, ty) => {
                    let at = self.part(&sweep.list, path)?;
                    self.destroy(&at, *ty)?;
                }
                Step::Drop(path, ty) => {
                    let at = self.part(&sweep.list, path)?;
                    self.drop_value(&at, *ty)?;
                }
                Step::Guarded(guard, inside) => {
                    let holds = self.guard(&sweep.list, guard)?;
                    let [run, after] = [(); 2].map(|()| self.fresh_block());
                    self.line(&format!("br i1 {holds}, label %{run}, label %{after}"));
                    self.line_label(&run);
                    self.run_steps(inside, sweep, last, heap)?;
                    self.line(&format!("br label %{after}"));
                    self.line_label(&after);
                }
                Step::Link(path, to) => {
                    let at = self.part(&sweep.list, path)?;
                    let child = self.emit(&format!("load ptr, ptr {at}"));
                    let present = self.emit(&format!("icmp ne ptr {child}, null"));
                    let [follow, after] = [(); 2].map(|()| self.fresh_block());
                    self.line(&format!("br i1 {present}, label %{follow}, label %{after}"));
                    self.line_label(&follow);
                    let links_only = rest.iter().all(|step| matches!(step, Step::Link(..)));
                    if last || (closing && links_only) {
                        // Nothing but links follows: push those that hold a child, free the
                        // value and follow this one.
                        for later in rest.iter().rev() {
                            let Step::Link(path, to) = later else {
                                continue;
                            };
                            self.push_child(sweep, path, *to)?;
                        }
                        if let Some(ty) = heap {
                            self.free_link(&sweep.list, ty)?;
                        }
                    } else {
                        let state = Sweep::start(sweep.kinds.len())
                            + u32::try_from(sweep.resumes.len()).unwrap_or(u32::MAX);
                        let value = self.emit(&format!("load ptr, ptr {}", sweep.list.link));
                        self.push_box(&sweep.list, &value, &state.to_string());
                        sweep.resumes.push((state, after.clone()));
                    }
                    let start = Sweep::start(
                        sweep
                            .kinds
                            .iter()
                            .position(|&kind| kind == *to)
                            .unwrap_or(0),
                    );
                    self.line(&format!("store ptr {child}, ptr {}", sweep.list.link));
                    self.line(&format!("store i64 {start}, ptr {}", sweep.list.state));
                    self.line(&format!("br label %{}", sweep.top));
                    self.line_label(&after);
                }
            }
        }
        Ok(())
    }

    /// Pushes the child of the link at `path` of the value in hand, a `to`, if it holds one.
    fn push_child(
        &mut self,
        sweep: &Sweep<'db>,
        path: &[Hop<'db>],
        to: Type<'db>,
    ) -> Result<(), Unsupported> {
        let at = self.part(&sweep.list, path)?;
        let child = self.emit(&format!("load ptr, ptr {at}"));
        let present = self.emit(&format!("icmp ne ptr {child}, null"));
        let [push, skip] = [(); 2].map(|()| self.fresh_block());
        self.line(&format!("br i1 {present}, label %{push}, label %{skip}"));
        self.line_label(&push);
        let start = Sweep::start(sweep.kinds.iter().position(|&kind| kind == to).unwrap_or(0));
        self.push_box(&sweep.list, &child, &start.to_string());
        self.line(&format!("br label %{skip}"));
        self.line_label(&skip);
        Ok(())
    }

    /// The address of the part of the value in hand at `path`.
    fn part(&mut self, list: &Worklist, path: &[Hop<'db>]) -> Result<String, Unsupported> {
        let mut at = self.emit(&format!("load ptr, ptr {}", list.link));
        for hop in path {
            let (container, index) = match *hop {
                Hop::Field(ty, position) => (self.types.value(ty)?, position),
                Hop::Payload(ty) => (self.types.union(ty)?, 1),
                Hop::Inside(ty) => (self.types.value(ty)?, 0),
            };
            at = self.emit(&format!(
                "getelementptr inbounds {container}, ptr {at}, i32 0, i32 {index}"
            ));
        }
        Ok(at)
    }

    /// Whether `guard` holds for the value in hand.
    fn guard(&mut self, list: &Worklist, guard: &Guard<'db>) -> Result<String, Unsupported> {
        Ok(match guard {
            Guard::Member(path, ty, position) => {
                let at = self.part(list, path)?;
                let (union, bits) = (self.types.union(*ty)?, self.types.tag_bits(*ty)?);
                let tag = self.emit(&format!(
                    "getelementptr inbounds {union}, ptr {at}, i32 0, i32 0"
                ));
                let tag = self.emit(&format!("load i{bits}, ptr {tag}"));
                self.emit(&format!("icmp eq i{bits} {tag}, {position}"))
            }
            Guard::Present(path, ty) => {
                let at = self.part(list, path)?;
                let container = self.types.value(*ty)?;
                let flag = self.emit(&format!(
                    "getelementptr inbounds {container}, ptr {at}, i32 0, i32 1"
                ));
                self.emit(&format!("load i1, ptr {flag}"))
            }
        })
    }

    /// Frees the memory of the value in hand, a `ty` on the heap.
    fn free_link(&mut self, list: &Worklist, ty: Type<'db>) -> Result<(), Unsupported> {
        let layout = types::layout(self.types.db, ty, self.types.declared)
            .map_err(|_| self.types.unsupported(ty))?;
        let value = self.emit(&format!("load ptr, ptr {}", list.link));
        self.deallocate(&value, &layout.size().to_string(), layout);
        Ok(())
    }

    /// Pushes `pointer`, with the loop's `state` for it, onto the worklist, growing it first when it is full: onto
    /// the heap at twice its size, its entries copied over, the old ones freed unless they were
    /// the [`INLINE`] entries on the stack.
    fn push_box(&mut self, list: &Worklist, pointer: &str, state: &str) {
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

    /// The types of the values the links of a `root` reach, through links of each of them in
    /// turn: `root` first, then each in the order first met.
    fn reached(&self, root: Type<'db>) -> Vec<Type<'db>> {
        /// Adds the types the links among `steps` hold to `kinds`.
        fn linked<'db>(steps: &[Step<'db>], kinds: &mut Vec<Type<'db>>) {
            for step in steps {
                match step {
                    Step::Link(_, to) if !kinds.contains(to) => kinds.push(*to),
                    Step::Guarded(_, inside) => linked(inside, kinds),
                    _ => {}
                }
            }
        }
        let mut kinds = vec![root];
        let mut at = 0;
        while let Some(&ty) = kinds.get(at) {
            linked(&self.chain_steps(ty), &mut kinds);
            at += 1;
        }
        kinds
    }
}
