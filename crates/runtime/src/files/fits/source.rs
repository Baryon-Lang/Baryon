//! Where a FITS file's bytes come from: a file on disk, one in memory, or runs of pixels spread
//! over a file, which a part of an image is (roadmap 4.2.19.15). Every thread reads at a place of
//! its own.

use super::{CHUNK, OsFailure};
use std::fs;
use std::io::{self, Read, Seek};

/// The most bytes between two runs of pixels that are read to be passed over.
const GAP: usize = 4096;

/// A FITS file to read: the one at a path, or one in memory, which `hdu.data` reads of an HDU
/// that the program made (roadmap 4.2.19.4).
#[derive(Clone, Copy)]
pub(crate) struct Source<'a> {
    /// The path, or what an error names in its place for a file in memory.
    path: &'a str,
    /// The bytes of a file in memory.
    held: Option<&'a [u8]>,
    /// How the pixels to read are spread over the file, when they are only some of an image's.
    pub(super) runs: Option<Runs>,
}

/// Runs of pixels evenly spaced in a file, such as the rows of a cutout: the first starts where
/// the image is said to.
#[derive(Clone, Copy)]
pub(crate) struct Runs {
    /// The bytes of a run, above 0.
    pub(crate) length: usize,
    /// How many bytes after the start of a run the next one starts, no fewer than `length`.
    pub(crate) pitch: u64,
}

impl Runs {
    /// Fills `memory` with the pixels from byte `from` on, counted as if the runs lay end to end,
    /// when the first run starts at byte `start` of `input`.
    ///
    /// Runs close together are read at once, with what is between them, a [`CHUNK`] at a time,
    /// since a read costs about as much as copying [`GAP`] bytes; others each on their own.
    ///
    /// # Errors
    ///
    /// As [`Bytes::read`].
    pub(super) fn read(
        self,
        input: &Bytes<'_>,
        start: u64,
        from: u64,
        memory: &mut [u8],
    ) -> io::Result<()> {
        let length = self.length as u64;
        let mut run = from / length;
        // Only the first piece of a run longer than a chunk starts at the run's start.
        let mut skipped = usize::try_from(from % length).unwrap_or(0);
        let mut span = Vec::new();
        let mut rest = memory;
        while !rest.is_empty() {
            let place = start + run * self.pitch + skipped as u64;
            let pitch = usize::try_from(self.pitch).unwrap_or(usize::MAX);
            let runs = rest.len().div_ceil(self.length).min(CHUNK / pitch);
            if skipped == 0 && runs > 1 && pitch - self.length <= GAP {
                let taken = rest.len().min(runs * self.length);
                let (now, later) = rest.split_at_mut(taken);
                let last = taken - (runs - 1) * self.length;
                span.resize((runs - 1) * pitch + last, 0);
                input.read(&mut span, place)?;
                for (target, source) in now.chunks_mut(self.length).zip(span.chunks(pitch)) {
                    target.copy_from_slice(&source[..target.len()]);
                }
                rest = later;
                run += runs as u64;
                continue;
            }
            let taken = rest.len().min(self.length - skipped);
            let (now, later) = rest.split_at_mut(taken);
            input.read(now, place)?;
            rest = later;
            run += 1;
            skipped = 0;
        }
        Ok(())
    }
}

impl<'a> Source<'a> {
    /// The file whose bytes are `held`.
    pub(crate) fn memory(held: &'a [u8]) -> Self {
        Self {
            path: "the HDU",
            held: Some(held),
            runs: None,
        }
    }

    /// The gzipped file at `path`, which unzips to `held`.
    pub(crate) fn unzipped(path: &'a str, held: &'a [u8]) -> Self {
        Self {
            path,
            held: Some(held),
            runs: None,
        }
    }

    /// The file at `path`, of whose image only the pixels in `runs` are read.
    pub(crate) fn runs(path: &'a str, runs: Runs) -> Self {
        Self {
            path,
            held: None,
            runs: Some(runs),
        }
    }

