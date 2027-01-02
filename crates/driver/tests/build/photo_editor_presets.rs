//! The settings of a filter that a person keeps by a name in the example photo editor
//! (`docs/examples/photo_editor`, roadmap 4.8.200).

use super::gui::{BACKGROUND, first_colors, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// What the program below prints.
const KEPT: &str = "\
[]
['Dark', 'Warm'] [9.0] []
['Dark'] ['Paper']
another window: ['Dark', 'Late']
in place of the old: [7.0] 2
damaged, and \"text\" stays; 0 read
Blur [12.0]
beyond the end True
at first True
the settings do not fit the filter True
Curves [(0.0, 0.1), (0.5, 0.7), (1.0, 1.0)] 4
the settings do not fit the filter the settings do not fit the filter the settings do not fit the filter the settings do not fit the filter [(0.0, 0.1), (0.5, 0.7), (1.0, 1.0)]
at first [(0.0, 0.0), (1.0, 1.0)]
Negative ['']
gegl:gaussian-blur [3.0, 3.0, 0.0, 0.0, 1.0]
refused [3.0, 3.0, 0.0, 0.0, 1.0]
the usual ones [1.5, 1.5, 0.0, 1.0, 1.0]
";

/// Settings are kept for each filter apart, in a file that two windows may write and that a damaged
/// one never replaces. A filter takes only settings that fit it.
#[test]
fn the_example_photo_editor_keeps_settings_by_name() -> io::Result<()> {
    let main = r#"
import os
from filters import Filter
from gimps import OfGimp
from images import Image
from images.editing import LayerFilter
from pathlib import Path
from presets import Preset, Presets
from trial import Trial


def used(trial: InOut[Trial], settings: list[f64]) -> None:
    """Gives `trial` the `settings`, and prints why it does not take them."""
    try:
        trial.use(settings)
    except ValueError as error:
        print(error.message, end=" ")


def main() -> Raises[None, OSError | ValueError]:
    presets = Presets.first()
    print(presets.names("Blur"))
    presets.put("Blur", "Warm", [3.0])
    presets.put("Blur", "Dark", [9.0])
    presets.put("Tiles", "Paper", [8.0])
    print(presets.names("Blur"), presets.settings("Blur", "Dark"), presets.settings("Tiles", "Dark"))
    presets.put("Blur", "Warm", None)
    print(presets.names("Blur"), presets.names("Tiles"))
    another = Presets.first()
    another.put("Blur", "Late", [1.0])
    presets.put("Blur", "Dark", [7.0])
    print("another window:", presets.names("Blur"))
    print("in place of the old:", presets.settings("Blur", "Dark"), len(presets.names("Blur")))
    path = Path(os.getenv("XDG_CONFIG_HOME", "")) / "baryon" / "photo_editor" / "filters.json"
    path.write_text('"text"')
    try:
        presets.put("Blur", "Lost", [2.0])
    except ValueError as error:
        print("damaged, and", path.read_text(), "stays;", len(Presets.first().names("Blur")), "read")

    layer = Image.new("RGBA", (20, 20), "orange")
    trial = Trial.begin(Filter.BLUR, layer)
    at_first = trial.values.copy()
    used(trial, [12.0])
    print(trial.called(), trial.values)
    used(trial, [100000.0])
    print("beyond the end", trial.values[0] < 100000.0)
    used(trial, [])
    print("at first", trial.values == at_first)
    used(trial, [1.0, 2.0])
    print(trial.values == at_first)
    trial = Trial.begin(Filter.CURVES, layer)
    straight = [2.0, 0.0, 0.0, 1.0, 1.0]
    bent = [3.0, 0.0, 0.1, 0.5, 0.7, 1.0, 1.0]
    used(trial, bent + straight + straight + straight)
    print(trial.called(), trial.points[0], len(trial.points))
    used(trial, bent)
    used(trial, [2.0, 0.5, 0.0, 0.5, 1.0] + straight + straight + straight)
    used(trial, [1.0, 0.5, 0.0] + straight + straight + straight)
    used(trial, [1.0e300] + straight + straight + straight)
    print(trial.points[0])
    used(trial, [])
    print("at first", trial.points[0])
    print("Negative", [Trial.begin(Filter.NEGATIVE, layer).called()])
    blur = OfGimp.begin(LayerFilter("gegl:gaussian-blur", [9.0, 9.0, 0.0, 0.0, 1.0]), layer)
    blur.use([3.0, 3.0, 0.0, 0.0, 1.0])
    print(blur.called(), blur.filter.settings)
    try:
        blur.use([-3.0, 3.0])
    except ValueError as error:
        print("refused", blur.filter.settings)
    blur.use([])
    print("the usual ones", blur.filter.settings)
"#;
    let mut files = EDITOR.to_vec();
    files.retain(|(name, _)| *name != "main.byn");
    files.push(("main.byn", main));
    let directory = package("photo-presets", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program)
        .env("XDG_CONFIG_HOME", directory.join("settings"))
        .output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), KEPT);
    Ok(())
}

/// In the window, the menu beside the panel's title keeps the settings of Levels under a name, sets
/// them back to the first ones, and uses the kept ones on the next try.
#[test]
fn the_example_photo_editor_keeps_settings_in_the_window() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-presets", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .env("XDG_CONFIG_HOME", &*directory)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // The paper of the panel's chart, which the question for a name takes away, and a stroke.
    let places = [(60, 126), (500, 300)];
    let before = first_colors(&screen, [places[0]])?[0];
    let (chart, yellow, red) = ([250; 3], [255, 208, 96], [255, 0, 0]);
    screen.act("mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1")?;
    assert_eq!(wait_for(&screen, [places[1]], [yellow])?, [yellow]);
    let levels = "mousemove 293 22 click 1 mousemove 293 49 click 1";
    let menu = "mousemove 118 22 click 1 mousemove 118";
    for (action, expected) in [
        (levels.to_owned(), [chart, yellow]),
        ("mousemove 150 258 click 1 key End".to_owned(), [chart, red]),
        (format!("{menu} 49 click 1"), [BACKGROUND; 2]),
        ("type Hard".to_owned(), [BACKGROUND; 2]),
        ("key Return".to_owned(), [chart, red]),
        (format!("{menu} 73 click 1"), [chart, yellow]),
        ("key Escape".to_owned(), [before, yellow]),
        (levels.to_owned(), [chart, yellow]),
        (format!("{menu} 97 click 1"), [chart, red]),
    ] {
        screen.act(&action)?;
        let found = wait_for(&screen, places, expected)?;
        assert_eq!(found, expected, "after {action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}
