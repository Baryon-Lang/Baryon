//! What the example photo editor asks before it saves a PNG file (`docs/examples/photo_editor`,
//! roadmap 4.8.163), the colours of its table (roadmap 4.8.230), the `OpenEXR` files that it opens
//! and saves (roadmap 4.8.10.30), and what a person writes about a picture (roadmap 4.8.10.35).

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;
use std::time::Duration;

/// The colour of an open menu and of an empty list.
const WHITE: [u8; 3] = [255; 3];

/// A PNG file saved with 16 colours has a palette, one in greys has one channel, and the next with
/// all colours has three. The picture in the window stays as it is.
#[test]
fn the_example_photo_editor_saves_few_colours() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-few-colours", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(305, 440)], [BACKGROUND])?;
    let place = [(500, 300)];
    let night = screen.colors(place)?;
    let list = "mousemove 120 58 click 1 sleep 0.2";
    // The name, how to get to the colours in the list, and the kind of pixel in the file.
    let files = [
        (
            "3",
            format!("{list} {} key Return", "key Down ".repeat(4)),
            3,
        ),
        ("4", format!("{list} {} key Return", "key Up ".repeat(3)), 0),
        ("5", format!("{list} key Up key Return"), 2),
    ];
    for (key, choice, kind) in files {
        screen.act(&format!(
            "key ctrl+s sleep 0.3 key ctrl+a key {key} period p n g Return sleep 0.5 {choice} \
             sleep 0.5 mousemove 36 94 click 1"
        ))?;
        let saved = directory.join(format!("{key}.png"));
        let mut waits = 0;
        while !saved.exists() && waits < 500 {
            std::thread::sleep(Duration::from_millis(20));
            waits += 1;
        }
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(std::fs::read(saved)?[25], kind, "the file {key}");
        assert_eq!(wait_for(&screen, place, night)?, night);
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// A PNG file saved with five colours, a number that a person types. A click on the second square
/// puts red in place of that colour, one on the picture green in place of the colour there, and the
/// file has both, and five colours still.
#[test]
fn the_example_photo_editor_changes_colours_of_a_palette() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-palette", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(305, 440)], [BACKGROUND])?;
    screen.act(&format!(
        "key ctrl+s sleep 0.3 key ctrl+a key 3 period p n g Return sleep 0.5 \
         mousemove 120 58 click 1 sleep 0.2 {} key Return sleep 0.5 \
         mousemove 280 58 click 1 key ctrl+a key 5 sleep 0.5 mousemove 26 157 click 1 sleep 0.3 \
         mousemove 150 58 click 1 key ctrl+a key r e d Return",
        "key Down ".repeat(5)
    ))?;
    let red = [(26, 157)];
    assert_eq!(wait_for(&screen, red, [[255, 0, 0]])?, [[255, 0, 0]]);
    let place = [(300, 180)];
    screen.act(
        "mousemove 300 180 click 1 sleep 0.3 mousemove 150 58 click 1 key ctrl+a \
         key l i m e Return",
    )?;
    assert_eq!(wait_for(&screen, place, [[0, 255, 0]])?, [[0, 255, 0]]);
    screen.act("mousemove 36 94 click 1")?;
    let saved = directory.join("3.png");
    let mut waits = 0;
    while !saved.exists() && waits < 500 {
        std::thread::sleep(Duration::from_millis(20));
        waits += 1;
    }
    std::thread::sleep(Duration::from_millis(200));
    let file = std::fs::read(saved)?;
    let table = file
        .windows(4)
        .position(|name| name == b"PLTE")
        .ok_or_else(|| io::Error::other("the file has no table of colours"))?;
    assert_eq!(&file[table - 4..table], [0, 0, 0, 15]);
    let colors: Vec<_> = file[table + 4..table + 19].chunks(3).collect();
    assert!(colors.contains(&&[255, 0, 0][..]), "{colors:?}");
    assert!(colors.contains(&&[0, 255, 0][..]), "{colors:?}");
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// What the program below prints: how a picture of light is opened, its red on the screen, and that
/// it is saved as it was.
const LIGHT: &str = "\
RGBA;F [[  0 137 188 225]
 [  0 137 188 255]]
(2, 4, 3) True
RGB;F 0.21586053
Saved. Fog
Saved, with the place where it was taken. Bergen
['DSC_1.JPG', 'a.psb', 'picture.png']
2 3
[1.  0.3]
";

