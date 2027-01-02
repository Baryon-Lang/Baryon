//! No way out of the example photo editor loses a change without a word (issue #4042, roadmap
//! 4.8.295), on a screen of the test's own.

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::stderr;
use super::window::{Screen, build_files};
use std::io;
use std::path::Path;
use std::process::{Child, Command};
use std::time::Duration;

/// Asks the window whose number is its argument to close, as a window manager does when a person
/// presses the cross. `xdotool` before 2021 cannot.
const CLOSER: &str = r#"
#include <dlfcn.h>
#include <stdlib.h>

int main(int count, char **words) {
    void *x = dlopen("libX11.so.6", RTLD_NOW);
    if (count != 2 || x == 0) return 1;
    void *(*open)(const char *) = dlsym(x, "XOpenDisplay");
    unsigned long (*atom)(void *, const char *, int) = dlsym(x, "XInternAtom");
    int (*send)(void *, unsigned long, int, long, void *) = dlsym(x, "XSendEvent");
    int (*finish)(void *) = dlsym(x, "XCloseDisplay");
    void *screen = open(0);
    if (screen == 0) return 2;
    unsigned long window = strtoul(words[1], 0, 10);
    /* An XClientMessageEvent of 32-bit items, in the room of the largest event. */
    long event[24] = {33, 0, 0, 0, 0};
    event[4] = (long)window;
    event[5] = (long)atom(screen, "WM_PROTOCOLS", 0);
    event[6] = 32;
    event[7] = (long)atom(screen, "WM_DELETE_WINDOW", 0);
    send(screen, window, 0, 0, event);
    return finish(screen) != 0;
}
"#;

/// Builds [`CLOSER`] in `directory`.
fn build_closer(directory: &Path) -> io::Result<()> {
    std::fs::write(directory.join("closer.c"), CLOSER)?;
    let built = Command::new("clang")
        .current_dir(directory)
        .args(["-o", "closer", "closer.c", "-ldl"])
        .output()?;
    assert!(built.status.success(), "{}", stderr(&built));
    Ok(())
}

/// Closes the editor's window as a person does, with the program of [`build_closer`].
fn close(screen: &Screen, directory: &Path) -> io::Result<()> {
    let found = Command::new("xdotool")
        .args(["search", "--onlyvisible", "--name", "Baryon"])
        .env("DISPLAY", &screen.name)
        .output()?;
    let number = String::from_utf8_lossy(&found.stdout).trim().to_owned();
    let asked = Command::new(directory.join("closer"))
        .arg(&number)
        .env("DISPLAY", &screen.name)
        .status()?;
    assert!(asked.success(), "window {number:?}: {asked}");
    Ok(())
}

/// Whether `running` ends by itself, without an error, within ten seconds.
fn ends(running: &mut Child) -> io::Result<bool> {
    for _ in 0..500 {
        if let Some(status) = running.try_wait()? {
            return Ok(status.success());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    running.kill()?;
    running.wait()?;
    Ok(false)
}

/// Closing the window with a stroke that is not saved asks first. The person goes back to it, in a
/// new window, draws on, and then leaves without saving.
#[test]
fn the_example_photo_editor_asks_before_it_closes() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-leaving", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    build_closer(&directory)?;
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    let focus = "search --sync --onlyvisible --name Baryon windowfocus --sync";
    screen.act(focus)?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let places = [(500, 300), (500, 360)];
    let yellow = [255, 208, 96];
    screen.act("mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1")?;
    wait_for(&screen, [places[0]], [yellow])?;
    close(&screen, &directory)?;
    // The question has nothing where the picture was.
    let asked = wait_for(&screen, places, [BACKGROUND; 2])?;
    assert_eq!(asked, [BACKGROUND; 2]);
    screen.act(focus)?;
    screen.act("key Escape")?;
    wait_for(&screen, [places[0]], [yellow])?;
    screen.act("mousemove 400 360 mousedown 1 mousemove 600 360 mouseup 1")?;
    let painted = wait_for(&screen, places, [yellow; 2])?;
    assert_eq!(painted, [yellow; 2]);
    close(&screen, &directory)?;
    wait_for(&screen, places, [BACKGROUND; 2])?;
    screen.act("mousemove 220 94 click 1")?;
    assert!(ends(&mut running)?);
    Ok(())
}

/// A new picture, made while the window is too narrow to show any of it, fills its place once the
/// window is wide, and a stroke across it is a stroke. It was as small as a pixel, where the
/// stroke was a million pixels long and ended the program.
#[test]
fn the_example_photo_editor_survives_a_narrow_window() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-narrow", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let size = "search --onlyvisible --name Baryon windowsize --sync";
    screen.act("key ctrl+n sleep 0.3")?;
    screen.act(&format!("{size} 400 700"))?;
    screen.act("sleep 0.3 key Return sleep 0.3")?;
    screen.act(&format!("{size} 1400 700"))?;
    let place = [(500, 350)];
    assert_eq!(wait_for(&screen, place, [[255; 3]])?, [[255; 3]]);
    screen.act("mousemove 400 350 mousedown 1 mousemove 600 350 mouseup 1")?;
    let painted = wait_for(&screen, place, [[255, 208, 96]])?;
    running.kill()?;
    running.wait()?;
    assert_eq!(painted, [[255, 208, 96]]);
    Ok(())
}
