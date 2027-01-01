//! `urllib.request` against servers on this computer that the tests start: what it makes of every
//! kind of answer, what it sends, redirects, proxies and HTTPS (roadmap 3.30.6). Nothing reaches
//! the internet. Which certificates hold is `crates/runtime/tests/https.rs`'s.

use super::{Scratch, baryon_build, package, stderr};
use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Arc;
use std::thread;

/// What a server answers, byte for byte, by the path that is asked for.
type Answers = BTreeMap<&'static str, Vec<u8>>;

/// The answers that the tests' servers have, whole ones and broken ones.
fn answers() -> Answers {
    let mut answers: Answers = [
        ("/chunks", "200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5;x=1\r\nhello\r\n7\r\n, world\r\n0\r\nT: 1\r\n\r\n"),
        ("/until-the-end", "200 \r\nContent-Type: text/CSV; charset=\"UTF-8\"\r\n\r\nall of it"),
        ("/no-content", "204 No Content\r\nContent-Length: 5\r\n\r\n"),
        ("/hints-first", "103 Early\r\nLink: x\r\n\r\nHTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok"),
        ("/folded", "200 OK\r\nContent-Type: text/csv;\r\n charset=latin-1\r\nContent-Length: 0\r\n\r\n"),
        ("/missing", "404 Not Found\r\nContent-Length: 12\r\n\r\nno such star"),
        ("/step", "301 Moved\r\nLocation: a/../b/./step?x\r\n\r\n"),
        ("/b/step?x", "307 Moved\r\nLocation: ../caf\u{e9} x#part\r\n\r\n"),
        ("/caf%C3%A9%20x", "200 OK\r\nContent-Length: 7\r\n\r\narrived"),
        ("/round", "302 Found\r\nLocation: /round\r\n\r\n"),
        ("/elsewhere", "302 Found\r\nLocation: file:///etc/passwd\r\n\r\n"),
        ("/nowhere", "302 Found\r\nContent-Length: 0\r\n\r\n"),
        ("/to-echo", "302 Found\r\nLocation: /echo\r\n\r\n"),
        ("/to-echo-again", "308 Permanent Redirect\r\nLocation: /echo\r\n\r\n"),
        ("/negative-chunk", "200 OK\r\nTransfer-Encoding: chunked\r\n\r\n-5\r\nhello"),
        ("/huge-chunk", "200 OK\r\nTransfer-Encoding: chunked\r\n\r\nfffffffffffffffffff\r\nhello"),
        ("/long-chunk", "200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nhello\r\n0\r\n\r\n"),
        ("/cut-chunk", "200 OK\r\nTransfer-Encoding: chunked\r\n\r\nff\r\nhello"),
        ("/cut", "200 OK\r\nContent-Length: 900000000000000000\r\n\r\nhello"),
        ("/cut-after-the-page", "200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nwhole\r\n0\r\nT"),
        ("/spaced", "200 OK\r\nContent-Type : text/csv\r\nContent-Length : 5\r\n\r\nright, and more"),
        ("/cut-headers", "200 OK\r\nContent-Le"),
        ("/two-lengths", "200 OK\r\nContent-Length: 5\r\nContent-Length: 6\r\n\r\nhello"),
        ("/odd-length", "200 OK\r\nContent-Length: -1\r\n\r\nhello"),
        ("/zipped", "200 OK\r\nTransfer-Encoding: gzip, chunked\r\n\r\n"),
        ("/no-header", "200 OK\r\nhello\r\n\r\n"),
        ("/switch", "101 Switching\r\n\r\n"),
        ("/odd-status", "2000 OK\r\n\r\n"),
    ]
    .into_iter()
    .map(|(path, answer)| {
        let bytes = format!("HTTP/1.1 {answer}");
        // A server writes Latin-1 or UTF-8 as it likes; the one sign outside ASCII is in UTF-8.
        (path, bytes.into_bytes())
    })
    .collect();
    let large = |head: &str, body: &[u8]| [head.as_bytes(), body, b"\r\n\r\n"].concat();
    let line = vec![b'a'; 70_000];
    answers.insert("/long-line", large("HTTP/1.1 200 OK\r\nX: ", &line));
    let many = b"X: a\r\n".repeat(101);
    answers.insert("/many-headers", large("HTTP/1.1 200 OK\r\n", &many));
    // One header that goes on over more lines than there may be headers.
    let folds = [b"X: a".as_slice(), &b"\r\n b".repeat(100)].concat();
    answers.insert("/many-folds", large("HTTP/1.1 200 OK\r\n", &folds));
    answers.insert("/another-protocol", b"SSH-2.0-OpenSSH_9\r\n\r\n".to_vec());
    answers.insert("/nothing", Vec::new());
    let page: Vec<u8> = (0..=249).cycle().take(1_000_000).collect();
    let head = "HTTP/1.1 200 OK\r\nContent-Length: 1000000\r\n\r\n";
    answers.insert("/big", [head.as_bytes(), &page].concat());
    answers
}

