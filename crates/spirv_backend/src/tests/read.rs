//! Reading a SPIR-V module back, one instruction at a time, and the rules every module keeps.

use crate::opcode::Opcode;
use std::collections::HashSet;

/// How many words come before a module's first instruction.
const HEADER: usize = 5;

/// A module's instructions, each its opcode's number and its operands.
pub(super) struct Read(
    /// The instructions, in order.
    Vec<(u16, Vec<u32>)>,
);

impl Read {
    /// Reads `words`, and checks what holds for every module: the instructions fill it exactly,
    /// every id is below the bound the header states, no label is there twice, and each block
    /// that starts with a label ends with one jump, return or `unreachable`.
    pub(super) fn new(words: &[u32]) -> Self {
        assert_eq!(words[0], 0x0723_0203);
        let mut instructions = Vec::new();
        let mut at = HEADER;
        while at < words.len() {
            let length = (words[at] >> 16) as usize;
            assert!(length > 0 && at + length <= words.len(), "at word {at}");
            let opcode = u16::try_from(words[at] & 0xffff).unwrap();
            instructions.push((opcode, words[at + 1..at + length].to_vec()));
            at += length;
        }
        let read = Self(instructions);
        let labels: Vec<u32> = read.all(Opcode::Label).map(|label| label[0]).collect();
        assert!(labels.iter().all(|&label| label < words[3]));
        assert_eq!(labels.iter().collect::<HashSet<_>>().len(), labels.len());
        let ends = [
            Opcode::Branch,
            Opcode::BranchConditional,
            Opcode::Return,
            Opcode::ReturnValue,
            Opcode::Unreachable,
        ];
        let ended: usize = ends.into_iter().map(|opcode| read.count(opcode)).sum();
        assert_eq!(ended, labels.len());
        read
    }

    /// The operands of every instruction `opcode`, in order.
    pub(super) fn all(&self, opcode: Opcode) -> impl Iterator<Item = &[u32]> {
        self.0
            .iter()
            .filter(move |(number, _)| *number == opcode as u16)
            .map(|(_, operands)| operands.as_slice())
    }

    /// How many instructions `opcode` there are.
    pub(super) fn count(&self, opcode: Opcode) -> usize {
        self.all(opcode).count()
    }

    /// The names of the entry points.
    pub(super) fn entries(&self) -> Vec<String> {
        self.all(Opcode::EntryPoint)
            .map(|operands| {
                operands[2..]
                    .iter()
                    .flat_map(|word| word.to_le_bytes())
                    .take_while(|&byte| byte != 0)
                    .map(char::from)
                    .collect()
            })
            .collect()
    }
}
