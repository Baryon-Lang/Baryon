//! Typing on the picture of the example photo editor, and its bold, italic and centred texts
//! (`docs/examples/photo_editor`, roadmap 4.8.204).

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::photo_editor_guides::hide_rulers;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// What the program below prints: the fonts of a family that are plain, bold, italic and both, and
/// how many of 17 places for the cursor touch no letter and are found again; and the lines of a box,
/// and where up and down lead in them.
const STANDS: &str = "\
[''] ['', 'DejaVuSans-Bold', 'DejaVuSans-Oblique', 'DejaVuSans-BoldOblique']
['DejaVuSans'] ['DejaVuSans', 'DejaVuSans-Bold', 'DejaVuSans-Oblique', 'DejaVuSans-BoldOblique']
['DejaVuSansMono'] ['DejaVuSansMono', 'DejaVuSansMono-Bold', None, None]
['Inter-Light'] ['Inter-Regular', 'Inter-Bold', 'Inter-Italic', None]
['My-Own-Font-Bold'] [None, 'My-Own-Font-Bold', None, None]
True False True
True left 17 17 (33, 27, 109, 214) 113 176 20.0
True center 17 17 (33, 27, 109, 214) 113 176 20.0
True right 17 17 (33, 27, 109, 214) 113 176 20.0
False left 17 17 (33, 27, 109, 184) 113 146 20.0
False center 17 17 (33, 27, 109, 184) 113 146 20.0
False right 17 17 (33, 27, 109, 184) 113 146 20.0
3
['a word', 'that', 'breaks'] 11 7
0 18
True False
4 True False [(5.0, 105.0, 5.0, 15.0), (5.0, 15.0, 65.0, 15.0), (65.0, 15.0, 65.0, 105.0), \
(65.0, 105.0, 5.0, 105.0)]
";

/// The cursor stands between the letters that the library draws, in every line and however the
/// lines lie, and a click finds the place again. Bold and italic letters are those of the family.
#[test]
fn the_example_photo_editor_finds_places_in_a_text() -> io::Result<()> {
    let main = r#"
from images import Image
from images.editing import Editor, Text
from lettering import Lettering, is_bold, is_slanted, styled


def inked(editor: Editor, box: tuple[f64, f64, f64, f64]) -> bool:
    """Whether a letter covers a pixel of the column where a cursor stands."""
    column = round(box[0])
    for row in range(round(box[1]), round(box[3])):
        if editor.flat[row, column, 0] > u8(60):
            return True
    return False


def main() -> Raises[None, OSError | ValueError]:
    fonts = [
        "DejaVuSans", "DejaVuSans-Bold", "DejaVuSans-BoldOblique", "DejaVuSans-ExtraLight",
        "DejaVuSans-Oblique", "DejaVuSansMono", "DejaVuSansMono-Bold", "Inter-Bold", "Inter-Italic",
        "Inter-Light", "Inter-Regular", "Inter-SemiBold", "My-Own-Font-Bold",
    ]
    for name in ["", "DejaVuSans", "DejaVuSansMono", "Inter-Light", "My-Own-Font-Bold"]:
        found = [styled(fonts, name, bold, slant) for bold, slant in [
            (False, False), (True, False), (False, True), (True, True)
        ]]
        print([name.copy()], found)
    print(is_bold("Inter-SemiBold"), is_bold("BoldFace"), is_slanted("DejaVuSans-BoldOblique"))

    # Between two letters l the cursor touches neither, in every line and however lines lie.
    for as_gimp in [True, False]:
        for align in ["left", "center", "right"]:
            editor = Editor.from_image(Image.new("RGB", (400, 260), "black"))
            text = Text("l l l\nl\n\nl l l l", 40.0, at=(30, 20), align=align.copy(), as_gimp=as_gimp)
            editor.add_text(text)
            letters = Lettering.of(text)
            clear, near = 0, 0
            for place in range(17):
                line = letters.cursor(place)
                clear += int(not inked(editor, line))
                near += int(letters.nearest((line[0] + 1.0, line[1] + 10.0)) == place)
            box = editor.layers[editor.chosen].image.getbbox()
            left, last = letters.cursor(0), letters.cursor(99)
            print(as_gimp, align, clear, near, box, round(last[0]), round(last[1]), left[1])
    print(Lettering.of(Text("ab\ncd", 20.0)).nearest((-50.0, 900.0)))

    # In a box, up and down go from one line that broke by itself to the next, as near as can be.
    boxed = Lettering.of(Text("a word that breaks", 20.0, at=(5, 5), box=(90, 60)))
    print([line.text.copy() for line in boxed.lines], boxed.beyond(4, 1), boxed.beyond(12, -1))
    print(boxed.beyond(3, -1), boxed.beyond(15, 1))
    print(boxed.covers((94.0, 64.0)), boxed.covers((96.0, 9.0)))

    # A turned text finds its places where they show, and its box has turned sides.
    turned = Lettering.of(
        Text("a word that breaks", 20.0, at=(5, 105), box=(90, 60), matrix=(0.0, 1.0, -1.0, 0.0))
    )
    near = 0
    for place in [0, 3, 8, 14]:
        a, b, c, d = turned.cursor(place)
        near += int(turned.nearest((0.5 * (a + c), 0.5 * (b + d) - 1.0)) == place)
    print(near, turned.covers((64.0, 16.0)), turned.covers((66.0, 90.0)), turned.sides())
"#;
    let mut files = EDITOR.to_vec();
    files.retain(|(name, _)| *name != "main.byn");
    files.push(("main.byn", main));
    let directory = package("photo-lettering", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), STANDS);
    Ok(())
}

