//! Tests of plain connections against servers that the tests start on this computer. Encrypted
//! ones are in `tests/https.rs`, which needs a process of its own.

use super::*;
use std::net::TcpListener;
use std::thread;

/// What a test gives, or what went wrong in setting it up.
type Checked = Result<(), Box<dyn std::error::Error>>;

/// Bytes go both ways in order, and the end of the server's is 0.
#[test]
fn bytes_go_both_ways() -> Checked {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let server = thread::spawn(move || -> io::Result<()> {
        let (mut stream, _) = listener.accept()?;
        let mut question = [0; 5];
        stream.read_exact(&mut question)?;
        question.reverse();
        stream.write_all(&question)
    });
    let mut connection = Connection::open("127.0.0.1", port, 10.0)?;
    connection.send(b"hello")?;
    let (mut answer, mut piece) = (Vec::new(), [0; 3]);
    loop {
        let count = connection.receive(&mut piece)?;
        answer.extend_from_slice(&piece[..count]);
        if count == 0 {
            break;
        }
    }
    assert_eq!(answer, b"olleh");
    assert!(matches!(server.join(), Ok(Ok(()))));
    Ok(())
}

/// A server that says nothing is waited for as long as the limit, and no longer.
#[test]
fn a_silent_server_runs_into_the_time_limit() -> Checked {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let mut connection = Connection::open("127.0.0.1", listener.local_addr()?.port(), 0.05)?;
    let answer = connection.receive(&mut [0; 8]);
    assert_eq!(answer, Err("timed out".to_owned()));
    Ok(())
}

/// A port nobody listens at, in the words of the system.
#[test]
fn a_refused_connection_says_so() -> Checked {
    let free = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
    let refused = Connection::open("127.0.0.1", free, -1.0).err();
    let number = if cfg!(target_os = "macos") { 61 } else { 111 };
    assert_eq!(
        refused,
        Some(format!("[Errno {number}] Connection refused"))
    );
    Ok(())
}

/// Below 0 and beyond a year is no limit; 0 and not a number are mistakes.
#[test]
fn time_limits() {
    assert_eq!(time_limit(-1.0), Ok(None));
    assert_eq!(time_limit(f64::INFINITY), Ok(None));
    assert_eq!(time_limit(1.5), Ok(Some(Duration::from_millis(1500))));
    assert!(time_limit(0.0).is_err());
    assert!(time_limit(1e-300).is_err());
    assert!(time_limit(f64::NAN).is_err());
}
