//! `getpass` at a terminal, which `script` of Linux makes for the program, and without one
//! (roadmap 1.7.178).

use super::{Scratch, baryon_build, package, stderr};
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Asks for a password and prints how long it is, so that only an echo would show it.
const PROGRAM: &str = r#"import getpass


def main() -> Raises[None, EOFError | OSError]:
    word = getpass.getpass("Key: ")
    print("length", len(word), word == "s3 cr\\et'$x", getpass.getuser())
"#;

/// The executable of [`PROGRAM`], built in the package `name`, whose folder lives as long as the
/// first value.
fn built(name: &str) -> io::Result<(Scratch, PathBuf)> {
    let directory = package(name, &[("main.byn", PROGRAM)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    Ok((directory, executable))
}

/// The terminal shows the prompt and not what is typed, which arrives as it was typed.
#[test]
fn a_password_is_not_shown() -> io::Result<()> {
    let (_folder, executable) = built("getpass-terminal")?;
    let mut terminal = Command::new("script")
        .args(["--quiet", "--return", "--command"])
        .arg(&executable)
        .arg("/dev/null")
        .env("LOGNAME", "ada")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut shown = Vec::new();
    let mut screen = terminal.stdout.take().unwrap();
    while !shown.ends_with(b"Key: ") {
        let mut byte = [0];
        screen.read_exact(&mut byte)?;
        shown.push(byte[0]);
    }
    let mut keys = terminal.stdin.take().unwrap();
    keys.write_all(b"s3 cr\\et'$x\n")?;
    screen.read_to_end(&mut shown)?;
    drop(keys);
    assert!(terminal.wait()?.success());
    assert_eq!(
        String::from_utf8_lossy(&shown).replace('\r', ""),
        "Key: \nlength 11 True ada\n"
    );
    Ok(())
}

/// Without a terminal the line comes from standard input, with a warning, and the end of the
/// input is an `EOFError`.
#[test]
fn a_password_from_a_pipe_warns() -> io::Result<()> {
    let (_folder, executable) = built("getpass-pipe")?;
    let run = |input: &[u8]| -> io::Result<(String, String)> {
        let mut program = Command::new("setsid")
            .arg("--wait")
            .arg(&executable)
            .env("LOGNAME", "")
            .env("USER", "grace")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        program.stdin.take().unwrap().write_all(input)?;
        let output = program.wait_with_output()?;
        let printed = String::from_utf8_lossy(&output.stdout).into_owned();
        Ok((printed, stderr(&output)))
    };
    let warning = "main.byn:5: UserWarning: Can not control echo on the terminal.\n";
    let (printed, warned) = run(b"abc\n")?;
    assert_eq!(printed, "Key: length 3 False grace\n");
    assert!(warned.ends_with(warning), "{warned}");
    let (printed, warned) = run(b"")?;
    assert_eq!(printed, "Key: ");
    assert!(warned.contains("error: EOFError"), "{warned}");
    Ok(())
}