/// After a click in the picture, what is typed takes the place of the new text's words; Enter
/// begins a line, the arrow up goes back to the one before, a click puts the cursor between two
/// letters, Letters apart moves them away from each other, and after Escape the keys take up tools
/// again.
#[test]
fn the_example_photo_editor_types_on_the_picture() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-typing", EDITOR)?;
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
    hide_rulers(&screen)?;
    // In the stems of the first two letters l of each line, and a place for the brush.
    let places = [(462, 270), (488, 270), (462, 373), (488, 373), (600, 440)];
    let sky = screen.colors(places)?;
    let yellow = [255, 208, 96];
    screen.act("mousemove 100 341 click 1 mousemove 100 94 click 1")?;
    screen.act("key ctrl+a type 150")?;
    for (action, shows) in [
        (
            "mousemove 450 200 click 1 type l",
            [true, false, false, false, false],
        ),
        ("key Return type l", [true, false, true, false, false]),
        ("key Up type l", [true, true, true, false, false]),
        (
            "mousemove 475 373 click 1 type l",
            [true, true, true, true, false],
        ),
        // Letters apart, below the list of fonts, and back.
        (
            "mousemove 170 166 click 1 key ctrl+a type 90",
            [true, false, true, false, false],
        ),
        ("key ctrl+a type 0", [true, true, true, true, false]),
        (
            "mousemove 445 270 click 1 key Delete",
            [true, false, true, true, false],
        ),
        (
            "key Escape key p mousemove 600 440 click 1",
            [true, false, true, true, true],
        ),
    ] {
        screen.act(action)?;
        let expected = std::array::from_fn(|k| if shows[k] { yellow } else { sky[k] });
        let found = wait_for(&screen, places, expected)?;
        assert_eq!(found, expected, "after {action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// A pull with Write makes a box in which the letters go on in a second line, and a pull of its
/// lower right corner makes it wide enough for one.
#[test]
fn the_example_photo_editor_writes_in_a_box() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-box", EDITOR)?;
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
    hide_rulers(&screen)?;
    // In the stems of the first two letters l of each line.
    let places = [(462, 270), (488, 270), (462, 373), (488, 373)];
    let sky = screen.colors(places)?;
    let yellow = [255, 208, 96];
    screen.act("mousemove 100 341 click 1 mousemove 100 94 click 1")?;
    screen.act("key ctrl+a type 150")?;
    for (action, shows) in [
        (
            "mousemove 450 200 mousedown 1 mousemove 480 300 mousemove 510 450 mouseup 1 type llll",
            [true, true, true, true],
        ),
        (
            "mousemove 510 450 mousedown 1 mousemove 560 455 mousemove 620 460 mouseup 1",
            [true, true, false, false],
        ),
    ] {
        screen.act(action)?;
        let expected = std::array::from_fn(|k| if shows[k] { yellow } else { sky[k] });
        let found = wait_for(&screen, places, expected)?;
        assert_eq!(found, expected, "after {action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// The boxes U and S put a line under the letters and one through them, and for a selected letter
/// alone they take one away. Letters apart is for that letter then too.
#[test]
fn the_example_photo_editor_puts_lines_under_letters() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-lines", EDITOR)?;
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
    hide_rulers(&screen)?;
    // Between the two letters l, below the first and the second, and where the second goes later.
    let places = [(480, 266), (463, 291), (489, 291), (499, 250)];
    let sky = screen.colors(places)?;
    let yellow = [255, 208, 96];
    screen.act("mousemove 100 341 click 1 mousemove 100 94 click 1")?;
    screen.act("key ctrl+a type 150")?;
    for (action, shows) in [
        ("mousemove 450 200 click 1 type ll", [false; 4]),
        ("mousemove 238 130 click 1", [false, true, true, false]),
        ("mousemove 284 130 click 1", [true, true, true, false]),
        (
            "mousemove 495 250 click 1 key shift+Left mousemove 238 130 click 1",
            [true, true, false, false],
        ),
        (
            "mousemove 170 166 click 1 key ctrl+a type 40",
            [true, true, false, true],
        ),
    ] {
        screen.act(action)?;
        let expected = std::array::from_fn(|k| if shows[k] { yellow } else { sky[k] });
        let found = wait_for(&screen, places, expected)?;
        assert_eq!(found, expected, "after {action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}
