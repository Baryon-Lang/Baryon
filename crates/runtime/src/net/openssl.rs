//! TLS by the system's OpenSSL 3, opened when the first encrypted connection is made (decision
//! 0060). The functions are declared from OpenSSL's documentation.
//!
//! OpenSSL never touches the network here: it reads and writes two buffers of its own, and
//! [`Session`] moves bytes between those and the connection. So every wait has the connection's
//! time limit, and a server that has gone away is an error and never the signal `SIGPIPE`, which
//! would end the program.
//!
//! What a server must pass, set once in [`Trust::load`] and for each name in [`Session::agree`]:
//!
//! - TLS 1.2 or 1.3, with the ciphers that the system's own settings allow;
//! - a certificate that leads to an authority the system trusts, or one in the file that the
//!   environment variable `SSL_CERT_FILE` or the folder that `SSL_CERT_DIR` names, which OpenSSL
//!   reads itself, as Python's does;
//! - the name or address that the program asked for, in the certificate's list of names.

#![allow(unsafe_code, reason = "calls the system's OpenSSL")]

mod functions;

use super::{described, received};
use crate::system_library::SystemLibrary;
use functions::{Crypto, Object, Secure};
use std::ffi::{CStr, CString, c_char, c_int, c_long, c_uint, c_void};
use std::io::Write;
use std::net::{IpAddr, TcpStream};
use std::ptr::{NonNull, null, null_mut};
use std::sync::OnceLock;

/// `SSL_CTRL_SET_MIN_PROTO_VERSION`: the oldest version of TLS to speak.
const SET_OLDEST: c_int = 123;
/// `TLS1_2_VERSION`.
const TLS_1_2: c_long = 0x0303;
/// `SSL_CTRL_SET_TLSEXT_HOSTNAME`: the name the server is told, so that one with several
/// certificates shows the right one.
const SET_TOLD_NAME: c_int = 55;
/// `SSL_VERIFY_PEER`: a certificate that fails its check ends the connection.
const MUST_HOLD: c_int = 1;
/// `X509_CHECK_FLAG_NO_PARTIAL_WILDCARDS`: `*.example.org` may stand for `www.example.org`, but
/// `w*.example.org` may not, as in Python. And `X509_CHECK_FLAG_NEVER_CHECK_SUBJECT`: only the
/// certificate's list of names counts and never its title, as RFC 9525 asks.
const NAME_RULES: c_uint = 0x4 | 0x20;
/// `X509_V_ERR_HOSTNAME_MISMATCH`: the certificate is for another name.
const OTHER_NAME: c_long = 62;
/// `X509_V_ERR_IP_ADDRESS_MISMATCH`: the certificate is for another address.
const OTHER_ADDRESS: c_long = 64;
/// `SSL_ERROR_WANT_READ`: the server's next bytes are needed.
const WANTS_BYTES: c_int = 2;
/// `SSL_ERROR_ZERO_RETURN`: the server has said that it sends no more.
const ENDED: c_int = 6;
/// How many bytes move between the connection and a buffer at once: the most that one record of
/// TLS carries.
const PIECE: usize = 16 * 1024;

/// OpenSSL, with the settings every connection of the program shares.
struct Trust {
    /// `libssl`.
    secure: Secure,
    /// `libcrypto`.
    crypto: Crypto,
    /// The settings, an `SSL_CTX`, never freed.
    settings: NonNull<c_void>,
}

// SAFETY: the functions may be called from any thread, and OpenSSL locks what connections share
// in an `SSL_CTX`, which nothing changes once it is made.
unsafe impl Send for Trust {}
// SAFETY: as above.
unsafe impl Sync for Trust {}

/// OpenSSL once it is open, or why it cannot be used.
static TRUST: OnceLock<Result<Trust, String>> = OnceLock::new();

/// OpenSSL, opened by the first call.
///
/// # Errors
///
/// When the system has no OpenSSL 3, or it refuses the settings.
fn trust() -> Result<&'static Trust, String> {
    TRUST
        .get_or_init(Trust::load)
        .as_ref()
        .map_err(Clone::clone)
}