/// Answers the one question of `stream`: `/echo` with the question itself, `/away?URL` with a
/// redirect to `/echo` there, and the rest from `answers`.
fn answer(stream: &TcpStream, answers: &Answers) -> io::Result<()> {
    let mut reader = BufReader::new(stream);
    let (mut question, mut length) = (String::new(), 0);
    while !question.ends_with("\r\n\r\n") {
        let start = question.len();
        if reader.read_line(&mut question)? == 0 {
            return Ok(());
        }
        if let Some(count) = question[start..].strip_prefix("Content-Length: ") {
            length = count.trim().parse().map_err(io::Error::other)?;
        }
    }
    let mut data = vec![0; length];
    reader.read_exact(&mut data)?;
    let target = question.split(' ').nth(1).unwrap_or_default();
    let mut stream = stream;
    if let Some(place) = target.strip_prefix("/away?") {
        return write!(
            stream,
            "HTTP/1.1 302 Found\r\nLocation: {place}/echo\r\n\r\n"
        );
    }
    if let Some(known) = answers.get(target) {
        return stream.write_all(known);
    }
    question.push_str(&String::from_utf8_lossy(&data));
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",
        question.len()
    )?;
    if question.starts_with("HEAD ") {
        return Ok(());
    }
    stream.write_all(question.as_bytes())
}

/// Starts a server on a thread of its own, which ends with the test program, and gives its port.
fn serve(work: impl Fn(&TcpStream) -> io::Result<()> + Send + Sync + 'static) -> io::Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let work = Arc::new(work);
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let work = Arc::clone(&work);
            // A program that stops reading breaks the connection, which is no fault here.
            thread::spawn(move || work(&stream).is_ok());
        }
    });
    Ok(port)
}

/// The server of [`answers`].
fn pages() -> io::Result<u16> {
    let answers = answers();
    serve(move |stream| answer(stream, &answers))
}

/// The executable of `program`, built in the package `name`, whose folder lives as long as the
/// first value.
fn built(name: &str, program: &str) -> io::Result<(Scratch, PathBuf)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    Ok((directory, executable))
}

/// Runs `executable` with `arguments` and the variables `proxies`, and no others that name one.
fn run(executable: &Path, arguments: &[String], proxies: &[(&str, &str)]) -> io::Result<Output> {
    let mut command = Command::new(executable);
    for name in ["http_proxy", "https_proxy", "no_proxy"] {
        command.env_remove(name).env_remove(name.to_uppercase());
    }
    command
        .args(arguments)
        .envs(proxies.iter().copied())
        .output()
}

/// What `output` printed, with `PORT` and `OTHER` for the two ports, which the system chose.
fn printed(output: &Output, port: u16, other: u16) -> String {
    assert!(output.status.success(), "{}", stderr(output));
    String::from_utf8_lossy(&output.stdout)
        .replace(&format!(":{port}"), ":PORT")
        .replace(&format!(":{other}"), ":OTHER")
        .replace('\r', "")
}

