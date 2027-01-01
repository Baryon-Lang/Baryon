//! Encrypted connections against servers this test starts on this computer, with an authority
//! and certificates it makes, by the `openssl` command. Nothing reaches the internet.
//!
//! One test in a file of its own: OpenSSL reads which authorities to trust once in a process,
//! so `SSL_CERT_FILE` is set before the first connection.

#![cfg(target_os = "linux")]
#![allow(unsafe_code, reason = "calls the functions as compiled code does")]

use runtime::{
    NetReceived, NetSent, NetText, baryon_rt_urllib_sockets_close,
    baryon_rt_urllib_sockets_failure, baryon_rt_urllib_sockets_open,
    baryon_rt_urllib_sockets_receive, baryon_rt_urllib_sockets_secure,
    baryon_rt_urllib_sockets_send, baryon_rt_urllib_sockets_take_failure,
};
use std::error::Error;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::{env, fs, process, thread};

/// What a step gives, or what went wrong in setting it up.
type Checked<T = ()> = Result<T, Box<dyn Error>>;

/// What the servers answer: more than one record of TLS, so that it comes in pieces.
fn page() -> Vec<u8> {
    (0..1_000_000_u32).flat_map(u32::to_le_bytes).collect()
}

/// A folder with keys and certificates, removed at the end.
struct Papers(PathBuf);

impl Drop for Papers {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Papers {
    /// A folder with the authority `authority` and the page to fetch.
    fn new() -> Checked<Self> {
        let papers = Self(env::temp_dir().join(format!("baryon-https-{}", process::id())));
        fs::create_dir_all(&papers.0)?;
        fs::write(papers.0.join("page"), page())?;
        Ok(papers)
    }

    /// Runs the `openssl` command in the folder.
    fn run(&self, arguments: &[&str]) -> Checked {
        let output = Command::new("openssl")
            .args(arguments)
            .current_dir(&self.0)
            .output()
            .map_err(|error| format!("this test needs the `openssl` command: {error}"))?;
        if output.status.success() {
            return Ok(());
        }
        Err(String::from_utf8_lossy(&output.stderr).into())
    }

    /// Makes `name.pem` and `name.key`, a certificate with the title `name` that signs itself
    /// and has the further lines `extensions`.
    fn sign_itself(&self, name: &str, extensions: &[&str]) -> Checked {
        self.make(name, None, "2", extensions)
    }

    /// The same, signed by the certificate `authority` and valid for `days` from now.
    fn make(
        &self,
        name: &str,
        authority: Option<&str>,
        days: &str,
        extensions: &[&str],
    ) -> Checked {
        let [key, request, paper] = ["key", "csr", "pem"].map(|end| format!("{name}.{end}"));
        let title = format!("/CN={name}");
        let mut arguments = vec!["req", "-new", "-newkey", "ec", "-pkeyopt"];
        arguments.extend(["ec_paramgen_curve:P-256", "-nodes", "-subj", &title]);
        arguments.extend(["-keyout", &key, "-out", &request]);
        for extension in extensions {
            arguments.extend(["-addext", extension]);
        }
        self.run(&arguments)?;
        let (signer, signer_key) = match authority {
            Some(authority) => (format!("{authority}.pem"), format!("{authority}.key")),
            None => (String::new(), key),
        };
        let mut arguments = vec!["x509", "-req", "-in", &request, "-out", &paper];
        arguments.extend(["-days", days, "-copy_extensions", "copyall"]);
        if authority.is_some() {
            arguments.extend(["-CA", &signer, "-CAkey", &signer_key, "-CAcreateserial"]);
        } else {
            arguments.extend(["-key", &signer_key]);
        }
        self.run(&arguments)
    }
}

/// A running `openssl s_server`, stopped at the end.
struct Server {
    /// The program.
    program: Child,
    /// Where it listens.
    port: u16,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.program.kill();
        let _ = self.program.wait();
    }
}

