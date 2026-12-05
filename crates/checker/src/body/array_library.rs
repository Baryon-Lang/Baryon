//! `Array` functions written in Baryon (decision 0038) and called through `Array`, as
//! `numpy.loadtxt` became `Array.loadtxt` (decision 0043): `Array.interp(x, xp, fp)`
//! (decision 0069), `NumPy`'s piecewise linear interpolation of points, and `Array.arange` and
//! `Array.linspace` (roadmap 1.14.7), `NumPy`'s evenly spaced numbers.
//!
//! The work is the function of the same name in `<std>/arrays.byn`. The call is checked as a
//! call of that function, so its arguments, keywords and defaults are the function's: `interp`
//! takes `x`, `xp` and `fp` as `Array[f64, 1]`, with `left`, `right` and `period` optional
//! `f64`s. `arange` and `linspace` are overloaded (decision 0067), one function for whole
//! numbers and one for floats, so `Array.arange(5)` is an `Array[int, 1]` and
//! `Array.arange(0.0, 1.0, 0.25)` an `Array[f64, 1]`, as `NumPy` gives.

use super::Body;
use super::calls::Arguments;
use syntax::NodeId;
use types::Type;

impl<'db> Body<'db> {
    /// `Array.interp(…)`, `Array.arange(…)` or `Array.linspace(…)`, the function `name`,
    /// checked as the library's function of that name.
    pub(super) fn array_library(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let callee = format!("Array.{name}");
        let Some((file, function)) = self.library_function("arrays", name) else {
            self.untyped(arguments);
            let message = format!("`{callee}` is missing from the standard library");
            return self.lowerer.error(
                node,
                &message,
                "cannot be typed",
                Some("the compiler adds the library's files to every package (decision 0038)"),
            );
        };
        self.call_item(node, &callee, file, function, arguments)
    }
}
