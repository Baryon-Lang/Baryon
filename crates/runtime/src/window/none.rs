//! A system Baryon has no windows for: opening one is a fault, so no [`Window`] exists.

use super::{Content, Event, Fault, NoPaste, Picture};
use std::convert::Infallible;

/// A window that cannot exist.
pub(crate) struct Window(Infallible);

impl Window {
    /// Says that this system has no windows.
    ///
    /// # Errors
    ///
    /// Always [`Fault::NotBuilt`].
    pub(crate) fn open(_title: &str, _width: u32, _height: u32) -> Result<Self, Fault> {
        Err(Fault::NotBuilt)
    }

    /// Never called.
    pub(crate) fn next(&mut self, _seconds: f64) -> Event {
        match self.0 {}
    }

    /// Never called.
    pub(crate) fn show(&mut self, _picture: &Picture<'_>, _left: i64, _top: i64) {
        match self.0 {}
    }

    /// Never called.
    pub(crate) fn set_title(&mut self, _title: &str) {
        match self.0 {}
    }

    /// Never called.
    pub(crate) fn copy(&mut self, _content: Content, _bytes: Vec<u8>) -> bool {
        match self.0 {}
    }

    /// Never called.
    pub(crate) fn copied(&self, _content: Content) -> Option<Result<Vec<u8>, NoPaste>> {
        match self.0 {}
    }

    /// Never called.
    pub(crate) fn paste(&mut self, _content: Content) -> Result<Vec<u8>, NoPaste> {
        match self.0 {}
    }

    /// Never called.
    pub(crate) fn dropped(&mut self) -> Option<Vec<u8>> {
        match self.0 {}
    }

    /// Never called.
    pub(crate) fn scale(&self) -> f64 {
        match self.0 {}
    }
}