impl Server {
    /// Serves the files of `papers` with the certificate `name`.
    fn start(papers: &Papers, name: &str, more: &[&str]) -> Checked<Self> {
        let mut program = Command::new("openssl")
            .args(["s_server", "-accept", "127.0.0.1:0", "-HTTP"])
            .args([
                "-cert",
                &format!("{name}.pem"),
                "-key",
                &format!("{name}.key"),
            ])
            .args(more)
            .current_dir(&papers.0)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let output = program.stdout.take().ok_or("no output")?;
        let mut server = Self { program, port: 0 };
        let mut lines = BufReader::new(output).lines();
        let place = lines
            .find_map(|line| {
                line.ok()?
                    .strip_prefix("ACCEPT 127.0.0.1:")
                    .map(str::to_owned)
            })
            .ok_or("the server did not start")?;
        server.port = place.parse()?;
        // What it says later is read too, so that it never waits for a reader.
        thread::spawn(move || lines.for_each(drop));
        Ok(server)
    }
}

/// `text` as compiled code lends it.
fn lent(text: &str) -> Checked<NetText> {
    Ok(NetText {
        bytes: text.as_ptr(),
        length: u64::try_from(text.len())?,
    })
}

/// `bytes` as compiled code lends them for writing.
fn room(bytes: &mut [u8]) -> Checked<NetReceived> {
    Ok(NetReceived {
        data: bytes.as_mut_ptr(),
        length: i64::try_from(bytes.len())?,
        stride: 1,
    })
}

/// Fetches the page from `port` of this computer, which must prove that it is `name`; or gives
/// what failed.
fn fetch(port: u16, name: &str, limit: f64) -> Checked<Result<Vec<u8>, String>> {
    let (host, text) = (lent("127.0.0.1")?, lent(name)?);
    // SAFETY: the text is readable.
    let connection = unsafe { baryon_rt_urllib_sockets_open(&raw const host, port.into(), limit) };
    // SAFETY: as above.
    let mut going = unsafe { baryon_rt_urllib_sockets_secure(connection, &raw const text) } == 1;
    let question = b"GET /page HTTP/1.0\r\n\r\n";
    let sent = NetSent {
        data: question.as_ptr(),
        length: i64::try_from(question.len())?,
        stride: 1,
    };
    // SAFETY: the question is readable. It is asked also when the server was refused, to see
    // that nothing goes out then.
    let asked = unsafe { baryon_rt_urllib_sockets_send(connection, &raw const sent) } == 1;
    assert_eq!(asked, going);
    let (mut answer, mut piece) = (Vec::new(), vec![0; 50_000]);
    while going {
        let mut header = room(&mut piece)?;
        // SAFETY: nothing else uses the piece.
        let count = unsafe { baryon_rt_urllib_sockets_receive(connection, &raw mut header) };
        going = count > 0;
        answer.extend_from_slice(&piece[..usize::try_from(count).unwrap_or(0)]);
    }
    let mut failure = vec![0; usize::try_from(baryon_rt_urllib_sockets_failure(connection))?];
    let mut header = room(&mut failure)?;
    // SAFETY: as above, and it has the length that was asked for.
    unsafe { baryon_rt_urllib_sockets_take_failure(connection, &raw mut header) };
    baryon_rt_urllib_sockets_close(connection);
    Ok(if failure.is_empty() {
        Ok(answer)
    } else {
        Err(String::from_utf8(failure)?)
    })
}

/// What fails when the page is fetched from `port` under `name`.
fn refusal(port: u16, name: &str) -> Checked<String> {
    Ok(fetch(port, name, 10.0)?
        .err()
        .unwrap_or_else(|| "nothing failed".to_owned()))
}

/// A server on a thread that hands the one connection it gets to `work`.
fn serve(work: impl FnOnce(TcpStream) -> Checked + Send + 'static) -> Checked<u16> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    thread::spawn(move || listener.accept().map(|(stream, _)| work(stream).is_ok()));
    Ok(port)
}

/// A server whose certificate an authority the program trusts has signed, for the name asked
/// for, is used; every other is refused before the program sends anything.
#[test]
fn a_server_is_used_only_when_it_proves_its_name() -> Checked {
    let papers = Papers::new()?;
    let signs = ["basicConstraints=critical,CA:TRUE"];
    papers.sign_itself("authority", &signs)?;
    papers.sign_itself("stranger", &signs)?;
    // SAFETY: this process has one test, and no other thread reads the environment yet.
    unsafe { env::set_var("SSL_CERT_FILE", papers.0.join("authority.pem")) };
    names(&papers)?;
    certificates(&papers)?;
    broken_servers(&papers, &papers.0.join("page"))
}