    /// The path, as an error names the file.
    pub(crate) fn path(self) -> &'a str {
        self.path
    }

    /// Opens the file for reading: a reader, and the file's size in bytes.
    pub(super) fn open(self) -> Result<(Box<dyn Input + 'a>, u64), OsFailure> {
        if let Some(held) = self.held {
            return Ok((Box::new(io::Cursor::new(held)), held.len() as u64));
        }
        let failed = |error: io::Error| OsFailure::from_io(&error, self.path);
        let file = fs::File::open(self.path).map_err(failed)?;
        let length = file.metadata().map_err(failed)?.len();
        Ok((Box::new(file), length))
    }
}

impl<'a> Source<'a> {
    /// Opens the file for reads from any thread.
    pub(super) fn input(self) -> Result<Bytes<'a>, OsFailure> {
        if let Some(held) = self.held {
            return Ok(Bytes::Held(held));
        }
        let file = fs::File::open(self.path);
        let file = file.map_err(|error| OsFailure::from_io(&error, self.path))?;
        #[cfg(not(unix))]
        let file = std::sync::Mutex::new(file);
        Ok(Bytes::File(file))
    }
}

impl<'a, S: AsRef<str> + ?Sized> From<&'a S> for Source<'a> {
    fn from(path: &'a S) -> Self {
        Self {
            path: path.as_ref(),
            held: None,
            runs: None,
        }
    }
}

/// The bytes of a [`Source`], which threads read at the same time, each at its own place.
pub(super) enum Bytes<'a> {
    /// A file in memory.
    Held(&'a [u8]),
    /// A file on disk.
    #[cfg(unix)]
    File(fs::File),
    /// A file on disk where the system reads only from where the file stands: one thread at a time.
    #[cfg(not(unix))]
    File(std::sync::Mutex<fs::File>),
}

impl Bytes<'_> {
    /// Fills `memory` from the bytes at `offset`.
    ///
    /// # Errors
    ///
    /// Fails as the operating system does, and with [`io::ErrorKind::UnexpectedEof`] when the
    /// source ends too soon.
    pub(super) fn read(&self, memory: &mut [u8], offset: u64) -> io::Result<()> {
        match self {
            Self::Held(held) => {
                let from = usize::try_from(offset).unwrap_or(usize::MAX);
                let bytes = held
                    .get(from..)
                    .and_then(|rest| rest.get(..memory.len()))
                    .ok_or(io::ErrorKind::UnexpectedEof)?;
                memory.copy_from_slice(bytes);
                Ok(())
            }
            #[cfg(unix)]
            Self::File(file) => std::os::unix::fs::FileExt::read_exact_at(file, memory, offset),
            #[cfg(not(unix))]
            Self::File(file) => {
                let mut file = file
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                file.seek(SeekFrom::Start(offset))?;
                file.read_exact(memory)
            }
        }
    }
}

/// The cards of HDU `ext` of the file at `path`, and none of a gzipped file, which the standard
/// library unzips.
///
/// # Errors
///
/// As [`read_hdu`](super::read_hdu).
pub(crate) fn cards(path: &str, ext: i64) -> Result<Vec<String>, OsFailure> {
    match super::read_hdu(path, ext) {
        Ok(hdu) => Ok(hdu.cards),
        Err(_) if gzipped(path) => Ok(Vec::new()),
        Err(failure) => Err(failure),
    }
}

/// Whether the file at `path` starts as a gzip file does; `false` for one that cannot be read.
pub(crate) fn gzipped(path: &str) -> bool {
    let mut start = [0_u8; 2];
    let read = fs::File::open(path).and_then(|mut file| file.read_exact(&mut start));
    read.is_ok() && start == [0x1f, 0x8b]
}

/// What a [`Source`] opens: bytes to read from any place.
pub(super) trait Input: Read + Seek {}

impl<T: Read + Seek> Input for T {}

#[cfg(test)]
mod tests;
