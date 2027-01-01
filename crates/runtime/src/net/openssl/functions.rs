//! The functions of OpenSSL 3 that an encrypted connection calls, declared from OpenSSL's
//! documentation and looked up in the system's libraries.

use crate::system_library::functions;
use std::ffi::{c_char, c_int, c_long, c_uchar, c_uint, c_ulong, c_void};

/// An object of OpenSSL's: an address that only OpenSSL looks behind.
pub(super) type Object = *mut c_void;

functions! {
    /// The functions of `libssl`.
    Secure {
        /// The kind of connection a client makes.
        client: c"TLS_client_method" => unsafe extern "C" fn() -> *const c_void,
        /// Makes the settings that connections share.
        new_settings: c"SSL_CTX_new" => unsafe extern "C" fn(*const c_void) -> Object,
        /// Reads where the system keeps the authorities it trusts.
        trust_system: c"SSL_CTX_set_default_verify_paths" => unsafe extern "C" fn(Object) -> c_int,
        /// Changes one of several settings, here the oldest version.
        control_settings: c"SSL_CTX_ctrl" =>
            unsafe extern "C" fn(Object, c_int, c_long, *mut c_void) -> c_long,
        /// Says what an untrusted certificate does.
        set_check: c"SSL_CTX_set_verify" => unsafe extern "C" fn(Object, c_int, *const c_void),
        /// Names the protocols the client speaks inside; gives 0 when it worked.
        set_protocols: c"SSL_CTX_set_alpn_protos" =>
            unsafe extern "C" fn(Object, *const c_uchar, c_uint) -> c_int,
        /// Makes a connection's state.
        new_state: c"SSL_new" => unsafe extern "C" fn(Object) -> Object,
        /// Frees one, with its two buffers.
        free_state: c"SSL_free" => unsafe extern "C" fn(Object),
        /// Gives a connection its buffers, which it then owns.
        set_buffers: c"SSL_set_bio" => unsafe extern "C" fn(Object, Object, Object),
        /// Makes the connection the client's side.
        set_client: c"SSL_set_connect_state" => unsafe extern "C" fn(Object),
        /// Changes one of several things of a connection, here the name it tells the server.
        control: c"SSL_ctrl" =>
            unsafe extern "C" fn(Object, c_int, c_long, *mut c_void) -> c_long,
        /// The name the certificate must have.
        set_name: c"SSL_set1_host" => unsafe extern "C" fn(Object, *const c_char) -> c_int,
        /// What a certificate is checked for.
        rules: c"SSL_get0_param" => unsafe extern "C" fn(Object) -> Object,
        /// Agrees with the server.
        agree: c"SSL_do_handshake" => unsafe extern "C" fn(Object) -> c_int,
        /// Decrypts bytes.
        read: c"SSL_read" => unsafe extern "C" fn(Object, *mut c_void, c_int) -> c_int,
        /// Encrypts bytes.
        write: c"SSL_write" => unsafe extern "C" fn(Object, *const c_void, c_int) -> c_int,
        /// What the last answer means.
        reason: c"SSL_get_error" => unsafe extern "C" fn(Object, c_int) -> c_int,
        /// What the check of the certificate found, 0 for nothing wrong.
        verdict: c"SSL_get_verify_result" => unsafe extern "C" fn(Object) -> c_long,
    }
}

functions! {
    /// The functions of `libcrypto`.
    Crypto {
        /// The kind of buffer that lies in memory.
        memory: c"BIO_s_mem" => unsafe extern "C" fn() -> *const c_void,
        /// Makes a buffer.
        new_buffer: c"BIO_new" => unsafe extern "C" fn(*const c_void) -> Object,
        /// Frees one.
        free_buffer: c"BIO_free" => unsafe extern "C" fn(Object) -> c_int,
        /// Takes bytes out of a buffer.
        take: c"BIO_read" => unsafe extern "C" fn(Object, *mut c_void, c_int) -> c_int,
        /// Puts bytes into one.
        put: c"BIO_write" => unsafe extern "C" fn(Object, *const c_void, c_int) -> c_int,
        /// Says how names are compared.
        set_name_rules: c"X509_VERIFY_PARAM_set_hostflags" => unsafe extern "C" fn(Object, c_uint),
        /// The address the certificate must have.
        set_address: c"X509_VERIFY_PARAM_set1_ip_asc" =>
            unsafe extern "C" fn(Object, *const c_char) -> c_int,
        /// What a verdict means in words.
        verdict_words: c"X509_verify_cert_error_string" =>
            unsafe extern "C" fn(c_long) -> *const c_char,
        /// Takes the oldest error of this thread.
        error: c"ERR_get_error" => unsafe extern "C" fn() -> c_ulong,
        /// Forgets the errors of this thread.
        forget: c"ERR_clear_error" => unsafe extern "C" fn(),
        /// What an error means in words, or null.
        error_words: c"ERR_reason_error_string" =>
            unsafe extern "C" fn(c_ulong) -> *const c_char,
    }
}