/// Light opened from an `OpenEXR` file and saved again is the same, also what is brighter than
/// white.
/// It shows as sRGB in between, and a picture of 8 bits is saved as light too. A file with layers
/// keeps all of the caption, and the editor says when that names a place. One of Photoshop's large
/// files opens with its highest layer chosen, and a paste into a mask leaves the rest of it alone.
#[test]
fn the_example_photo_editor_opens_and_saves_light() -> io::Result<()> {
    let main = r##"
from exchange import into_mask
from export import light_of, save_whole
from images import Image
from images.captions import Caption
from images.editing import Editor
from images.selections import Selection
from pictures import Pictures, opened


def main() -> Raises[None, OSError | ValueError]:
    light: Array[f32, 3] = Array.zeros((2, 4, 3), f32)
    for column in range(4):
        light[:, column, :] = f32(column) * 0.25
    light[1, 3, :] = f32(12.0)
    Image.fromarray(light).save("lamp.exr")
    editor = opened("lamp.exr")
    print(editor.mode, editor.flat[:, :, 0])
    light_of(editor).save("again.exr")
    again = Image.open("again.exr").to_array(f32)
    print(again.shape, abs(again - light).max() < f32(0.00001))
    small = Editor.from_image(Image.new("RGB", (4, 4), "#808080"))
    print(light_of(small).mode, light_of(small).to_array(f32)[0, 0, 0])
    small.caption = Caption(title="Fog")
    print(save_whole(small, "fog.xcf"), Editor.open("fog.xcf").caption.title)
    small.caption.city = "Bergen"
    print(save_whole(small, "fog.psd"), Editor.open("fog.psd").caption.city)
    names = ["DSC_1.JPG", "a.psb", "Night sky"]
    print([Pictures.first(name).name_to_save(small) for name in names])
    small.add_layer("Upper")
    small.choose(0)
    small.save("fog.psb")
    print(opened("fog.psb").chosen, len(small.layers))
    small.add_mask(Selection.from_array(Array.fill((4, 4), f32(0.3))))
    into_mask(small, Image.new("RGBA", (1, 1), "#ffffff"), (0, 0))
    match small.mask():
        case Selection() as mask:
            print(mask.to_array()[0, 0:2])
        case None:
            print("no mask")
"##;
    let files: Vec<_> = std::iter::once(("main.byn", main))
        .chain(EDITOR.iter().copied().filter(|(name, _)| {
            [
                "colors.byn",
                "exchange.byn",
                "export.byn",
                "indexed.byn",
                "pictures.byn",
                "playing.byn",
                "profiling.byn",
                "squares.byn",
            ]
            .contains(name)
        }))
        .collect();
    let directory = package("photo-light", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).current_dir(&*directory).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), LIGHT);
    Ok(())
}

/// A title and an author typed in the window go into the PNG file saved next, and the city does not
/// while nobody asks for the place.
#[test]
fn the_example_photo_editor_writes_a_title() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-title", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(305, 440)], [BACKGROUND])?;
    let place = [(500, 300)];
    let night = screen.colors(place)?;
    screen.act("mousemove 36 22 click 1")?;
    // The menu, then the dialog, before a click or a key is meant for it.
    assert_eq!(wait_for(&screen, [(130, 75)], [WHITE])?, [WHITE]);
    screen.act("mousemove 60 121 click 1")?;
    assert_eq!(wait_for(&screen, place, [BACKGROUND])?, [BACKGROUND]);
    screen.act("key Tab type Evening")?;
    screen.act("key Tab Tab Tab type Ada")?;
    screen.act("key Tab Tab Tab Tab type Bergen")?;
    screen.act("key Return")?;
    assert_eq!(wait_for(&screen, place, night)?, night);
    screen.act("key ctrl+s")?;
    assert_eq!(wait_for(&screen, [(500, 90)], [WHITE])?, [WHITE]);
    screen.act("key Return")?;
    assert_eq!(wait_for(&screen, [(500, 90)], [BACKGROUND])?, [BACKGROUND]);
    screen.act("key Return")?;
    let saved = directory.join("picture.png");
    let mut waits = 0;
    while !saved.exists() && waits < 500 {
        std::thread::sleep(Duration::from_millis(20));
        waits += 1;
    }
    std::thread::sleep(Duration::from_millis(200));
    let file = std::fs::read(saved)?;
    let text = String::from_utf8_lossy(&file);
    let found = ["Evening", "Ada", "Bergen"].map(|word| text.contains(word));
    assert_eq!(found, [true, true, false]);
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// What the program below prints: the texts as a person sees them, whether one changed, and the
/// caption then.
const CAPTION: &str = "\
Example, Ada; Bob | fog, sea
False ['Example, Ada', 'Bob'] ['fog', 'sea'] NO 4
True ['Bob'] ['fog', 'sea'] NO 4
True ['Bob'] ['fog', 'harbour'] | Sweden 4
";

/// The texts of the window go into a caption and leave its other fields alone, but for the letters
/// of a country that is no longer the one named.
#[test]
fn the_example_photo_editor_changes_a_caption() -> io::Result<()> {
    let main = r#"
from captions import Captioning
from images.captions import Caption


def main():
    caption = Caption(
        creators=["Example, Ada", "Bob"], keywords=["fog", "sea"], country="Norway",
        country_code="NO", rating=4,
    )
    texts = Captioning.of(caption)
    print(texts.creators, "|", texts.keywords)
    is_changed = texts.put_into(caption)
    print(is_changed, caption.creators, caption.keywords, caption.country_code, caption.rating)
    texts.creators = " Bob ;"
    is_changed = texts.put_into(caption)
    print(is_changed, caption.creators, caption.keywords, caption.country_code, caption.rating)
    texts.keywords = "fog,, harbour"
    texts.country = "Sweden"
    is_changed = texts.put_into(caption)
    print(
        is_changed, caption.creators, caption.keywords, caption.country_code + "|", caption.country,
        caption.rating,
    )
"#;
    let files: Vec<_> = std::iter::once(("main.byn", main))
        .chain(
            EDITOR
                .iter()
                .copied()
                .filter(|(name, _)| *name == "captions.byn"),
        )
        .collect();
    let directory = package("photo-caption", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), CAPTION);
    Ok(())
}
