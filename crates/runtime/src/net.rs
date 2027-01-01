//! Connections to other computers, over TCP and, for HTTPS, TLS (roadmap 3.30.5).
//!
//! What is sent and received is bytes: the standard library's `urllib.request` writes and reads
//! HTTP in Baryon. This module opens a connection, turns it into an encrypted one whose server
//! has proved its name, moves bytes, and closes it.
//!
//! TLS is the operating system's (decision 0060): OpenSSL 3 on Linux, opened when a program first
//! needs it, so a program starts on a machine without it ([`openssl`]). On macOS it is not built
//! yet, and asking for it there is an error that says so.
//!
//! **The server's certificate is always checked**, and there is no way to ask for less: it must
//! lead to an authority the system trusts, be valid today and name the server the program asked
//! for. Nothing is sent before that has held.
//!
//! A time limit is for each wait, as in Python: for one address to answer, and for the next
//! bytes to come or go. Looking up a name has the system's own limit.

pub(crate) mod open;
#[cfg(target_os = "linux")]
mod openssl;

use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

/// The largest time limit that is counted, in seconds: a year. A longer one is no limit.
const LONGEST: f64 = 31_536_000.0;

/// A connection to one server.
#[derive(Debug)]
pub(crate) struct Connection {
    /// The bytes as they travel.
    stream: TcpStream,
    /// The encryption around them, once [`Connection::secure`] has succeeded.
    #[cfg(target_os = "linux")]
    session: Option<openssl::Session>,
}

impl Connection {
    /// Connects to `port` of the computer `host`, a name or an address. Each address of the name
    /// is tried in turn, for at most `limit` seconds, and every later wait has that limit too; a
    /// `limit` below 0 is none.
    ///
    /// # Errors
    ///
    /// What failed, in Python's words: the name is not known, or the last address tried refused,
    /// did not answer in time or cannot be reached.
    pub(crate) fn open(host: &str, port: u16, limit: f64) -> Result<Self, String> {
        let limit = time_limit(limit)?;
        let addresses = (host, port)
            .to_socket_addrs()
            .map_err(|error| described(&error))?;
        let mut failure = "the name has no address".to_owned();
        for address in addresses {
            let opened = match limit {
                Some(limit) => TcpStream::connect_timeout(&address, limit),
                None => TcpStream::connect(address),
            };
            match opened.and_then(|stream| {
                stream.set_read_timeout(limit)?;
                stream.set_write_timeout(limit)?;
                // What is written is a whole request, so waiting for more only delays it.
                stream.set_nodelay(true)?;
                Ok(stream)
            }) {
                Ok(stream) => {
                    return Ok(Self {
                        stream,
                        #[cfg(target_os = "linux")]
                        session: None,
                    });
                }
                Err(error) => failure = described(&error),
            }
        }
        Err(failure)
    }

    /// Encrypts the connection from here on, once the server has proved that it is `name`.
    ///
    /// # Errors
    ///
    /// Why the server is not trusted, or what failed while they agreed on the encryption. Nothing
    /// of the program's has been sent then, and the connection is of no more use.
    #[cfg(target_os = "linux")]
    pub(crate) fn secure(&mut self, name: &str) -> Result<(), String> {
        if self.session.is_some() {
            return Err("the connection is encrypted already".to_owned());
        }
        self.session = Some(openssl::Session::agree(&mut self.stream, name)?);
        Ok(())
    }

    /// Not built on this system: always an error.
    ///
    /// # Errors
    ///
    /// Says that HTTPS is not built here.
    #[cfg(not(target_os = "linux"))]
    #[allow(clippy::unused_self, reason = "the same call as on Linux")]
    pub(crate) fn secure(&mut self, _name: &str) -> Result<(), String> {
        Err("HTTPS is not built for this system yet, only for Linux".to_owned())
    }

    /// Sends all of `bytes`.
    ///
    /// # Errors
    ///
    /// What failed; part of the bytes may have gone.
    pub(crate) fn send(&mut self, bytes: &[u8]) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        if let Some(session) = &mut self.session {
            return session.send(&mut self.stream, bytes);
        }
        self.stream
            .write_all(bytes)
            .map_err(|error| described(&error))
    }

    /// Waits for the next bytes, writes them to the start of `bytes` and gives how many; 0 when
    /// the server has sent its last.
    ///
    /// # Errors
    ///
    /// What failed. An encrypted connection that ends without the server saying so is one of
    /// them, since somebody on the way may have cut it.
    pub(crate) fn receive(&mut self, bytes: &mut [u8]) -> Result<usize, String> {
        #[cfg(target_os = "linux")]
        if let Some(session) = &mut self.session {
            return session.receive(&mut self.stream, bytes);
        }
        received(&mut self.stream, bytes)
    }
}

/// Reads what `stream` has into `bytes`, going on after a signal.
///
/// # Errors
///
/// What failed, as [`described`] says it.
fn received(stream: &mut TcpStream, bytes: &mut [u8]) -> Result<usize, String> {
    loop {
        match stream.read(bytes) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            result => return result.map_err(|error| described(&error)),
        }
    }
}

/// `seconds` as a time limit: `None` below 0 and for a very long one.
///
/// # Errors
///
/// For 0, which would never wait, and for not a number.
fn time_limit(seconds: f64) -> Result<Option<Duration>, String> {
    // Not a number is in no range, and is refused below.
    if !seconds.is_nan() && !(0.0..=LONGEST).contains(&seconds) {
        return Ok(None);
    }
    Duration::try_from_secs_f64(seconds)
        .ok()
        .filter(|limit| !limit.is_zero())
        .map(Some)
        .ok_or_else(|| "a time limit must be more than 0 seconds".to_owned())
}

/// `error` in the words Python has for it: `[Errno 111] Connection refused`, and `timed out` for
/// a wait that took too long.
fn described(error: &io::Error) -> String {
    if matches!(
        error.kind(),
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
    ) {
        return "timed out".to_owned();
    }
    let message = error.to_string();
    if let Some(number) = error.raw_os_error() {
        let words = message.split(" (os error ").next().unwrap_or(&message);
        return format!("[Errno {number}] {words}");
    }
    // The standard library's words come before the system's for a name that is not known.
    match message.strip_prefix("failed to lookup address information: ") {
        Some(words) => words.to_owned(),
        None => message,
    }
}

#[cfg(test)]
mod tests;
