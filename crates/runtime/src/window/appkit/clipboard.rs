//! The clipboard, which a Mac keeps itself and calls the general pasteboard (roadmap 4.8.99).
//!
//! What is copied stays there after the program ends. The system answers at once, or waits for a
//! program that has promised its data and not made it yet, for as long as the system allows.

#![allow(unsafe_code, reason = "calls AppKit")]

use super::super::{Content, MOST_BYTES, NoPaste};
use super::Window;
use super::library::{Calls, Handle, send};

/// The system's name for `content`.
fn name(content: Content) -> &'static str {
    match content {
        Content::Text => "public.utf8-plain-text",
        Content::Png => "public.png",
        Content::Files => "public.file-url",
    }
}

/// The clipboard.
fn pasteboard(calls: &Calls) -> Handle {
    send!(calls, calls.class(c"NSPasteboard"), c"generalPasteboard"; Handle)
}

impl Window {
    /// Puts `bytes` on the clipboard, in place of what was there, and gives whether the system
    /// took them.
    #[allow(
        clippy::needless_pass_by_value,
        reason = "on Linux the window keeps the bytes"
    )]
    pub(crate) fn copy(&mut self, content: Content, bytes: Vec<u8>) -> bool {
        let calls = &self.calls;
        calls.pooled(|| {
            let data = send!(
                calls, calls.class(c"NSData"), c"dataWithBytes:length:",
                bytes.as_ptr() => *const u8, bytes.len() => usize; Handle
            );
            let board = pasteboard(calls);
            send!(calls, board, c"clearContents"; isize);
            send!(
                calls, board, c"setData:forType:",
                data => Handle, calls.text(name(content)) => Handle; bool
            )
        })
    }

    /// `None`: a Mac keeps what a window copied itself.
    #[allow(
        clippy::unused_self,
        reason = "on Linux the window that copied has the bytes"
    )]
    pub(crate) fn copied(&self, _content: Content) -> Option<Result<Vec<u8>, NoPaste>> {
        None
    }

    /// What the clipboard holds as `content`.
    ///
    /// # Errors
    ///
    /// A [`NoPaste`] when there is nothing of that kind or it is too large.
    pub(crate) fn paste(&mut self, content: Content) -> Result<Vec<u8>, NoPaste> {
        let calls = &self.calls;
        calls.pooled(|| {
            let data = send!(
                calls, pasteboard(calls), c"dataForType:",
                calls.text(name(content)) => Handle; Handle
            );
            if data.is_null() {
                return Err(NoPaste::Nothing);
            }
            let length = send!(calls, data, c"length"; usize);
            let bytes = send!(calls, data, c"bytes"; *const u8);
            if length == 0 || bytes.is_null() {
                return Ok(Vec::new());
            }
            if length > MOST_BYTES {
                return Err(NoPaste::TooLarge);
            }
            // SAFETY: the object holds `length` bytes there until the pool ends.
            Ok(unsafe { std::slice::from_raw_parts(bytes, length) }.to_vec())
        })
    }
}
