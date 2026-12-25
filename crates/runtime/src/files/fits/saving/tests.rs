//! Tests of saving a FITS file: which changes are made in place, that a program stopped after any
//! of their writes leaves a sound file, and that a new file that cannot be finished leaves the old.

use super::super::tests::{block, data, file};
use super::*;

/// A header of `count` cards `K0000001 = <value>` and `END`, in whole blocks.
fn header(count: usize, value: impl Fn(usize) -> usize) -> Vec<u8> {
    let cards: Vec<String> = (0..count)
        .map(|slot| format!("K{slot:<7}= {:>20}", value(slot)))
        .collect();
    let cards: Vec<&str> = cards.iter().map(String::as_str).collect();
    block(&cards)
}

/// The cards of `header` before its `END`, or `None` without one.
fn cards(header: &[u8]) -> Option<Vec<&[u8]>> {
    let end = (0..header.len() / CARD).find(|&slot| keyword(header, slot) == b"END     ")?;
    Some((0..end).map(|slot| card(header, slot)).collect())
}

/// A plan of `parts`, as `<std>/fits_plan.byn` writes one.
fn plan(parts: &[Part<'_>]) -> Vec<u8> {
    let mut lines = String::new();
    let mut held = Vec::new();
    for part in parts {
        let line = match part {
            Part::Header(bytes) => {
                held.extend_from_slice(bytes);
                format!("header {}\n", bytes.len())
            }
            Part::Data(bytes) => {
                held.extend_from_slice(bytes);
                format!("data {}\n", bytes.len())
            }
            Part::Fill { count, byte } => format!("fill {count} {byte}\n"),
            Part::Copied { path, offset, size } => {
                held.extend_from_slice(path.as_bytes());
                format!("copied {offset} {size} {}\n", path.len())
            }
        };
        lines.push_str(&line);
    }
    lines.push_str("end\n");
    [lines.into_bytes(), held].concat()
}

/// Every file that a program stopped between two writes, or before the first, could leave holds
/// for each card the old one or the new one, and none but those at the end is missing.
fn checked(old: &[u8], new: &[u8], start: u64) -> usize {
    let changes = header_changes(old, new, start).expect("changes in place");
    let before = cards(old).unwrap();
    let after = cards(new).unwrap();
    let mut file = old.to_vec();
    for (count, change) in changes.iter().enumerate() {
        let place = usize::try_from(change.offset - start).unwrap();
        // What a write reaches of a page that a reader sees is written in one go.
        let old_end = before.len() * CARD;
        if place <= old_end {
            let last = change.offset + change.bytes.len() as u64 - 1;
            assert_eq!(change.offset / PAGE, last / PAGE, "write {count}");
        }
        file[place..place + change.bytes.len()].copy_from_slice(&change.bytes);
        let seen = cards(&file).expect("an END");
        assert!(seen.len() == before.len() || seen.len() == after.len());
        for (slot, card) in seen.iter().enumerate() {
            assert!(
                before.get(slot) == Some(card) || after.get(slot) == Some(card),
                "slot {slot} after write {count}"
            );
        }
    }
    assert_eq!(file, new);
    changes.len()
}

/// Values that change and cards added at the end are written in place, wherever the header lies
/// among the pages.
#[test]
fn every_moment_of_a_change_in_place_is_a_sound_header() {
    let mut in_place = 0;
    for blocks in 0..64 {
        let start = blocks * BLOCK as u64;
        let old = header(150, |slot| slot);
        // One value, a value in every sixtieth card, and those with cards added.
        for (count, every) in [(150, 200), (150, 60), (170, 200), (170, 60)] {
            let new = header(count, |slot| slot + usize::from(slot % every == 7));
            if header_changes(&old, &new, start).is_some() {
                in_place += 1;
                assert!(checked(&old, &new, start) >= 1);
            }
        }
    }
    // A card that lies across two pages has the file written again: here in 1 of 5.
    assert!(in_place > 180, "{in_place} of 256");
}

/// A card that moves others is written in place only within one page.
#[test]
fn cards_that_move_need_one_page() {
    let old = header(100, |slot| slot);
    let mut moved: Vec<&[u8]> = cards(&old).unwrap();
    moved.remove(3);
    let text: Vec<&str> = moved
        .iter()
        .map(|card| str::from_utf8(card).unwrap())
        .collect();
    assert_eq!(header_changes(&old, &block(&text), 0), None);
    let short = header(20, |slot| slot);
    let fewer = header(12, |slot| slot + 1);
    assert_eq!(checked(&short, &fewer, 0), 1);
}

/// The blank cards some observatories keep before `END` are taken by new ones in place, on any page.
#[test]
fn blank_cards_are_taken_in_place() {
    let kept = header(150, |slot| slot);
    let mut old = kept.clone();
    for slot in [3, 60, 61, 149] {
        old[slot * CARD..(slot + 1) * CARD].fill(b' ');
    }
    assert!(checked(&old, &kept, 0) > 1);
    assert!(checked(&kept, &old, 0) > 1);
}

/// Blank cards that make room before `END` are taken out in place only when the new `END` is in the
/// page of the old one: else the old one would go before the new one is there.
#[test]
fn an_end_that_comes_earlier_stays_in_its_page() {
    let mut in_place = 0;
    for blocks in 0..64 {
        let start = blocks * BLOCK as u64;
        for (count, room) in [(40, 29), (60, 9), (2, 30), (69, 1)] {
            let new = header(count, |slot| slot);
            let mut old = header(count + room, |slot| slot);
            old[count * CARD..(count + room) * CARD].fill(b' ');
            let new = [new, vec![b' '; old.len()]].concat()[..old.len()].to_vec();
            if header_changes(&old, &new, start).is_some() {
                in_place += 1;
                checked(&old, &new, start);
            }
        }
        let mut old = header(69, |slot| slot);
        old[40 * CARD..69 * CARD].fill(b' ');
        let mut new = header(40, |slot| slot);
        new.resize(old.len(), b' ');
        let page = |slot: usize| (start + (slot * CARD) as u64) / PAGE;
        if page(40) != page(69) {
            assert_eq!(header_changes(&old, &new, start), None);
        }
    }
    assert!(in_place > 100, "{in_place} of 256");
}

/// Two headers without data whose lengths changed by as much are not taken for the old ones.
#[test]
fn a_header_over_the_next_one_is_no_change_in_place() {
    let old = [header(10, |slot| slot), header(50, |slot| slot)].concat();
    let first = header(50, |slot| slot);
    assert_eq!(header_changes(&old[..first.len()], &first, 0), None);
}

/// A file of a header, one block of data and a table, saved with changes in its headers, keeps
/// its inode, and with new data, a longer header or HDUs left out is a new file.
#[test]
fn a_save_picks_in_place_or_a_new_file() {
    let path = file("save-picks");
    let first = header(10, |slot| slot);
    let second = header(5, |slot| slot);
    let pixels = data(&[7; 2880]);
    fs::write(&path, [&first[..], &pixels, &second].concat()).unwrap();
    let inode = || fs::metadata(&path).unwrap().ino();
    let original = inode();
    let copied = Part::Copied {
        path: &path,
        offset: 2880,
        size: 2880,
    };
    let changed = header(12, |slot| slot + 1);
    let same = plan(&[Part::Header(&changed), copied, Part::Header(&second)]);
    save(&path, &same).unwrap();
    assert_eq!(
        fs::read(&path).unwrap(),
        [&changed[..], &pixels, &second].concat()
    );
    assert_eq!(inode(), original);
    save(&path, &[]).unwrap();
    save(&path, &same).unwrap();
    assert_eq!(inode(), original);
    let long = header(40, |slot| slot);
    save(&path, &plan(&[Part::Header(&long), copied])).unwrap();
    assert_eq!(fs::read(&path).unwrap(), [&long[..], &pixels].concat());
    assert_ne!(inode(), original);
    let made = [
        Part::Header(&long),
        Part::Data(b"new"),
        Part::Fill {
            count: 2877,
            byte: 32,
        },
    ];
    save(&path, &plan(&made)).unwrap();
    let filled = [&b"new"[..], &[32; 2877]].concat();
    assert_eq!(fs::read(&path).unwrap(), [&long[..], &filled].concat());
    fs::remove_file(&path).unwrap();
}

/// A copy that fails halfway through the new file leaves the old one, and nothing beside it.
#[test]
fn a_failed_new_file_leaves_the_old_one() {
    let path = file("save-fails");
    let old = [header(10, |slot| slot), data(&[7; 9000])].concat();
    fs::write(&path, &old).unwrap();
    let long = header(40, |slot| slot);
    let failing = plan(&[
        Part::Header(&long),
        Part::Copied {
            path: &path,
            offset: 2880,
            size: 1 << 40,
        },
    ]);
    let failure = save(&path, &failing).unwrap_err();
    assert_eq!(failure.kind, crate::files::ErrorKind::InvalidData);
    assert_eq!(fs::read(&path).unwrap(), old);
    let beside = Path::new(&path).file_name().unwrap().to_str().unwrap();
    let beside = format!(".{beside}.baryon-{}", std::process::id());
    assert!(!Path::new(&path).with_file_name(beside).exists());
    let failure = save(&path, b"no plan\nend\n").unwrap_err();
    assert_eq!(failure.strerror, "no plan");
    assert_eq!(fs::read(&path).unwrap(), old);
    fs::remove_file(&path).unwrap();
    assert_eq!(
        save(&path, &[]).unwrap_err().kind,
        crate::files::ErrorKind::FileNotFound
    );
}

/// Writes in place stop at the first that fails, and those before it stand.
#[test]
fn writes_stop_at_the_first_failure() {
    let old = header(150, |slot| slot);
    let new = header(170, |slot| slot + usize::from(slot % 60 == 1));
    let changes = header_changes(&old, &new, 0).unwrap();
    assert!(changes.len() >= 3);
    for failing in 0..changes.len() {
        let mut held = old.clone();
        let mut count = 0;
        let result = written(&changes, |bytes, offset| {
            if count == failing {
                return Err(io::Error::from(io::ErrorKind::StorageFull));
            }
            count += 1;
            let place = usize::try_from(offset).unwrap();
            held[place..place + bytes.len()].copy_from_slice(bytes);
            Ok(())
        });
        assert!(result.is_err());
        assert!(cards(&held).unwrap().len() >= 150);
    }
}

/// Pieces follow one another in a file that the first one makes, and one that fails is cut off
/// again, also when part of it reached the disk.
#[test]
fn a_piece_is_added_whole_or_not_at_all() {
    let path = std::env::temp_dir().join(format!("baryon-fits-after-{}", std::process::id()));
    let path = path.to_str().unwrap().to_owned();
    let _ = fs::remove_file(&path);
    write_after(&path, |writer| writer.write_all(b"one")).unwrap();
    write_after(&path, |writer| writer.write_all(b" two")).unwrap();
    let failure = write_after(&path, |writer| {
        writer.write_all(&vec![7; 3 * BUFFER])?;
        writer.write_all(b"part")?;
        Err(io::Error::from(io::ErrorKind::StorageFull))
    });
    assert!(failure.is_err());
    assert_eq!(fs::read(&path).unwrap(), b"one two");
    fs::remove_file(&path).unwrap();
}
