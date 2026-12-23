//! Calls of the standard modules whose functions the compiler builds in: which modules those are,
//! and which part of the checker types each one's calls.

use super::Body;
use super::calls::Arguments;
use syntax::NodeId;
use types::Type;

/// The standard modules whose calls [`Body::module_call`] types itself.
pub(super) const TYPED_MODULES: [&str; 7] = [
    "fits",
    "netCDF4",
    "h5by",
    "subprocess",
    "warnings",
    "bytest",
    "gpu",
];

impl<'db> Body<'db> {
    /// The call `node` of `module.member(arguments)`, where `module` is one of the standard
    /// modules whose calls the checker types itself: `fits` (decision 0044), `netCDF4`
    /// (decision 0047), `h5by` (decision 0052), `gpu` (decision 0093), `subprocess`
    /// (decision 0036), `bytest` or `warnings` (decision 0082). `expected` is the type the
    /// context needs, which types `fits.getdata` and `gpu.zeros`.
    pub(super) fn module_call(
        &mut self,
        node: NodeId,
        (module, member): (&str, &str),
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        match module {
            "fits" => self.fits_call(node, member, arguments, expected),
            "netCDF4" => self.netcdf_call(node, member, arguments),
            "h5by" => self.h5by_call(node, member, arguments),
            "gpu" => self.gpu_call(node, member, arguments, expected),
            "warnings" => self.warnings_call(node, member, arguments),
            "bytest" => self.bytest_call(node, member, arguments),
            _ => self.subprocess_call(node, member, arguments),
        }
    }
}
