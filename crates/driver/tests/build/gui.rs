//! Buttons, sliders, check boxes and text fields (roadmap 4.6.10), used by mouse and keyboard on a
//! screen of the test's own, as `window.rs` makes one.

use super::stderr;
use super::window::{Screen, build};
use std::io;
use std::process::{Command, Stdio};
use std::time::Duration;

/// The colour behind the controls.
const BACKGROUND: [u8; 3] = [246, 246, 248];

/// The colours of the pixels at `places` once they are `expected`, or after ten seconds as they are
/// then.
///
/// A window is on the screen before the program has drawn in it, so a test that clicks waits for
/// the first picture: a click before it is one more thing that the first turn of the loop sees.
pub(super) fn wait_for<const N: usize>(
    screen: &Screen,
    places: [(usize, usize); N],
    expected: [[u8; 3]; N],
) -> io::Result<[[u8; 3]; N]> {
    let mut colors = screen.colors(places)?;
    for _ in 0..500 {
        if colors == expected {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
        colors = screen.colors(places)?;
    }
    Ok(colors)
}

/// Shows every control and prints the program's own variables whenever they changed and no mouse
/// button is down, until Escape.
const CONTROLS: &str = r#"
import gui


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Controls", 420, 300)
    mass = 1.0
    grid = False
    name = "Sun"
    count = 0
    layers = ["a", "b", "c"]
    swatch: Array[u8, 3] = Array.ones((10, 20, 3), dtype=u8)
    held = False
    before = ""
    while ui.frame():
        for event in ui.events:
            if event.kind == gui.EventKind.PRESS:
                held = True
            elif event.kind == gui.EventKind.RELEASE:
                held = False
            elif event.kind == gui.EventKind.KEY_PRESS and event.key == "escape":
                return
        ui.text(f"{name}, {mass:.3f}")
        mass = ui.slider("Mass", mass, 0.0, 10.0)
        grid = ui.check_box("Grid", grid)
        name = ui.text_field("Name", name)
        if ui.button("Reset"):
            mass = 1.0
        ui.beside()
        if ui.button("Add"):
            count += 1
        ui.beside()
        if ui.button("Add"):
            count += 10
        gone = ""
        for layer in layers:
            if ui.button("Delete", key=layer):
                gone = layer.copy()
            ui.beside()
        if gone != "":
            layers = [layer.copy() for layer in layers if layer != gone]
        ui.picture("a swatch", swatch)
        now = f"{mass:.2f} {grid} '{name}' {count} {len(layers)}"
        if now != before and not held:
            print(now)
            before = now
    print("closed")
"#;

/// What that program prints for what the test does.
const USED: &str = "\
1.00 False 'Sun' 0 3
5.90 False 'Sun' 0 3
5.90 True 'Sun' 0 3
5.90 True 'Sun!' 0 3
5.90 True 'Sun' 0 3
5.90 True 'Suxn' 0 3
5.90 True 'ySuxn' 0 3
1.00 True 'ySuxn' 0 3
1.00 True 'ySuxn' 1 3
1.00 True 'ySuxn' 11 3
1.00 True 'ySuxn' 11 2
1.10 True 'ySuxn' 11 2
10.00 True 'ySuxn' 11 2
10.00 False 'ySuxn' 11 2
";

/// Each control answers to the mouse and to the keyboard; two buttons with one label are two; a
/// button deleted from a list does not hand the keyboard to the next; and a press that ends
/// outside a button does nothing.
#[test]
fn controls_answer_to_the_mouse_and_the_keyboard() -> io::Result<()> {
    let (directory, program) = build("gui-controls", CONTROLS)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let running = Command::new(program)
        .env("DISPLAY", &screen.name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Controls windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // Drag the slider and let go below it, turn the grid on, and type in the text field.
    screen.act("mousemove 100 58 mousedown 1 mousemove 130 58 mousemove 160 280 mouseup 1")?;
    screen.act("mousemove 20 94 click 1 mousemove 200 130 click 1")?;
    screen.act("key exclam key BackSpace key Left key x key Home key y")?;
    // Reset, both buttons named Add, then the second layer's Delete, twice.
    screen.act("key Tab key space key Tab key space key Tab key Return")?;
    screen.act("key Tab key Tab key space key space")?;
    // Press a button and leave it before letting go.
    screen.act("mousemove 40 166 mousedown 1 mousemove 400 280 mouseup 1")?;
    // The keyboard's first control is the slider; Shift and Tab go back round to it.
    screen.act("mousemove 100 280 click 1 key Tab key Right key End key Tab key space")?;
    screen.act("mousemove 400 280 key shift+Tab key Escape")?;
    let output = running.wait_with_output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(String::from_utf8_lossy(&output.stdout), USED);
    Ok(())
}

/// The programs of the reference pages for `window` and `gui` build, and the photo editor saves a
/// picture that was painted on.
#[test]
fn the_pages_programs_build_and_the_photo_editor_saves() -> io::Result<()> {
    let pages = [
        include_str!("../../../../docs/reference/window.md"),
        include_str!("../../../../docs/reference/gui.md"),
    ];
    let mut built = Vec::new();
    for page in pages {
        for block in page.split("```python\n").skip(1) {
            let program = block.split("```").next().unwrap_or_default();
            if program.contains("def main()") {
                built.push(build(&format!("gui-page-{}", built.len()), program)?);
            }
        }
    }
    assert_eq!(built.len(), 3);
    let Some((directory, editor)) = built.pop() else {
        return Ok(());
    };
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(editor)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Photo windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    screen
        .act("mousemove 50 120 mousedown 1 mousemove 60 130 mouseup 1 mousemove 30 58 click 1")?;
    let saved = directory.join("edited.png");
    let mut waits = 0;
    while !saved.exists() && waits < 500 {
        std::thread::sleep(Duration::from_millis(20));
        waits += 1;
    }
    // The paint is where the mouse was let go, on the screen too.
    let colors = screen.colors([(60, 130), (208, 230), (300, 330)])?;
    running.kill()?;
    running.wait()?;
    assert!(saved.exists());
    assert_eq!(colors, [[64, 200, 255], [200, 144, 64], [0, 0, 0]]);
    Ok(())
}

/// Shows a check box that is on, and ends once a letter was typed.
const LOOKS: &str = r#"
import gui


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Looks", 200, 100)
    while ui.frame(wait=20.0):
        ui.check_box("Grid", True)
        ui.button("Go")
        if len(ui.events) > 0 and ui.events[-1].kind == gui.EventKind.TEXT:
            ui.beside()
            ui.text("typed")
            for control in ui.controls:
                print(control.role, control.label, control.value, control.focused)
            print(ui.controls[1].box.y, flush=True)
            return
"#;

/// The controls are on the screen in their colours, and the list a screen reader will need says
/// what each is.
#[test]
fn controls_are_drawn_and_described() -> io::Result<()> {
    let (directory, program) = build("gui-looks", LOOKS)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let running = Command::new(program)
        .env("DISPLAY", &screen.name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Looks windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // The first turn of the loop is on the screen once its background is.
    let places = [(190, 90), (12, 16), (12, 50), (190, 5)];
    let mut colors = screen.colors(places)?;
    for _ in 0..200 {
        if colors[0] != [0, 0, 0] {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
        colors = screen.colors(places)?;
    }
    screen.act("key Tab key Tab key a")?;
    let output = running.wait_with_output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    let background = [246, 246, 248];
    let on = [38, 102, 204];
    assert_eq!(colors, [background, on, [224, 226, 231], background]);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Role.CHECK_BOX Grid on False\nRole.BUTTON Go  True\nRole.TEXT typed  False\n44.0\n"
    );
    Ok(())
}

/// Shows a text field and says how high the window is for each letter typed, until it is `z`.
const SIZES: &str = r#"
import gui


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Sizes", 200, 100)
    name = "a name too long for its field, so it is cut at both ends of it"
    while ui.frame(wait=20.0):
        name = ui.text_field("Name", name)
        ui.button("Go")
        for event in ui.events:
            if event.kind == gui.EventKind.TEXT:
                print(ui.view.height, flush=True)
                if event.text == "z":
                    return
"#;

/// A window smaller than its controls draws the part that fits, and one that shrank and grew
/// back before the program looked is drawn whole again.
#[test]
fn a_window_of_any_size_is_drawn() -> io::Result<()> {
    let (directory, program) = build("gui-sizes", SIZES)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("DISPLAY", &screen.name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Sizes windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    for size in ["200 24", "60 100", "1 1", "200 100"] {
        screen.act(&format!("search --name Sizes windowsize {size}"))?;
        screen.act("key a")?;
    }
    let signal = |name: &str| {
        let process = running.id().to_string();
        Command::new("kill").args([name, &process]).status()
    };
    // The program sleeps through both changes.
    assert!(signal("-STOP")?.success());
    screen.act("search --name Sizes windowsize 200 20 windowsize 200 100")?;
    assert!(signal("-CONT")?.success());
    let colors = wait_for(&screen, [(190, 90), (190, 5)], [BACKGROUND; 2])?;
    if running.try_wait()?.is_none() {
        screen.act("key z")?;
    }
    let output = running.wait_with_output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(output.stdout, b"24\n100\n1\n100\n100\n");
    assert_eq!(colors, [BACKGROUND; 2]);
    Ok(())
}

/// A list, a picture larger than its place, and letters with accents. Prints what each holds after
/// every key, until it is `z`.
const LARGE: &str = r#"
import gui


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Large", 420, 220)
    photo: Array[u8, 3] = Array.zeros((1000, 2000, 3), dtype=u8)
    photo[500:, 1000:, 0] = 200
    view = gui.view()
    rows = [f"row {k}" for k in range(20)]
    chosen = -1
    while ui.frame(wait=20.0):
        chosen = ui.list_box("Rows", rows, chosen, 100.0, 100.0)
        ui.text("éßŁő—")
        ui.text("Щ")
        ui.column()
        ui.canvas("Photo", photo, view)
        for event in ui.events:
            if event.kind == gui.EventKind.KEY_PRESS:
                middle = f"{view.column(216.0):.1f} {view.row(108.0):.1f}"
                print(chosen, f"{view.zoom:.4f} {middle}", flush=True)
                if event.key == "z":
                    place = view.place
                    print(place.x, place.y, place.width, place.height)
                    print(ui.controls[0].value, f"{ui.controls[1].box.width:.2f}")
                    return
"#;

/// What that program prints for what the test does: the chosen row, the zoom, and the column and
/// row of the picture under the point (216, 108). The canvas is 296 by 204 pixels.
const FOLLOWED: &str = "\
1 0.1480 675.7 486.5
4 0.1480 675.7 486.5
5 0.1480 675.7 486.5
5 0.1480 675.7 486.5
5 0.1480 675.7 486.5
5 0.2313 675.7 489.2
5 0.2313 675.7 489.2
5 0.2313 675.7 550.3
5 0.2313 589.2 550.3
5 0.2313 589.2 550.3
116.0 8.0 296.0 204.0
row 5 47.87
";

/// A click chooses a row and the wheel scrolls to others; the wheel moves and zooms the picture
/// about the mouse; and accented letters have their own widths.
#[test]
fn a_list_and_a_large_picture_follow_the_mouse() -> io::Result<()> {
    let (directory, program) = build("gui-large", LARGE)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let running = Command::new(program)
        .env("DISPLAY", &screen.name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Large windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // The second row, then the wheel one step, which is three rows, and the same place again.
    screen.act("mousemove 40 45 click 1 key a click 5 click 1 key a key Down key a")?;
    // Enlarge twice by a quarter about the point (216, 108), whose column stays; its row moves, as
    // the picture reaches the top of its place. Scroll to the end, and drag 20 pixels to the right.
    screen.act("mousemove 216 108 keydown ctrl click 4 click 4 key a keyup ctrl key a")?;
    screen.act("click 5 key a mousedown 2 mousemove 236 108 mouseup 2 key a key z")?;
    let output = running.wait_with_output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(String::from_utf8_lossy(&output.stdout), FOLLOWED);
    Ok(())
}

/// Asks for a file twice, starting in folders named in two ways, and prints the paths; then what
/// a view and a list make of numbers that no mouse on this screen gives.
const ASKED: &str = r#"
import gui


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Asked", 420, 320)
    for folder in ["sub/inner", "sub/../sub"]:
        path = gui.open_file(ui, folder=folder)
        print("none" if path is None else path, flush=True)
    view = gui.view()
    view.zoom = 1.0
    view.place = gui.Box(0.0, 0.0, 100.0, 100.0)
    for factor in [1.02, 1.02, 0.9, 0.99]:
        view._zoom_about(5.0, 5.0, factor)
        print(f"{view.zoom:.4f}")
    ui.frame()
    print(ui.list_box("Rows", ["a", "b"], -7), ui.list_box("Rows", ["a", "b"], 7))
"#;

/// Up leaves a folder given by a part of its path; a step that touches life size stops there and a
/// small one leaves it; and a list has no row below the first or after the last.
#[test]
fn a_dialog_goes_up_from_a_folder_named_in_part() -> io::Result<()> {
    let (directory, program) = build("gui-asked", ASKED)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let whole = directory.canonicalize()?;
    std::fs::create_dir_all(whole.join("sub/inner"))?;
    std::fs::write(whole.join("top.txt"), "")?;
    let running = Command::new(program)
        .current_dir(&whole)
        .env("DISPLAY", &screen.name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Asked windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // The Up button is the first control: Home would stay in the text, so Tab goes round to it.
    screen.act("key shift+Tab key shift+Tab key space key space")?;
    screen.act("key Tab key Tab type top.txt")?;
    screen.act("key Return")?;
    screen.act("key shift+Tab key shift+Tab key space key Tab key Tab type top.txt")?;
    screen.act("key Return")?;
    let output = running.wait_with_output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    let path = whole.join("top.txt");
    let expected = format!(
        "{0}\n{0}\n1.0200\n1.0404\n1.0000\n0.9900\n-1 1\n",
        path.display()
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
    Ok(())
}

/// A stroke that something interrupts: the keyboard, a new size, another window or a dialog. The
/// example editor goes on, draws no line to a corner, and holds no brush that no button holds.
#[test]
fn the_example_photo_editor_survives_interrupted_strokes() -> io::Result<()> {
    let source = include_str!("../../../../docs/examples/photo_editor.byn");
    let (directory, program) = build("gui-interrupted", source)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // Tab to the slider and change it, change the window's size, and give the keyboard away.
    screen.act("mousemove 500 400 mousedown 1 key Tab key Tab key Tab key Tab key Right")?;
    screen.act("search --name Baryon windowsize 1100 718")?;
    // A program that is stopped gets all of it at once, as a slow one does.
    let identifier = running.id().to_string();
    let signal = |name: &str| Command::new("kill").args([name, &identifier]).status();
    signal("-STOP")?;
    screen.act("windowfocus 1 sleep 0.2 mousemove 600 400 sleep 0.2 mouseup 1")?;
    signal("-CONT")?;
    screen.act("search --name Baryon windowfocus --sync")?;
    let places = [(500, 400), (600, 400), (400, 250)];
    let stroke = [255, 208, 96];
    let sky = |colors: [[u8; 3]; 3]| colors[1] != stroke && colors[2] != stroke;
    // A dot that shows has everything before it behind it.
    screen.act("mousemove 620 250 click 1")?;
    wait_for(&screen, [(620, 250)], [stroke])?;
    let interrupted = screen.colors(places)?;
    // Escape leaves the dialog, after the button came up in it.
    screen.act("mousemove 500 450 mousedown 1 key ctrl+s mouseup 1 key Escape")?;
    screen.act("mousemove 600 450 mousemove 600 400 mousemove 620 300 click 1")?;
    // Escape and the click may come in one turn, which shows the dialog once more, dot and all, so
    // the stroke that lay behind the dialog must show too.
    wait_for(&screen, [(620, 300), places[0]], [stroke; 2])?;
    let after = screen.colors(places)?;
    // The same with the picture saved and opened again.
    screen.act("key ctrl+s key Return")?;
    screen.act("mousemove 500 400 mousedown 1 key ctrl+o mouseup 1 type picture.png")?;
    screen.act("key Return mousemove 520 400 sleep 0.5")?;
    let ended = running.try_wait()?;
    running.kill()?;
    running.wait()?;
    assert_eq!(ended, None);
    assert_eq!((interrupted[0], after[0]), (stroke, stroke));
    assert!(sky(interrupted), "{interrupted:?}");
    assert!(sky(after), "{after:?}");
    Ok(())
}

/// The example editor paints, takes a stroke back, saves under a name typed in its dialog, and
/// opens the file again.
#[test]
fn the_example_photo_editor_paints_and_saves() -> io::Result<()> {
    let source = include_str!("../../../../docs/examples/photo_editor.byn");
    let (directory, program) = build("gui-photo-editor", source)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .env("LC_ALL", "C.UTF-8")
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    screen.act("mousemove 400 300 mousedown 1 mousemove 500 300 mouseup 1")?;
    screen.act("mousemove 400 350 mousedown 1 mousemove 500 350 mouseup 1 key ctrl+z")?;
    screen.act("key ctrl+s key Home key 7 key Return")?;
    let saved = directory.join("7picture.png");
    let mut waits = 0;
    while !saved.exists() && waits < 500 {
        std::thread::sleep(Duration::from_millis(20));
        waits += 1;
    }
    // Open it: the first stroke is part of the picture now, so there is no stroke to take back.
    screen.act("key ctrl+o type 7picture.png")?;
    screen.act("key Return key ctrl+z")?;
    screen.act("mousemove 400 400 mousedown 1 mousemove 500 400 mouseup 1")?;
    let places = [(450, 400), (450, 300), (450, 350)];
    let expected = [[255, 208, 96], [255, 208, 96], [17, 27, 72]];
    let colors = wait_for(&screen, places, expected)?;
    running.kill()?;
    running.wait()?;
    assert!(saved.exists());
    assert_eq!(colors, expected);
    Ok(())
}