/// Which names a certificate proves.
fn names(papers: &Papers) -> Checked {
    let list = "subjectAltName=DNS:right.test,DNS:*.wild.test,DNS:w*.part.test,IP:127.0.0.1";
    papers.make("right", Some("authority"), "2", &[list])?;
    papers.make(
        "second",
        Some("authority"),
        "2",
        &["subjectAltName=DNS:second.test"],
    )?;
    let server = Server::start(papers, "right", &[])?;
    for name in ["right.test", "RIGHT.test", "www.wild.test", "127.0.0.1"] {
        assert!(fetch(server.port, name, 10.0)? == Ok(page()), "{name}");
    }
    // Neither a name's parts, nor more than one below the `*`, nor the title of the certificate.
    for name in [
        "wrong.test",
        "wild.test",
        "a.b.wild.test",
        "www.part.test",
        "right",
    ] {
        let words = "certificate verify failed: Hostname mismatch, certificate is not valid for";
        assert_eq!(refusal(server.port, name)?, format!("{words} '{name}'"));
    }
    assert_eq!(
        refusal(server.port, "127.0.0.2")?,
        "certificate verify failed: IP address mismatch, certificate is not valid for '127.0.0.2'"
    );
    for name in ["", "right.test\0.wrong.test"] {
        let words = format!("{name:?} is no name of a server");
        assert_eq!(refusal(server.port, name)?, words);
    }
    // A server with two certificates is told which name is meant.
    let other = [
        "-servername",
        "second.test",
        "-cert2",
        "second.pem",
        "-key2",
        "second.key",
    ];
    let server = Server::start(papers, "right", &other)?;
    assert!(fetch(server.port, "right.test", 10.0)?.is_ok());
    assert!(fetch(server.port, "second.test", 10.0)?.is_ok());
    Ok(())
}

/// Which certificates are refused although the name is right.
fn certificates(papers: &Papers) -> Checked {
    let name = "subjectAltName=DNS:right.test";
    papers.make("expired", Some("authority"), "-1", &[name])?;
    papers.make("unknown", Some("stranger"), "2", &[name])?;
    papers.sign_itself("itself", &[name])?;
    let person = ["extendedKeyUsage=clientAuth", name];
    papers.make("person", Some("authority"), "2", &person)?;
    for (certificate, reason) in [
        ("expired", "certificate has expired"),
        ("unknown", "unable to get local issuer certificate"),
        ("itself", "self-signed certificate"),
        ("person", "unsuitable certificate purpose"),
    ] {
        let server = Server::start(papers, certificate, &[])?;
        assert_eq!(
            refusal(server.port, "right.test")?,
            format!("certificate verify failed: {reason}")
        );
    }
    Ok(())
}

/// Servers that speak an old version, no TLS at all, nothing, or stop too early.
fn broken_servers(papers: &Papers, page: &Path) -> Checked {
    let old = ["-tls1_1", "-cipher", "DEFAULT@SECLEVEL=0"];
    let server = Server::start(papers, "right", &old)?;
    let failure = refusal(server.port, "right.test")?;
    assert!(failure.contains("protocol"), "{failure}");

    let plain = serve(|mut stream| Ok(stream.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n")?))?;
    assert_eq!(refusal(plain, "right.test")?, "wrong version number");

    let closed = serve(|mut stream| {
        // All that was sent, as closing with more to read resets the connection.
        let _hello = stream.read(&mut [0; 9000])?;
        Ok(())
    })?;
    assert_eq!(
        refusal(closed, "right.test")?,
        "the server ended the connection before it was encrypted"
    );

    let silent = serve(|mut stream| {
        stream.read_to_end(&mut Vec::new())?;
        Ok(())
    })?;
    let late = fetch(silent, "right.test", 0.1)?;
    assert_eq!(late, Err("timed out".to_owned()));

    // Somebody on the way who cuts the page short, which the encryption shows.
    let server = Server::start(papers, "right", &[])?;
    let (behind, half) = (server.port, fs::metadata(page)?.len() / 2);
    let cut = serve(move |mut client| {
        let server = TcpStream::connect(("127.0.0.1", behind))?;
        let (mut questions, mut onward) = (client.try_clone()?, server.try_clone()?);
        thread::spawn(move || std::io::copy(&mut questions, &mut onward));
        std::io::copy(&mut (&server).take(half), &mut client)?;
        client.shutdown(std::net::Shutdown::Write)?;
        Ok(())
    })?;
    assert_eq!(
        refusal(cut, "right.test")?,
        "the server ended the connection without saying so"
    );
    Ok(())
}