impl Trust {
    /// Opens the library and makes the shared settings.
    ///
    /// # Errors
    ///
    /// As [`trust`].
    fn load() -> Result<Self, String> {
        let open = |name| {
            SystemLibrary::open(name).ok_or_else(|| {
                "HTTPS needs OpenSSL 3, which this system does not have; install the package \
                 `libssl3` or `openssl-libs`"
                    .to_owned()
            })
        };
        let missing = |name: &CStr| {
            format!(
                "HTTPS needs OpenSSL 3, and this one has no `{}`",
                name.to_string_lossy()
            )
        };
        let (ssl, other) = (open(c"libssl.so.3")?, open(c"libcrypto.so.3")?);
        // SAFETY: the library gives null or the function of that name, whose type is declared
        // from its documentation.
        let secure = unsafe { Secure::find(|name| ssl.function(name)) }.map_err(missing)?;
        // SAFETY: as above.
        let crypto = unsafe { Crypto::find(|name| other.function(name)) }.map_err(missing)?;
        // SAFETY: the function takes nothing.
        let client = unsafe { (secure.client)() };
        // SAFETY: the method comes from the library.
        let settings = unsafe { (secure.new_settings)(client) };
        let refused = || "OpenSSL refused the settings for HTTPS".to_owned();
        let settings = NonNull::new(settings).ok_or_else(refused)?;
        let trust = Self {
            secure,
            crypto,
            settings,
        };
        if trust.set() {
            Ok(trust)
        } else {
            Err(refused())
        }
    }

    /// Makes the settings those of this module's documentation, and says whether all were taken.
    fn set(&self) -> bool {
        let settings = self.settings.as_ptr();
        // SAFETY: the settings are open.
        let trusted = unsafe { (self.secure.trust_system)(settings) } == 1;
        // SAFETY: as above, and this setting takes a number.
        let oldest =
            unsafe { (self.secure.control_settings)(settings, SET_OLDEST, TLS_1_2, null_mut()) };
        // SAFETY: as above, without a function of our own.
        unsafe { (self.secure.set_check)(settings, MUST_HOLD, null()) };
        // One name after its length, as the protocol writes it.
        let inside = b"\x08http/1.1";
        // SAFETY: as above, and the nine bytes are readable.
        let protocols = unsafe { (self.secure.set_protocols)(settings, inside.as_ptr(), 9) };
        trusted && oldest == 1 && protocols == 0
    }

    /// Forgets the errors of this thread, so that the next one is the next call's.
    fn forget(&self) {
        // SAFETY: the function takes nothing.
        unsafe { (self.crypto.forget)() };
    }

    /// The words of OpenSSL's oldest error on this thread, forgetting the rest.
    fn error(&self) -> String {
        // SAFETY: the function takes nothing.
        let error = unsafe { (self.crypto.error)() };
        // SAFETY: any number is allowed; an unknown one gives null.
        let words = unsafe { (self.crypto.error_words)(error) };
        self.forget();
        // SAFETY: the words are null or a text that OpenSSL never frees.
        unsafe { owned(words) }.unwrap_or_else(|| "the encryption failed".to_owned())
    }
}

/// The text at `words`, or `None` for null.
///
/// # Safety
///
/// `words` is null or a readable text that ends in a zero byte.
unsafe fn owned(words: *const c_char) -> Option<String> {
    if words.is_null() {
        return None;
    }
    // SAFETY: the caller guarantees the text.
    let words = unsafe { CStr::from_ptr(words) };
    Some(words.to_string_lossy().into_owned())
}

/// `length` as OpenSSL counts bytes; a piece is never longer than that can say.
fn counted(length: usize) -> c_int {
    c_int::try_from(length).unwrap_or(c_int::MAX)
}

/// The encryption of one connection.
pub(super) struct Session {
    /// The library.
    trust: &'static Trust,
    /// The connection's state, an `SSL`, which owns the two buffers.
    state: NonNull<c_void>,
    /// What came from the server, still encrypted.
    incoming: Object,
    /// What goes to the server, encrypted.
    outgoing: Object,
}

// SAFETY: a session holds the only addresses of its state, and OpenSSL takes them from any thread
// as long as two do not use one at once, which `&mut` and the lock around a connection rule out.
unsafe impl Send for Session {}

impl std::fmt::Debug for Session {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Session")
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: the state is open, and nothing uses it afterwards.
        unsafe { (self.trust.secure.free_state)(self.state.as_ptr()) };
    }
}

