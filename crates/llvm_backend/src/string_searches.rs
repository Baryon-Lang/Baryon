//! The methods of `str` that look for one text inside another (roadmap 1.7.91): `split` and
//! `rsplit` with a limit, `partition` and `rpartition`, `removeprefix` and `removesuffix`, `find`
//! and `rfind` between two positions, `replace` with a count, and `index` and `rindex`, which can
//! fail. The [`string_methods`](crate::string_methods) module makes the calls of all but the
//! last two.

use crate::Unsupported;
use crate::function::{Function, block_label};
use crate::panic::Failure;
use crate::string_methods::{Returns, shape};
use crate::string_words::RuntimeCall;
use mir::{Argument, BlockId, ErrorEdge, Place, TextMethod};

impl<'db> Function<'_, '_, 'db> {
    /// The call of the runtime function for `method`, one of this module's that cannot fail,
    /// with `arguments`.
    pub(crate) fn text_search(
        &mut self,
        method: TextMethod,
        arguments: &[Argument<'db>],
    ) -> Result<RuntimeCall, Unsupported> {
        let shape = |count| shape(method, arguments, count);
        let from_end = match method {
            TextMethod::SplitEndAtMost
            | TextMethod::SplitEndWhitespaceAtMost
            | TextMethod::PartitionEnd
            | TextMethod::RemoveSuffix
            | TextMethod::FindLast => "i1 zeroext true".to_owned(),
            _ => "i1 zeroext false".to_owned(),
        };
        Ok(match method {
            TextMethod::SplitAtMost | TextMethod::SplitEndAtMost => {
                shape(3)?;
                let text = self.text_value(&arguments[0])?;
                let separator = self.separator(&arguments[1])?;
                let limit = self.position(&arguments[2])?;
                let values = vec![text, separator, limit, from_end];
                ("baryon_rt_str_split_at_most", Returns::List, values)
            }
            TextMethod::SplitWhitespaceAtMost | TextMethod::SplitEndWhitespaceAtMost => {
                shape(2)?;
                let text = self.text_value(&arguments[0])?;
                let limit = self.position(&arguments[1])?;
                let symbol = "baryon_rt_str_split_whitespace_at_most";
                (symbol, Returns::List, vec![text, limit, from_end])
            }
            TextMethod::Partition | TextMethod::PartitionEnd => {
                shape(2)?;
                let text = self.text_value(&arguments[0])?;
                let separator = self.separator(&arguments[1])?;
                let values = vec![text, separator, from_end];
                ("baryon_rt_str_partition", Returns::List, values)
            }
            TextMethod::RemovePrefix | TextMethod::RemoveSuffix => {
                shape(2)?;
                let mut values = self.text_values(arguments)?;
                values.push(from_end);
                ("baryon_rt_str_remove_affix", Returns::Text, values)
            }
            TextMethod::FindWithin | TextMethod::FindLast => {
                shape(4)?;
                let mut values = self.search(arguments)?;
                values.push(from_end);
                ("baryon_rt_str_find_within", Returns::Integer, values)
            }
            TextMethod::ReplaceAtMost => {
                shape(4)?;
                let mut values = self.text_values(&arguments[..3])?;
                values.push(self.position(&arguments[3])?);
                ("baryon_rt_str_replace_at_most", Returns::Text, values)
            }
            _ => return Err(Unsupported::new(method.name())),
        })
    }

    /// Writes `destination = text.index(needle, start, end)`, or `rindex`, and goes to `target`,
    /// or to the error edge's block with the `ValueError` in its local when the needle is not
    /// there, as [`parse_number`](Self::parse_number) does for text that is no number.
    pub(crate) fn text_index(
        &mut self,
        method: TextMethod,
        arguments: &[Argument<'db>],
        destination: &Place,
        target: BlockId,
        error: Option<&ErrorEdge>,
    ) -> Result<(), Unsupported> {
        let name = method.name();
        let edge = error.ok_or_else(|| Unsupported::new(format!("`{name}` with no error edge")))?;
        shape(method, arguments, 4)?;
        let values = self.search(arguments)?.join(", ");
        let last = method == TextMethod::IndexLast;
        let (out, _) = self.place(destination)?;
        let (raised, _) = self.place(&edge.error.into())?;
        let symbol = "baryon_rt_str_index";
        self.declare(
            symbol,
            &format!(
                "declare zeroext i1 @{symbol}(ptr, i64, ptr, i64, i64, i64, i1, ptr, ptr) nounwind"
            ),
        );
        let failed = self.emit(&format!(
            "call zeroext i1 @{symbol}({values}, i1 zeroext {last}, ptr {out}, ptr {raised})"
        ));
        self.line(&format!(
            "br i1 {failed}, label %{}, label %{}",
            block_label(edge.target),
            block_label(target)
        ));
        Ok(())
    }

    /// The LLVM arguments of a search: the text, the needle, and the two positions between which
    /// it is looked for.
    fn search(&mut self, arguments: &[Argument<'db>]) -> Result<Vec<String>, Unsupported> {
        let mut values = self.text_values(&arguments[..2])?;
        for bound in &arguments[2..] {
            values.push(self.position(bound)?);
        }
        Ok(values)
    }

    /// The LLVM arguments of the separator that `argument` passes, after the check that it is not
    /// empty, for which Python raises `ValueError`.
    pub(crate) fn separator(&mut self, argument: &Argument<'db>) -> Result<String, Unsupported> {
        let (bytes, length) = self.text_argument(argument)?;
        let filled = self.emit(&format!("icmp ne i64 {length}, 0"));
        self.check(&filled, &Failure::Message("empty separator".to_owned()));
        Ok(format!("ptr {bytes}, i64 {length}"))
    }
}
