//! Tests of what replacing a file keeps of the one that was there.

use super::super::tests::file;
use super::*;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};

/// Writes an image of one byte, `value`, over whatever `path` names.
fn write_over(path: &str, value: u8) {
    write(path, Pixel::U8, &[1], None, (true, false), |writer| {
        writer.write_all(&[value])?;
        Ok(1)
    })
    .unwrap();
}

/// The first byte of the image in the file at `path`.
fn first(path: &str) -> u8 {
    fs::read(path).unwrap()[super::super::BLOCK]
}

/// A file written over keeps its permissions, and is as short as the new image even when the old
/// one was longer.
#[test]
fn a_replaced_file_keeps_its_permissions() {
    let path = file("permissions");
    fs::write(&path, vec![7; 50_000]).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o606)).unwrap();
    write_over(&path, 1);
    let written = fs::metadata(&path).unwrap();
    assert_eq!(written.permissions().mode() & 0o777, 0o606);
    assert_eq!(written.len(), 2 * super::super::BLOCK as u64);
    assert_eq!(first(&path), 1);
    fs::remove_file(path).unwrap();
}

/// Writing over a symbolic link or a file with a second name changes the file they name, as
/// opening it for writing does.
#[test]
fn a_file_with_two_names_changes_under_both() {
    let (path, link, second) = (file("named"), file("link"), file("second"));
    write_over(&path, 1);
    symlink(&path, &link).unwrap();
    write_over(&link, 2);
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(first(&path), 2);
    fs::hard_link(&path, &second).unwrap();
    write_over(&second, 3);
    assert_eq!(first(&path), 3);
    for name in [path, link, second] {
        fs::remove_file(name).unwrap();
    }
}

/// An image that cannot be written to its end leaves the old file, and nothing beside it.
#[test]
fn a_failed_write_leaves_the_old_file() {
    let path = file("kept");
    write_over(&path, 5);
    let failure = write(&path, Pixel::U8, &[1], None, (true, false), |writer| {
        writer.write_all(&[6])?;
        Err(io::Error::from(io::ErrorKind::StorageFull))
    });
    assert!(failure.is_err());
    assert_eq!(first(&path), 5);
    let name = Path::new(&path).file_name().unwrap().to_str().unwrap();
    let beside = format!(".{name}.baryon-{}", std::process::id());
    assert!(!Path::new(&path).with_file_name(beside).exists());
    fs::remove_file(path).unwrap();
}