impl Session {
    /// Agrees with the server at the other end of `stream`, which must prove that it is `name`.
    ///
    /// # Errors
    ///
    /// As [`super::Connection::secure`].
    pub(super) fn agree(stream: &mut TcpStream, name: &str) -> Result<Self, String> {
        let trust = trust()?;
        // SAFETY: the shared settings are never freed.
        let state = unsafe { (trust.secure.new_state)(trust.settings.as_ptr()) };
        let state = NonNull::new(state).ok_or_else(|| trust.error())?;
        let mut session = Self {
            trust,
            state,
            incoming: null_mut(),
            outgoing: null_mut(),
        };
        session.set_up(name)?;
        loop {
            trust.forget();
            // SAFETY: the state is open.
            let answer = unsafe { (trust.secure.agree)(state.as_ptr()) };
            let reason = session.reason(answer);
            // Also when it failed: the server is told why.
            let sent = session.flush(stream);
            if answer == 1 {
                sent?;
                break;
            }
            if reason != WANTS_BYTES {
                return Err(session.refusal(name));
            }
            sent?;
            if session.fill(stream)? == 0 {
                return Err("the server ended the connection before it was encrypted".to_owned());
            }
        }
        // A server that fails has ended the handshake already; this only makes sure.
        // SAFETY: the state is open.
        match unsafe { (trust.secure.verdict)(state.as_ptr()) } {
            0 => Ok(session),
            _ => Err(session.refusal(name)),
        }
    }

    /// Gives the state its buffers and the name or address that the server must prove.
    ///
    /// # Errors
    ///
    /// When `name` can be neither, or memory is missing.
    fn set_up(&mut self, name: &str) -> Result<(), String> {
        let (secure, crypto) = (&self.trust.secure, &self.trust.crypto);
        let state = self.state.as_ptr();
        let wrong = || format!("{name:?} is no name of a server");
        let text = CString::new(name).map_err(|_| wrong())?;
        // SAFETY: the function takes nothing.
        let memory = unsafe { (crypto.memory)() };
        // SAFETY: the kind of buffer comes from the library.
        let incoming = unsafe { (crypto.new_buffer)(memory) };
        // SAFETY: as above.
        let outgoing = unsafe { (crypto.new_buffer)(memory) };
        if incoming.is_null() || outgoing.is_null() {
            for buffer in [incoming, outgoing] {
                // SAFETY: a buffer nothing else has, or null, which is allowed.
                unsafe { (crypto.free_buffer)(buffer) };
            }
            return Err(self.trust.error());
        }
        // SAFETY: the state is open and takes the two buffers over.
        unsafe { (secure.set_buffers)(state, incoming, outgoing) };
        (self.incoming, self.outgoing) = (incoming, outgoing);
        // SAFETY: the state is open.
        unsafe { (secure.set_client)(state) };
        // SAFETY: the state is open and owns its rules.
        let rules = unsafe { (secure.rules)(state) };
        // SAFETY: the rules are the state's.
        unsafe { (crypto.set_name_rules)(rules, NAME_RULES) };
        let taken = if name.parse::<IpAddr>().is_ok() {
            // SAFETY: the rules are the state's, and the text ends in a zero byte.
            1 == unsafe { (crypto.set_address)(rules, text.as_ptr()) }
        } else if name.is_empty() {
            // OpenSSL takes no name for "any name".
            false
        } else {
            let told = text.as_ptr().cast_mut().cast();
            // SAFETY: the state is open, and it copies the text, which ends in a zero byte.
            let told = unsafe { (secure.control)(state, SET_TOLD_NAME, 0, told) };
            // SAFETY: as above.
            told == 1 && unsafe { (secure.set_name)(state, text.as_ptr()) } == 1
        };
        if taken { Ok(()) } else { Err(wrong()) }
    }

    /// Why the server was refused: what is wrong with its certificate, or what failed before it
    /// was looked at.
    fn refusal(&self, name: &str) -> String {
        // SAFETY: the state is open.
        let verdict = unsafe { (self.trust.secure.verdict)(self.state.as_ptr()) };
        let error = self.trust.error();
        // SAFETY: any number is allowed.
        let words = unsafe { (self.trust.crypto.verdict_words)(verdict) };
        let reason = match verdict {
            0 => return error,
            OTHER_NAME => format!("Hostname mismatch, certificate is not valid for '{name}'"),
            OTHER_ADDRESS => format!("IP address mismatch, certificate is not valid for '{name}'"),
            // SAFETY: the words are a text that OpenSSL never frees.
            _ => unsafe { owned(words) }.unwrap_or(error),
        };
        format!("certificate verify failed: {reason}")
    }

