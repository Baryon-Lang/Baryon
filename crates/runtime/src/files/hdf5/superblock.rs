//! The superblock, which begins an HDF5 file and points to the root group.
//!
//! The superblock begins with the eight signature bytes `\x89HDF\r\n\x1a\n`, at byte 0 or, in a
//! file with a user block in front, at 512, 1024, 2048 or the next power of two. Versions 0 and
//! 1, which h5py writes by default, give the sizes of addresses and lengths and end with the
//! root group's symbol table entry. Versions 2 and 3, which h5py writes with
//! `libver="latest"`, give the sizes, then the root group's object header address, and end with
//! a checksum.

use super::cursor::{Failure, Source, UNDEFINED, checked};

/// The signature that begins a superblock.
const SIGNATURE: [u8; 8] = *b"\x89HDF\r\n\x1a\n";

/// Every consistency flag the format defines: open for writing, closed well, and open for one
/// writer with readers beside it.
const FLAGS: u32 = 0b111;

/// The consistency flags of a file still open for writing, which h5py refuses in version 3.
const WRITING: u8 = 0b101;

/// Finds and reads the superblock: sets the file's address and length sizes and its base
/// address on `source`, and gives the address of the root group's object header.
///
/// # Errors
///
/// A file with no signature at any place the format allows is not an HDF5 file; a superblock
/// of a version the format does not define, one whose checksum does not match, or one with a
/// field the HDF5 library refuses, is damaged (roadmap 1.9.1402, Neon's issue #2045).
pub(super) fn read_superblock(source: &mut Source) -> Result<u64, Failure> {
    let mut at = 0_u64;
    let bytes = loop {
        let bytes = source.some_bytes(at, 96);
        if bytes.len() < SIGNATURE.len() {
            return Err("the file is not an HDF5 file".to_owned());
        }
        if bytes[..SIGNATURE.len()] == SIGNATURE {
            break bytes;
        }
        at = if at == 0 { 512 } else { at * 2 };
    };
    // The signature may be all the file holds: the version byte after it is then missing.
    let Some(&version) = bytes.get(SIGNATURE.len()) else {
        return Err("the HDF5 file ends inside its superblock".to_owned());
    };
    match version {
        0 | 1 => early(source, &bytes, version, at),
        2 | 3 => late(source, &bytes, at),
        _ => Err(format!(
            "the HDF5 file has a superblock of version {version}, which the format does not define"
        )),
    }
}

/// The rest of a version 0 or 1 superblock, found at `at`: its sizes, then the root group's
/// symbol table entry.
fn early(source: &mut Source, bytes: &[u8], version: u8, at: u64) -> Result<u64, Failure> {
    let mut cursor = source.cursor(bytes);
    // The signature and the version; then the versions of the free-space storage, the root
    // group's symbol table entry and, after a reserved byte, the shared header message format,
    // each 0 in every file.
    cursor.skip(SIGNATURE.len() + 1)?;
    let (space, entry) = (cursor.u8()?, cursor.u8()?);
    cursor.skip(1)?;
    let formats = [space, entry, cursor.u8()?];
    let offsets = cursor.u8()?;
    let lengths = cursor.u8()?;
    sizes(offsets, lengths)?;
    // A reserved byte, the group leaf and internal node sizes and the consistency flags; then,
    // in version 1, the indexed storage internal node size and two reserved bytes.
    cursor.skip(1)?;
    let mut nodes = vec![cursor.u16()?, cursor.u16()?];
    let flags = cursor.u32()?;
    if version == 1 {
        nodes.push(cursor.u16()?);
        cursor.skip(2)?;
    }
    if formats != [0; 3] || nodes.contains(&0) || flags > FLAGS {
        return Err(damaged());
    }
    source.offsets = offsets;
    source.lengths = lengths;
    let mut cursor = source.cursor(cursor.rest());
    let base = cursor.address()?;
    let free_space = cursor.address()?;
    let end = cursor.address()?;
    let driver = cursor.address()?;
    place(source, at, base, end)?;
    // The root group's entry: its link name offset, which has the size of lengths, its object
    // header's address, and what it keeps a copy of, 0 to 2.
    cursor.length()?;
    let root = cursor.address()?;
    let kept = cursor.u32()?;
    // The library reads the driver's block where the file has ended as zeros, but refuses an
    // address past the largest a file can have.
    let placed = driver == UNDEFINED || i64::try_from(driver).is_ok();
    if free_space != UNDEFINED || !placed || kept > 2 {
        return Err(damaged());
    }
    Ok(root)
}

/// The rest of a version 2 or 3 superblock, found at `at`: its sizes and the root group's
/// object header address, checked against the checksum.
fn late(source: &mut Source, bytes: &[u8], at: u64) -> Result<u64, Failure> {
    let offsets = bytes.get(9).copied().unwrap_or(0);
    let lengths = bytes.get(10).copied().unwrap_or(0);
    sizes(offsets, lengths)?;
    let size = 12 + 4 * usize::from(offsets) + 4;
    let structure = bytes
        .get(..size)
        .ok_or_else(|| "the HDF5 file ends inside its superblock".to_owned())?;
    checked(structure, "superblock")?;
    let (version, flags) = (structure[8], structure[11]);
    if u32::from(flags) > FLAGS {
        return Err(damaged());
    }
    if version == 3 && flags & WRITING != 0 {
        return Err("the HDF5 file is open for writing, or was not closed".to_owned());
    }
    source.offsets = offsets;
    source.lengths = lengths;
    let mut cursor = source.cursor(&structure[12..]);
    let base = cursor.address()?;
    let extension = cursor.address()?;
    let end = cursor.address()?;
    place(source, at, base, end)?;
    if !source.holds(extension) {
        return Err(damaged());
    }
    cursor.address()
}

/// Sets the file's base address to `at`, where its superblock is, and its end to `end`, the
/// address the superblock gives. The HDF5 library takes the superblock's place over the `base`
/// written in it, and moves the end by the difference.
///
/// # Errors
///
/// A file shorter than its superblock says was cut short, as h5py reports it.
fn place(source: &mut Source, at: u64, base: u64, end: u64) -> Result<(), Failure> {
    source.base = at;
    if source.ends_at(end.wrapping_sub(base).wrapping_add(at)) {
        Ok(())
    } else {
        Err("the HDF5 file is shorter than its superblock says".to_owned())
    }
}

/// The failure for a superblock with a field no file h5py opens has.
fn damaged() -> Failure {
    "the HDF5 file has a damaged superblock".to_owned()
}

/// Checks the sizes of addresses and lengths a superblock gives: 2, 4 or 8 bytes.
fn sizes(offsets: u8, lengths: u8) -> Result<(), Failure> {
    for size in [offsets, lengths] {
        if !matches!(size, 2 | 4 | 8) {
            return Err(format!(
                "the HDF5 file gives its addresses or lengths {size} bytes, not 2, 4 or 8"
            ));
        }
    }
    Ok(())
}
