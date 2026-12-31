//! A `gui.View` that is turned or mirrored (roadmap 4.8.259): where the window and the picture lie
//! to each other, what is drawn, and what the rulers count. The first test needs no screen.

use super::gui::{BACKGROUND, wait_for};
use super::window::{Screen, build};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::{Command, Stdio};

/// Shows a picture with many views and counts what is wrong. A view that is not turned stops nobody
/// who asks for a column alone, and one that is turned does.
const TURNED: &str = r#"
import random

import gui


def differ(a: Array[u8, 3], b: Array[u8, 3]) -> int:
    count = 0
    for row in range(a.shape[0]):
        for column in range(a.shape[1]):
            if a[row, column, 0] != b[row, column, 0] or a[row, column, 1] != b[row, column, 1]:
                count += 1
    return count


def far(a: tuple[f64, f64], b: tuple[f64, f64]) -> bool:
    return abs(a[0] - b[0]) + abs(a[1] - b[1]) > 1e-9


def main() -> None:
    wide, high = 130, 90
    picture: Array[u8, 3] = Array.zeros((high, wide, 3), dtype=u8)
    turned: Array[u8, 3] = Array.zeros((wide, high, 3), dtype=u8)
    for row in range(high):
        for column in range(wide):
            picture[row, column, 0] = u8((row * 7 + column * 13) % 256)
            picture[row, column, 1] = u8(row * column % 251)
            for channel in range(3):
                turned[column, high - 1 - row, channel] = picture[row, column, channel]
    place = gui.Box(20.0, 10.0, 160.0, 120.0)
    events: list[gui.Event] = []

    # A quarter turn shows what a straight view shows of the turned picture.
    wrong = 0
    for zoom in [0.0, 0.25, 0.5, 1.0, 2.0, 4.0]:
        view, straight = gui.view(), gui.view()
        view.zoom, straight.zoom = zoom, zoom
        view.angle = 90.0
        straight.x = 90.0  # its right end, where the turned one has its first rows
        view.show(picture, place, events, None)
        straight.show(turned, place, events, None)
        wrong += differ(view._drawn, straight._drawn)
    print("quarter turns", wrong)

    # Any angle: there and back, a part drawn again, a view that stays, and turns about the middle.
    rng = random.Random(4)
    wrong, redrawn, moved = 0, 0, 0
    for k in range(120):
        view = gui.view()
        view.zoom = rng.uniform(0.2, 6.0)
        view.angle = rng.choice([90.0, 180.0, 270.0, rng.uniform(-400.0, 400.0)])
        view.mirrored = k % 2 == 0
        view.x, view.y = rng.uniform(0.0, 130.0), rng.uniform(0.0, 90.0)
        view.show(picture, place, events, None)
        before = (view.x, view.y)
        left, top = rng.randrange(0, 110), rng.randrange(0, 70)
        for row in range(top, top + 11):
            for column in range(left, left + 13):
                picture[row, column, 0] = 255 - picture[row, column, 0]
        view.show(picture, place, events, gui.Box(float(left), float(top), 13.0, 11.0))
        if far(before, (view.x, view.y)):
            moved += 1
        part = view._drawn.copy()
        view.forget()
        view.show(picture, place, events, None)
        redrawn += differ(part, view._drawn)
        seen = view.seen()
        for corner in [(20.0, 10.0), (180.0, 10.0), (20.0, 130.0), (180.0, 130.0)]:
            x, y = view.at(corner[0], corner[1])
            if far(view.shown_at(x, y), corner):
                wrong += 1
            across, down = (x - seen.x) / seen.width, (y - seen.y) / seen.height
            if min(across, down) < -1e-9 or max(across, down) > 1.0 + 1e-9:
                wrong += 1
        middle = view.at(100.0, 70.0)
        view.turn(77.0)
        if far(view.at(100.0, 70.0), middle):
            moved += 1
        right = view.at(110.0, 75.0)
        view.mirror()  # what was right of the middle is left of it, at the same height
        if far(view.at(90.0, 75.0), right):
            moved += 1
    print("any angle", wrong, redrawn, moved)

    # A whole turn in parts is none.
    view = gui.view()
    for degrees, count in [(15.0, 24), (-15.0, 24), (0.1, 3600), (360.0 / 7.0, 7), (1.0 / 3.0, 1080)]:
        for _ in range(count):
            view.turn(degrees)
        print(degrees > 0.0, view.angle, view.is_straight())

    # Left and right change places, and one number is enough there.
    view.zoom = 2.0
    view.place = place
    view.turn(180.0)
    print(view.column(20.0), view.column(180.0), view.row(10.0), view.is_sideways())
    view.turn(90.0)
    print(view.is_sideways(), flush=True)
    print(view.column(20.0))
