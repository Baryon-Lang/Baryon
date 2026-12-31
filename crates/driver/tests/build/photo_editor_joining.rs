//! Two pictures in one, in the example photo editor (`docs/examples/photo_editor`, roadmap
//! 4.8.198): a file opened as a layer, and what is pasted into its mask or taken from its
//! brightness. And the many pictures of one file (roadmap 4.8.221), and what of a file is not
//! kept (roadmap 4.8.226).

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// A BMP file of 1200 by 800 pixels, as large as the picture that the editor begins with: white in
/// its first 240 columns and black in the others.
fn two_parts() -> Vec<u8> {
    let (columns, rows) = (1200_u32, 800_u32);
    let mut data = b"BM".to_vec();
    for number in [54 + 3 * columns * rows, 0, 54, 40, columns, rows] {
        data.extend(number.to_le_bytes());
    }
    data.extend([1, 0, 24, 0]);
    data.extend([0; 24]);
    for _ in 0..rows {
        data.extend(vec![255; 720]);
        data.extend(vec![0; 2880]);
    }
    data
}

/// A mask of the layer's own picture, pasted or made of its brightness, shows the layer where it is
/// white and what lies below where it is black, and each is one step.
#[test]
fn the_example_photo_editor_joins_two_pictures() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-joining", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    std::fs::write(directory.join("parts.bmp"), two_parts())?;
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let places = [(420, 380), (630, 380)];
    let [_, night] = screen.colors(places)?;
    let (white, black) = ([255; 3], [0; 3]);
    let steps = [
        // File, Open as layer.
        (
            "mousemove 36 22 click 1 sleep 0.2 mousemove 60 169 click 1",
            [white; 2],
        ),
        ("type parts.bmp", [white; 2]),
        ("key Return", [white, black]),
        // Layer, Add mask, and then what was copied goes into the mask.
        (
            "key ctrl+c mousemove 204 22 click 1 mousemove 204 169 click 1 sleep 0.3 key ctrl+v",
            [white, night],
        ),
        ("key ctrl+z", [white, black]),
        // Without the mask, Layer, Mask by brightness, the last row, which lies below the screen.
        (
            "key ctrl+z sleep 0.3 mousemove 204 22 click 1 sleep 0.2 \
             search --name Baryon windowmove 0 -240 sleep 0.3 mousemove 204 289 click 1 \
             search --name Baryon windowmove 0 0",
            [white, night],
        ),
        ("key ctrl+z", [white, black]),
        ("key ctrl+z", [night; 2]),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        let found = wait_for(&screen, places, expected)?;
        // The sky is not the same in both places, so only the second one is compared with it.
        if expected == [night; 2] {
            assert_eq!(found[1], night, "after {action}");
        } else {
            assert_eq!(found, expected, "after {action}");
        }
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// A file of Photoshop with something that the editor does not keep: its metadata.
const DESCRIBED: &[u8] = include_bytes!("../fixtures/photoshop/blendmodes.psd");

/// Not kept, the last row of the File menu, shows a list of what the file held in place of the
/// picture, and Escape goes back.
#[test]
fn the_example_photo_editor_lists_what_is_not_kept() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-not-kept", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    std::fs::write(directory.join("blendmodes.psd"), DESCRIBED)?;
    let mut running = Command::new(program)
        .arg("blendmodes.psd")
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // The menu can be on the screen before the picture is.
    let place = [(420, 300)];
    let picture = [[102; 3]];
    assert_eq!(wait_for(&screen, place, picture)?, picture);
    // The first row, once it is chosen, is blue before its words.
    screen.act("mousemove 33 22 click 1 key End key Return")?;
    let list = wait_for(&screen, place, [[255; 3]])?;
    screen.act("mousemove 600 58 click 1")?;
    let blue = [[38, 102, 204]];
    let row = wait_for(&screen, [(12, 58)], blue)?;
    screen.act("key Escape")?;
    let back = wait_for(&screen, place, picture)?;
    running.kill()?;
    running.wait()?;
    assert_eq!((list, row, back), ([[255; 3]], blue, picture));
    Ok(())
}

/// Every picture of an animation is on a layer of its own, one that breaks off says that only its
/// first picture opens, and a file of one picture opens as before. The name of a GIF file is
/// proposed for saving only while the picture has an animation, whose layers are all saved.
#[test]
fn the_example_photo_editor_opens_an_animation() -> io::Result<()> {
    let main = r#"
from images import Image
from pictures import Pictures, opened, said_of


def main() -> Raises[None, OSError | ValueError]:
    frames = [Image.new("RGB", (40, 30), color) for color in ["red", "lime", "blue"]]
    Image.save_all("moving.gif", frames)
    frames[1].save("still.gif")
    whole = Array.fromfile("moving.gif", u8)
    whole[0 : len(whole) - 20].copy().tofile("broken.gif")
    for name in ["moving.gif", "still.gif", "broken.gif"]:
        editor = opened(name)
        print(name, [layer.name.copy() for layer in editor.layers], editor.flat[5, 5, :])
        print(f"  {said_of(editor)}")
        print(f"  {Pictures.first(name).name_to_save(editor)}")
    for name in ["contours.psd", "adjustment_clipping.psd"]:
        editor = opened(name)
        print(said_of(editor), editor.is_simplified, len(editor.left_out), editor.left_out[0])
"#;
    let files: Vec<_> = std::iter::once(("main.byn", main))
        .chain(
            EDITOR
                .iter()
                .copied()
                .filter(|(name, _)| ["pictures.byn", "playing.byn", "squares.byn"].contains(name)),
        )
        .collect();
    let directory = package("photo-animation", &files)?;
    let contours = include_bytes!("../fixtures/photoshop/contours.psd");
    std::fs::write(directory.join("contours.psd"), contours)?;
    let clipped = include_bytes!("../fixtures/photoshop/adjustment_clipping.psd");
    std::fs::write(directory.join("adjustment_clipping.psd"), clipped)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).current_dir(&*directory).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "\
moving.gif ['Picture 1 (100ms) (replace)', 'Picture 2 (100ms) (replace)', \
         'Picture 3 (100ms) (replace)'] [  0   0 255]
  3 pictures, a layer each.
  moving.gif
still.gif ['Picture', 'Paint 1'] [  0 255   0]
  
  picture.png
broken.gif ['Picture 1', 'Paint 1'] [255   0   0]
  Only its first picture opens.
  picture.png
Some looks different: see File. True 1 a gradient that is not aligned with the layer, which changes \
         it, of layer \"Test caption\"
Some is not kept: see File. True 2 the fill, which is kept as pixels, of layer \"Gradient \
         Fill 1\"
"
    );
    Ok(())
}