/// Every kind of answer, whole or broken, gives its page or an error that says what is wrong.
#[test]
fn every_kind_of_answer() -> io::Result<()> {
    let (_folder, executable) = built(
        "urlopen-answers",
        include_str!("../fixtures/urlopen/answers.byn"),
    )?;
    let port = pages()?;
    let urls: Vec<String> = answers()
        .keys()
        .map(|path| format!("http://127.0.0.1:{port}{path}"))
        .collect();
    let output = run(&executable, &urls, &[])?;
    assert_eq!(
        printed(&output, port, port),
        include_str!("../fixtures/urlopen/answers.txt")
    );
    Ok(())
}

/// What arrives at the server for each way to ask, and what is refused before it is sent.
#[test]
fn every_way_to_ask() -> io::Result<()> {
    let (_folder, executable) = built(
        "urlopen-questions",
        include_str!("../fixtures/urlopen/questions.byn"),
    )?;
    let (port, other) = (pages()?, pages()?);
    let servers = [port, other].map(|port| format!("http://127.0.0.1:{port}"));
    let output = run(&executable, &servers, &[])?;
    assert_eq!(
        printed(&output, port, other),
        include_str!("../fixtures/urlopen/questions.txt")
    );
    Ok(())
}

/// A page over HTTP goes through the proxy of the environment, which is asked with the whole
/// address and the password of its own, unless `no_proxy` names the host.
#[test]
fn a_proxy_from_the_environment() -> io::Result<()> {
    let (_folder, executable) = built(
        "urlopen-proxy",
        include_str!("../fixtures/urlopen/fetch.byn"),
    )?;
    let (port, proxy) = (pages()?, pages()?);
    let here = [format!("http://127.0.0.1:{port}/echo")];
    let named = format!("http://ada:a%20b@127.0.0.1:{proxy}");
    let output = run(&executable, &here, &[("http_proxy", &named)])?;
    let asked =
        "GET http://127.0.0.1:PORT/echo HTTP/1.1\nProxy-Authorization: Basic YWRhOmEgYg==\n";
    let shown = printed(&output, port, proxy);
    assert!(shown.starts_with(asked), "{shown}");

    let direct = "GET /echo HTTP/1.1\nAccept-Encoding";
    for (name, value) in [
        ("no_proxy", "example.org, 127.0.0.1"),
        ("NO_PROXY", "*"),
        ("no_proxy", ".0.0.1"),
        ("REQUEST_METHOD", "GET"),
    ] {
        let output = run(&executable, &here, &[("HTTP_PROXY", &named), (name, value)])?;
        let shown = printed(&output, port, proxy);
        assert!(shown.starts_with(direct), "{name}={value}: {shown}");
    }

    let output = run(&executable, &here, &[("http_proxy", "https://127.0.0.1:1")])?;
    let words = "<urlopen error a proxy is reached over http://, not https://>\n";
    assert_eq!(printed(&output, port, proxy), words);
    Ok(())
}

/// Every program of the reference page builds.
#[test]
fn the_programs_of_the_reference_build() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/fetching-pages.md");
    let programs: Vec<&str> = page.split("```python\n").skip(1).collect();
    assert_eq!(programs.len(), 3);
    for (number, program) in programs.iter().enumerate() {
        let program = program.split("```").next().unwrap_or_default();
        built(&format!("urlopen-page-{number}"), program)?;
    }
    Ok(())
}

/// Over HTTPS, directly and through a proxy that opens a way to the server, to a server that the
/// test gives a certificate; and without OpenSSL 3.
#[cfg(target_os = "linux")]
mod https {
    use super::*;
    use std::process::{Child, Stdio};

    /// A running `openssl s_server`, stopped at the end.
    struct Server(Child);

