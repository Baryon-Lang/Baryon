//! `images`'s animated GIF files (roadmap 4.6.5.3), written by a built program and read back here
//! by a decoder of its own, from the `GIF89a` specification. Pillow 13.0.0 read the same files as
//! the same pictures when the test was written.

use super::{baryon_build, package, program_command, stderr};
use std::fs;
use std::io;
use std::path::Path;

/// What a GIF file holds.
struct Animation {
    /// The width of every frame.
    width: usize,
    /// The height of every frame.
    height: usize,
    /// How many times it runs again, 0 for without end, or `None` when it runs once.
    again: Option<usize>,
    /// Each frame's delay in hundredths of a second, and what is seen in its turn, red, green, blue
    /// and alpha.
    frames: Vec<(usize, Vec<u8>)>,
    /// The width and height of the part of each frame that the file holds.
    parts: Vec<(usize, usize)>,
}

/// The two bytes at `at`, lowest first.
fn low_first(bytes: &[u8], at: usize) -> usize {
    usize::from(bytes[at]) | usize::from(bytes[at + 1]) << 8
}

/// The indexes compressed in `data` with the smallest code size `smallest`. It checks that the
/// last code is the one that ends the data, with less than a byte after it.
fn decompressed(data: &[u8], smallest: usize) -> Vec<u8> {
    let start_over = 1 << smallest;
    let first_runs: Vec<Vec<u8>> = (0..=start_over + 1)
        .map(|code| vec![u8::try_from(code).unwrap_or(0)])
        .collect();
    let mut runs = first_runs.clone();
    let mut width = smallest + 1;
    let mut before: Option<usize> = None;
    let mut out = Vec::new();
    let mut at = 0;
    loop {
        let code = (0..width).fold(0, |code, bit| {
            let place = at + bit;
            code | usize::from(data[place / 8] >> (place % 8) & 1) << bit
        });
        at += width;
        if code == start_over {
            runs.truncate(first_runs.len());
            width = smallest + 1;
            before = None;
            continue;
        }
        if code == start_over + 1 {
            assert_eq!(at.div_ceil(8), data.len());
            return out;
        }
        if let Some(before) = before {
            let mut run = runs[before].clone();
            let next = if code < runs.len() { code } else { before };
            run.push(runs[next][0]);
            if runs.len() < 4096 {
                runs.push(run);
            }
            if runs.len() == 1 << width && width < 12 {
                width += 1;
            }
        }
        out.extend_from_slice(&runs[code]);
        before = Some(code);
    }
}

/// Reads the GIF file at `path` and paints each frame on those before, as a browser does.
///
/// # Errors
///
/// Fails when the file cannot be read.
fn read(path: &Path) -> io::Result<Animation> {
    let bytes = fs::read(path)?;
    assert_eq!(&bytes[..6], b"GIF89a");
    assert_eq!(bytes[10] & 0x80, 0, "no table for the whole file");
    let mut animation = Animation {
        width: low_first(&bytes, 6),
        height: low_first(&bytes, 8),
        again: None,
        frames: Vec::new(),
        parts: Vec::new(),
    };
    let mut screen = vec![0; 4 * animation.width * animation.height];
    let mut at = 13;
    if bytes[at..].starts_with(b"\x21\xff\x0bNETSCAPE2.0\x03\x01") {
        animation.again = Some(low_first(&bytes, at + 16));
        assert_eq!(bytes[at + 18], 0);
        at += 19;
    }
    while bytes[at] != 0x3b {
        assert_eq!(&bytes[at..at + 3], b"\x21\xf9\x04");
        let clear = (bytes[at + 3] & 1 == 1).then_some(bytes[at + 6]);
        let after = bytes[at + 3] >> 2;
        assert!(after == 1 || after == 2, "it stays or is wiped");
        let delay = low_first(&bytes, at + 4);
        at += 8;
        assert_eq!(bytes[at], 0x2c);
        let (left, top) = (low_first(&bytes, at + 1), low_first(&bytes, at + 3));
        let (width, height) = (low_first(&bytes, at + 5), low_first(&bytes, at + 7));
        assert!(left + width <= animation.width && top + height <= animation.height);
        assert_eq!(bytes[at + 9] & 0xf8, 0x80);
        let colors = 2 << (bytes[at + 9] & 7);
        let palette = &bytes[at + 10..at + 10 + 3 * colors];
        at += 10 + 3 * colors;
        let smallest = usize::from(bytes[at]);
        at += 1;
        let mut data = Vec::new();
        while bytes[at] != 0 {
            let length = usize::from(bytes[at]);
            data.extend_from_slice(&bytes[at + 1..=at + length]);
            at += 1 + length;
        }
        at += 1;
        let indexes = decompressed(&data, smallest);
        assert_eq!(indexes.len(), width * height);
        for (count, index) in indexes.into_iter().enumerate() {
            if Some(index) != clear {
                let (row, column) = (top + count / width, left + count % width);
                let pixel = 4 * (row * animation.width + column);
                let place = 3 * usize::from(index);
                screen[pixel..pixel + 3].copy_from_slice(&palette[place..place + 3]);
                screen[pixel + 3] = 255;
            }
        }
        animation.frames.push((delay, screen.clone()));
        animation.parts.push((width, height));
        if after == 2 {
            assert_eq!((width, height), (animation.width, animation.height));
            screen.fill(0);
        }
    }
    assert_eq!(at + 1, bytes.len());
    Ok(animation)
}