    /// What the answer `answer` of the last call means, one of OpenSSL's numbers.
    fn reason(&self, answer: c_int) -> c_int {
        // SAFETY: the state is open, and the call it asks about was this thread's last.
        unsafe { (self.trust.secure.reason)(self.state.as_ptr(), answer) }
    }

    /// Sends what waits in the outgoing buffer.
    ///
    /// # Errors
    ///
    /// What failed on the connection.
    fn flush(&mut self, stream: &mut TcpStream) -> Result<(), String> {
        let mut piece = [0_u8; PIECE];
        loop {
            // SAFETY: the buffer is the state's, and the piece has room for that many bytes.
            let taken = unsafe {
                (self.trust.crypto.take)(self.outgoing, piece.as_mut_ptr().cast(), counted(PIECE))
            };
            // An empty buffer gives -1.
            let Some(bytes) = usize::try_from(taken)
                .ok()
                .and_then(|taken| piece.get(..taken))
            else {
                return Ok(());
            };
            if bytes.is_empty() {
                return Ok(());
            }
            stream.write_all(bytes).map_err(|error| described(&error))?;
        }
    }

    /// Waits for the server's next bytes, puts them into the incoming buffer and gives how many
    /// there are, 0 at the end of the connection.
    ///
    /// # Errors
    ///
    /// What failed on the connection.
    fn fill(&mut self, stream: &mut TcpStream) -> Result<usize, String> {
        let mut piece = [0_u8; PIECE];
        let count = received(stream, &mut piece)?;
        if count > 0 {
            // SAFETY: the buffer is the state's, and that many bytes are readable.
            let put = unsafe {
                (self.trust.crypto.put)(self.incoming, piece.as_ptr().cast(), counted(count))
            };
            if put != counted(count) {
                return Err(self.trust.error());
            }
        }
        Ok(count)
    }

    /// Encrypts and sends `bytes`.
    ///
    /// # Errors
    ///
    /// As [`super::Connection::send`].
    pub(super) fn send(&mut self, stream: &mut TcpStream, bytes: &[u8]) -> Result<(), String> {
        for piece in bytes.chunks(PIECE) {
            loop {
                self.trust.forget();
                // SAFETY: the state is open, and the bytes are readable.
                let answer = unsafe {
                    (self.trust.secure.write)(
                        self.state.as_ptr(),
                        piece.as_ptr().cast(),
                        counted(piece.len()),
                    )
                };
                let reason = self.reason(answer);
                self.flush(stream)?;
                if answer > 0 {
                    break;
                }
                // The server may want to change its keys first.
                if reason != WANTS_BYTES {
                    return Err(self.trust.error());
                }
                if self.fill(stream)? == 0 {
                    return Err("the server ended the connection".to_owned());
                }
            }
        }
        Ok(())
    }

    /// Decrypts the server's next bytes into `bytes` and gives how many, 0 when the server has
    /// said that it sends no more.
    ///
    /// # Errors
    ///
    /// As [`super::Connection::receive`].
    pub(super) fn receive(
        &mut self,
        stream: &mut TcpStream,
        bytes: &mut [u8],
    ) -> Result<usize, String> {
        if bytes.is_empty() {
            return Ok(0);
        }
        loop {
            self.trust.forget();
            // SAFETY: the state is open, and the bytes may be written.
            let answer = unsafe {
                (self.trust.secure.read)(
                    self.state.as_ptr(),
                    bytes.as_mut_ptr().cast(),
                    counted(bytes.len()),
                )
            };
            let reason = self.reason(answer);
            // Reading may have an answer to send, such as new keys.
            self.flush(stream)?;
            if let Ok(count @ 1..) = usize::try_from(answer) {
                return Ok(count);
            }
            match reason {
                ENDED => return Ok(0),
                WANTS_BYTES => {
                    if self.fill(stream)? == 0 {
                        return Err("the server ended the connection without saying so".to_owned());
                    }
                }
                _ => return Err(self.trust.error()),
            }
        }
    }
}