"#;

/// What that program prints before the last line stops it.
const FOUND: &str = "\
quarter turns 0
any angle 0 0 0
True 0.0 True
False 0.0 True
True 0.0 True
True 0.0 True
True 0.0 True
80.0 0.0 60.0 False
True
";

/// The program finds nothing wrong, and a column without a height is refused when the view lies
/// sideways.
#[test]
fn a_turned_view_knows_where_the_picture_is() -> io::Result<()> {
    let directory = package("gui-turned", &[("main.byn", TURNED)])?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stdout), FOUND);
    assert!(!output.status.success());
    let said = stderr(&output);
    assert!(
        said.contains("the view is turned: View.at gives column and row"),
        "{said}"
    );
    Ok(())
}

/// Shows a picture of two colours with rulers, and turns it by the keys t, a quarter, s, 30 degrees,
/// and m, which mirrors it. For p it prints what the long lines of the rulers stand at, read from
/// the picture's side of the window.
const RULED: &str = r#"
import gui


def numbers(view: gui.View, rulers: gui.Rulers, seen: Array[u8, 3], is_top: bool) -> list[int]:
    box = rulers.top if is_top else rulers.left
    has_columns = is_top != view.is_sideways()
    found: list[int] = []
    for k in range(int(box.width if is_top else box.height)):
        x = int(box.x) + (k if is_top else 0)
        y = int(box.y) + (0 if is_top else k)
        if seen[y, x, 0] == 0x9E and seen[y, x, 1] == 0xA3:  # the lines of the rulers
            place = view.at(float(x) + 0.5, view.place.y)
            if not is_top:
                place = view.at(view.place.x, float(y) + 0.5)
            found.append(round(place[0] if has_columns else place[1]))
    return found


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Turned", 420, 320)
    photo: Array[u8, 3] = Array.zeros((200, 300, 3), dtype=u8)
    photo[:, :, 1] = 200
    photo[:, :150, 0] = 240
    view = gui.view()
    asked = False
    while ui.frame(wait=20.0):
        for event in ui.events:
            if event.kind == gui.EventKind.KEY_PRESS:
                asked = event.key == "p"
                if event.key == "t":
                    view.turn(90.0)
                elif event.key == "s":
                    view.turn(30.0)
                elif event.key == "m":
                    view.mirror()
                elif event.key == "z":
                    return
        rulers = ui.ruled_canvas("Photo", photo, view)
        if asked:
            asked = False
            print(view.angle, view.mirrored)
            for is_top in [True, False]:
                print(numbers(view, rulers, ui._canvas.pixels, is_top), flush=True)
"#;

/// What it prints, straight, after a quarter turn, upside down and turned by 30 degrees: rows above
/// a picture that lies sideways, and numbers that fall where the picture runs the other way.
const COUNTED: &str = "\
0.0 False
[0, 100, 200, 300]
[0, 100, 200]
90.0 False
[200, 100, 0]
[100, 200]
180.0 True
[0, 100, 200, 300]
[200, 100, 0]
30.0 False
[0, 100, 200]
[100, 200, 300]
";

/// The picture and its rulers follow: the half that was left is above after a quarter turn to the
/// right.
#[test]
fn rulers_count_what_lies_beside_them() -> io::Result<()> {
    let (directory, program) = build("gui-ruled", RULED)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let running = Command::new(program)
        .env("DISPLAY", &screen.name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Turned windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let (left, right) = ([240, 200, 0], [0, 200, 0]);
    assert_eq!(
        wait_for(&screen, [(130, 170), (330, 170)], [left, right])?,
        [left, right]
    );
    screen.act("key p sleep 0.2 key t")?;
    assert_eq!(
        wait_for(&screen, [(229, 70), (229, 270)], [left, right])?,
        [left, right]
    );
    screen.act("key p sleep 0.2 key t key m")?;
    // Turned by a half and mirrored, the picture stands on its head and left stays left.
    assert_eq!(
        wait_for(&screen, [(130, 170), (330, 170)], [left, right])?,
        [left, right]
    );
    screen.act("key p sleep 0.2 key t key t key m key s")?;
    assert_eq!(
        wait_for(&screen, [(150, 120), (310, 220)], [left, right])?,
        [left, right]
    );
    screen.act("key p sleep 0.2 key z")?;
    let output = running.wait_with_output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(String::from_utf8_lossy(&output.stdout), COUNTED);
    Ok(())
}