/// Checks the animations "moves" and "photo" of the program that ran in `directory`: what a reader
/// sees, and that the file holds only the box around what changes.
///
/// # Errors
///
/// Fails when a file cannot be read.
fn a_file_holds_what_changes(directory: &Path) -> io::Result<()> {
    // A square of 6 by 6 goes from (3, 4) to (13, 4) and to (13, 20), and then rests.
    let boxes = [(60, 40), (16, 6), (6, 22), (1, 1)];
    // A photograph, a square on it, the same place painted smoothly again, and a drawing.
    let parts = [(120, 80), (10, 10), (10, 10), (120, 80)];
    for (name, held, most) in [
        ("moves", boxes, [0, 0, 0, 0]),
        ("photo", parts, [20_000, 20_000, 20_000, 0]),
    ] {
        let animation = read(&directory.join(format!("{name}.gif")))?;
        assert_eq!(animation.parts, held, "{name}");
        let samples = fs::read(directory.join(format!("{name}.raw")))?;
        let size = samples.len() / held.len();
        for (k, wanted) in samples.chunks(size).enumerate() {
            assert!(
                error(&animation.frames[k].1, wanted) <= most[k],
                "{name} {k}"
            );
        }
    }
    Ok(())
}

/// The mean of the squared differences of the colours of the opaque pixels, times 1000. The
/// transparent pixels must be the same.
fn error(found: &[u8], wanted: &[u8]) -> u64 {
    let mut sum = 0;
    let mut count = 0;
    for (found, wanted) in found.chunks(4).zip(wanted.chunks(4)) {
        assert_eq!(found[3], wanted[3]);
        if wanted[3] == 255 {
            count += 1;
            for channel in 0..3 {
                sum += u64::from(found[channel].abs_diff(wanted[channel])).pow(2);
            }
        }
    }
    1000 * sum / (3 * count)
}

/// Pictures of at most 256 colours come back exactly, for tables of every size and data long
/// enough to fill the compressor's table many times. A smooth picture comes back with a mean
/// squared error of 20, where Pillow's own choice of 256 colours leaves 21.7. The delay, the
/// repeat count and the transparent pixels are those asked for, and what a GIF file cannot hold
/// raises an error.
#[test]
fn animations_read_back_as_they_were_drawn() -> io::Result<()> {
    let program = include_str!("../fixtures/images/animations.byn");
    let directory = package("images-gif", &[("main.byn", program)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    let expected = "\
134
counts 13 P it has 13 pages, counted from 0, and page 13 was asked for
long 2 P it has 2 pages, counted from 0, and page 2 was asked for
an animation is written to a .gif or .webp file
an animation has at least one frame
images do not match
cannot write empty image
duration is 0 to 655359, not -1
duration is 0 to 655359, not 655360
loop is 0 to 65535, not -1
loop is 0 to 65535, not 65536
a GIF file is at most 65535 pixels wide and high
";
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    for (name, count, again, most) in [
        ("counts", 13, Some(0), 0),
        ("long", 2, Some(5), 0),
        ("flat", 1, None, 0),
        ("dot", 1, None, 0),
        ("blend", 2, Some(65535), 20_000),
    ] {
        let animation = read(&directory.join(format!("{name}.gif")))?;
        let samples = fs::read(directory.join(format!("{name}.raw")))?;
        assert_eq!(animation.again, again, "{name}");
        assert_eq!(animation.frames.len(), count, "{name}");
        let size = samples.len() / count;
        for ((delay, found), wanted) in animation.frames.iter().zip(samples.chunks(size)) {
            assert_eq!(*delay, 7);
            assert!(error(found, wanted) <= most, "{name}");
        }
    }
    a_file_holds_what_changes(&directory)?;
    let still = read(&directory.join("still.GIF"))?;
    assert_eq!((still.width, still.height, still.again), (4, 5, None));
    assert_eq!(&still.frames[0].1[76..], &[134, 134, 134, 255]);
    Ok(())
}

/// Each picture of an animation keeps its own time and the file its repeats, in both formats. WebP
/// keeps every sample when asked to, and what it cannot hold raises an error. Pillow reads the same
/// from these files.
#[test]
fn animations_keep_the_time_of_each_picture() -> io::Result<()> {
    let program = include_str!("../fixtures/images/animation_times.byn");
    let directory = package("images-animation-times", &[("main.byn", program)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), TIMES);
    Ok(())
}

/// What `animation_times.byn` prints. GIF cuts 129 thousandths down to 120.
const TIMES: &str = "\
ball.gif [40, 80, 0, 120] 3 more
4 P [0, 0]
ball.webp [40, 80, 0, 129] 3 more
4 RGBA [0, 8]
exact.webp [40, 80, 0, 129] 3 more
4 RGBA [0, 0]
solid.webp [50, 50, 50] 0 more
[[255, 0, 0], [0, 255, 0], [0, 0, 255]]
once.webp [100, 100, 100] once
once.gif [10, 20, 30] once
still.png [] once
still.webp [] once
3 frames have 2 durations
duration is 0 to 16777215, not -3
duration is 0 to 16777215, not 16777216
loop is 0 to 65534, not 65535
quality is 1 to 100, not 101
duration is 0 to 655359, not 655360
";
