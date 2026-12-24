//! Tests of the runs of a FITS file's pixels, against picking each byte by its place.

use super::*;

/// Bytes that differ from their neighbours and from those a chunk away.
fn bytes(count: usize) -> Vec<u8> {
    (0..count)
        .map(|place| u8::try_from((place * 31 + place / 251) % 256).unwrap())
        .collect()
}

/// Runs close together, far apart, end to end and longer than a chunk give the bytes at their
/// places, whichever piece of them is asked for.
#[test]
fn runs_give_the_bytes_at_their_places() {
    let held = bytes(5 * CHUNK);
    let input = Bytes::Held(&held);
    let start = 77;
    for (length, pitch, count) in [
        (4, 8, 2_000),
        (4, 4, 5_000),
        (4, 4 + GAP, 200),
        (4, 5 + GAP, 200),
        (400, 9_000, 100),
        (CHUNK + 9, CHUNK + 20, 4),
        (4 * CHUNK, 4 * CHUNK, 1),
    ] {
        let runs = Runs {
            length,
            pitch: pitch as u64,
        };
        let whole: Vec<u8> = (0..length * count)
            .map(|byte| held[start + byte / length * pitch + byte % length])
            .collect();
        for (from, size) in [
            (0, whole.len()),
            (0, 0),
            (length / 2, whole.len() - length / 2),
            (whole.len() / 3, whole.len() / 3),
            (whole.len() - 1, 1),
        ] {
            let mut read = vec![0; size];
            runs.read(&input, start as u64, from as u64, &mut read)
                .unwrap();
            assert!(
                read == whole[from..from + size],
                "{size} bytes from {from} of runs of {length} every {pitch}"
            );
        }
    }
}

/// A file that ends inside a run, between two that are read together or in one read alone, is an
/// error, not zeros.
#[test]
fn a_run_past_the_end_is_an_error() {
    let held = bytes(10_000);
    let input = Bytes::Held(&held);
    for (length, pitch) in [(4, 8), (100, 9_990)] {
        let runs = Runs { length, pitch };
        let mut read = vec![0; 9_000];
        let failure = runs.read(&input, 0, 0, &mut read).unwrap_err();
        assert_eq!(failure.kind(), io::ErrorKind::UnexpectedEof);
    }
}