    impl Drop for Server {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    /// Makes a certificate for `localhost` in `folder` and serves the file `page` with it. Gives
    /// the server and its port.
    fn start(folder: &Path) -> io::Result<(Server, u16)> {
        let made = Command::new("openssl")
            .args(["req", "-x509", "-newkey", "ec", "-pkeyopt"])
            .args(["ec_paramgen_curve:P-256", "-nodes", "-subj", "/CN=test"])
            .args(["-addext", "subjectAltName=DNS:localhost"])
            .args(["-days", "2", "-keyout", "key.pem", "-out", "paper.pem"])
            .current_dir(folder)
            .output()?;
        assert!(made.status.success(), "{}", stderr(&made));
        let page = "HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nsecret";
        std::fs::write(folder.join("page"), page)?;
        let mut server = Command::new("openssl")
            .args(["s_server", "-accept", "127.0.0.1:0", "-HTTP"])
            .args(["-key", "key.pem", "-cert", "paper.pem"])
            .current_dir(folder)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let output = server.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?;
        let mut lines = BufReader::new(output).lines();
        let server = Server(server);
        let port = lines
            .find_map(|line| line.ok()?.strip_prefix("ACCEPT 127.0.0.1:")?.parse().ok())
            .ok_or_else(|| io::Error::other("the server did not start"))?;
        // What it says later is read too, so that it never waits for a reader.
        thread::spawn(move || lines.for_each(drop));
        Ok((server, port))
    }

    /// A proxy that answers `CONNECT` by passing bytes on both ways, and refuses port 1.
    fn proxy() -> io::Result<u16> {
        serve(|client| {
            let mut reader = BufReader::new(client);
            let (mut place, mut line) = (String::new(), String::new());
            while line != "\r\n" {
                line.clear();
                reader.read_line(&mut line)?;
                if let Some(rest) = line.strip_prefix("CONNECT ") {
                    rest.split(' ')
                        .next()
                        .unwrap_or_default()
                        .clone_into(&mut place);
                }
            }
            let mut client = client;
            if place.ends_with(":1") {
                return client.write_all(b"HTTP/1.1 403 Forbidden\r\n\r\n");
            }
            let server = TcpStream::connect(place)?;
            client.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")?;
            let (mut questions, mut onward) = (client.try_clone()?, server.try_clone()?);
            thread::spawn(move || io::copy(&mut questions, &mut onward));
            io::copy(&mut &server, &mut client)?;
            client.shutdown(std::net::Shutdown::Write)
        })
    }

    /// The page arrives when the certificate holds, and not when it does not.
    #[test]
    fn pages_over_https() -> io::Result<()> {
        let (folder, executable) = built(
            "urlopen-https",
            include_str!("../fixtures/urlopen/fetch.byn"),
        )?;
        let (_server, port) = start(&folder)?;
        let paper = folder.join("paper.pem").display().to_string();
        let trusted = ("SSL_CERT_FILE", paper.as_str());
        let urls = ["localhost", "127.0.0.1"].map(|host| format!("https://{host}:{port}/page"));
        let refused = "<urlopen error certificate verify failed: ";
        let address = "IP address mismatch, certificate is not valid for '127.0.0.1'";

        let output = run(&executable, &urls, &[trusted])?;
        let expected = format!("secret\n{refused}{address}>\n");
        assert_eq!(printed(&output, port, port), expected);

        let untrusted = run(&executable, &urls[..1], &[])?;
        let expected = format!("{refused}self-signed certificate>\n");
        assert_eq!(printed(&untrusted, port, port), expected);

        let way = format!("127.0.0.1:{}", proxy()?);
        let urls = [urls[0].clone(), "https://localhost:1/".to_owned()];
        let output = run(&executable, &urls, &[trusted, ("https_proxy", &way)])?;
        let expected = "secret\n<urlopen error Tunnel connection failed: 403 Forbidden>\n";
        assert_eq!(printed(&output, port, port), expected);
        Ok(())
    }

    /// A system whose OpenSSL cannot be opened says what to install; HTTP goes on as before.
    #[test]
    fn without_openssl() -> io::Result<()> {
        let (folder, executable) = built(
            "urlopen-no-openssl",
            include_str!("../fixtures/urlopen/fetch.byn"),
        )?;
        std::fs::write(folder.join("libssl.so.3"), "no library")?;
        let port = pages()?;
        let urls = ["http", "https"].map(|kind| format!("{kind}://127.0.0.1:{port}/chunks"));
        let broken = folder.display().to_string();
        let output = run(&executable, &urls, &[("LD_LIBRARY_PATH", &broken)])?;
        assert_eq!(
            printed(&output, port, port),
            "hello, world\n<urlopen error HTTPS needs OpenSSL 3, which this system does not have; \
             install the package `libssl3` or `openssl-libs`>\n"
        );
        Ok(())
    }
}
