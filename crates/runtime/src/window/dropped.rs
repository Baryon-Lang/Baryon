//! Files that a person drops on a window (roadmap 4.6.6.4).
//!
//! Both systems give a drop as addresses such as `file:///home/ada/M%2031.fits`: X11 as a list of
//! the kind `text/uri-list`, RFC 2483, and a Mac as one object each, which `appkit` writes into
//! such a list. Another program made them, so they are only read as text, and what is no plain
//! path to a file of this machine is left out. Whether there is such a file is for the program to
//! find out.

use std::collections::VecDeque;

/// The most bytes that a list of files may have, some ten thousand paths: 1 MB.
pub(super) const MOST_LIST: usize = 1_000_000;

/// How many drops wait for a program that does not take them. One more, and the oldest is
/// forgotten.
const MOST_WAITING: usize = 16;

/// The drops that the program has not taken yet.
#[derive(Default)]
pub(super) struct Dropped {
    /// The paths of each, as [`paths`] gives them.
    waiting: VecDeque<Vec<u8>>,
}

impl Dropped {
    /// Keeps the files of `list`, and gives whether there are any.
    pub(super) fn keep(&mut self, list: &[u8]) -> bool {
        let found = paths(list);
        if found.is_empty() {
            return false;
        }
        if self.waiting.len() == MOST_WAITING {
            self.waiting.pop_front();
        }
        self.waiting.push_back(found);
        true
    }

    /// Hands over the oldest drop.
    pub(super) fn take(&mut self) -> Option<Vec<u8>> {
        self.waiting.pop_front()
    }
}

/// The paths of the files in `list`, one address a line, each path followed by a zero byte, which
/// no path has in it. Comments, addresses of other machines and of other kinds, and paths that
/// are not UTF-8 are left out.
fn paths(list: &[u8]) -> Vec<u8> {
    let mut found = Vec::new();
    for line in list.split(|&byte| byte == b'\n' || byte == b'\r') {
        if let Some(path) = path(line) {
            found.extend(path);
            found.push(0);
        }
    }
    found
}

/// The path that `address` names on this machine.
fn path(address: &[u8]) -> Option<Vec<u8>> {
    let (scheme, rest) = address.split_at_checked(5)?;
    if !scheme.eq_ignore_ascii_case(b"file:") {
        return None;
    }
    // `file:///path`, `file://machine/path`, or `file:/path` as some older programs write it.
    let path = match rest.strip_prefix(b"//") {
        Some(rest) => {
            let (machine, path) = rest.split_at(rest.iter().position(|&byte| byte == b'/')?);
            if !(machine.is_empty() || machine.eq_ignore_ascii_case(b"localhost")) {
                return None;
            }
            path
        }
        None => rest,
    };
    let path = decoded(path)?;
    let is_plain = path.starts_with(b"/") && !path.contains(&0);
    (is_plain && std::str::from_utf8(&path).is_ok()).then_some(path)
}

/// `text` with each `%` and its two digits as the byte they stand for, or `None` when the digits
/// are wrong.
fn decoded(text: &[u8]) -> Option<Vec<u8>> {
    let digit = |byte: u8| char::from(byte).to_digit(16);
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.iter().copied();
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            let (high, low) = (digit(rest.next()?)?, digit(rest.next()?)?);
            bytes.push(u8::try_from(high * 16 + low).ok()?);
        } else {
            bytes.push(byte);
        }
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The paths in `list`, as text.
    fn read(list: &str) -> Vec<String> {
        let found = String::from_utf8(paths(list.as_bytes())).unwrap_or_default();
        found.split_terminator('\0').map(str::to_owned).collect()
    }

    /// Spaces, accents, a percent sign and several files come through, from a list as the RFC and
    /// as careless programs write it.
    #[test]
    fn paths_are_read_from_addresses() {
        assert_eq!(
            read(
                "# from a test\r\nfile:///home/ada/M%2031.fits\r\nfile:///tmp/%C3%A9t%c3%a9.png\r\n"
            ),
            ["/home/ada/M 31.fits", "/tmp/été.png"]
        );
        assert_eq!(read("file://localhost/a%25b"), ["/a%b"]);
        assert_eq!(read("FILE:/old/style\nfile:///été"), ["/old/style", "/été"]);
    }

    /// What names no file here, or is damaged, gives nothing.
    #[test]
    fn what_is_no_file_of_this_machine_is_left_out() {
        for list in [
            "",
            "file:",
            "file://",
            "file://other/home/ada",
            "https://example.org/a.png",
            "/home/ada",
            "file:relative",
            "file:///cut%4",
            "file:///no%zzhex",
            "file:///zero%00byte",
            "file:///latin%E9",
        ] {
            assert!(read(list).is_empty(), "{list:?}");
        }
    }

    /// Drops come out in their order, and a program that never takes them does not fill up.
    #[test]
    fn drops_wait_in_order() {
        let mut dropped = Dropped::default();
        assert!(!dropped.keep(b"text"));
        for number in 0..20 {
            assert!(dropped.keep(format!("file:///{number}").as_bytes()));
        }
        assert_eq!(dropped.take().as_deref(), Some(&b"/4\0"[..]));
        assert_eq!(dropped.take().as_deref(), Some(&b"/5\0"[..]));
    }
}
