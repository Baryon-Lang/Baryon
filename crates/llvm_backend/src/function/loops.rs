//! What the backend tells LLVM about a function's loops, as metadata on their jumps back and on
//! their loads and stores.

use super::Function;
use mir::{BlockId, Place};
use std::collections::BTreeMap;

impl Function<'_, '_, '_> {
    /// Writes the loop metadata of the loops that have a request for LLVM: to vectorize a `simd`
    /// loop, to run a loop eight iterations to a step (the `eight_lanes` module), or to trust that
    /// its iterations are independent. LLVM reads it
    /// on a back edge, a jump to the loop's first block. `headers` holds the block each jump to an
    /// earlier block goes to, and `ends`, at the same index, where that jump's line ends in the
    /// text. Each loop has one node, whatever the number of its back edges.
    pub(super) fn mark_loops(&mut self, headers: &[BlockId], ends: &[usize]) {
        let mut nodes: BTreeMap<BlockId, String> = BTreeMap::new();
        for &header in headers {
            let simd = self.body.vectorized.contains(&header);
            let eight = self.lanes.wanted.contains(&header);
            let group = self.independent.groups.get(&header);
            if simd || eight || group.is_some() {
                nodes.entry(header).or_insert_with(|| {
                    self.constants
                        .loop_node(simd, eight, group.map(String::as_str))
                });
            }
        }
        for (header, &end) in headers.iter().zip(ends).rev() {
            if let Some(node) = nodes.get(header) {
                self.code.insert_str(end, &format!(", !llvm.loop {node}"));
            }
        }
    }

    /// What to write after the load or store of the element `place` in the block being written:
    /// the access group of its loop, when that is an independent one (the `independent` module).
    pub(super) fn group(&mut self, place: &Place) -> String {
        let Some(header) = self.independent.header(self.block, place) else {
            return String::new();
        };
        let node = (self.independent.groups)
            .entry(header)
            .or_insert_with(|| self.constants.access_group());
        format!(", !llvm.access.group {node}")
    }

    /// Keeps LLVM from moving an element that the block being written reads for a call behind the
    /// test it ends in, which eight iterations share, to where that call is (the `tested_memory`
    /// module).
    pub(super) fn keep_early_reads(&mut self) {
        if self.lanes.reads_early(self.block) {
            self.declare("llvm.sideeffect", "declare void @llvm.sideeffect()");
            self.line("call void @llvm.sideeffect()");
        }
    }
}
