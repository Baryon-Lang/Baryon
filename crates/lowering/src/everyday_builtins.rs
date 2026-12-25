//! Python's everyday built-in functions (roadmap 1.7.69 and 1.7.71). `any` and `all` are the
//! `generators` module's, `next` with a default the `next_value` module's, and `divmod` and `pow`
//! the `number_builtins` module's. `_carrying_product`, which only the library can name, is the
//! `random` module's. `chr(code)` and `ord(character)` are [`TextMethod::FromCode`] and
//! [`TextMethod::CodeOf`] calls, which panic for a number that is no character and for text that is
//! not one character. `hex`, `bin` and `oct` are the `formatted` module's. `len` of a tuple is a
//! constant (roadmap 1.7.121.4).

use crate::builder::Builder;
use mir::{Argument, Builtin, Constant, Operand, Place, Rvalue, TextMethod};
use syntax::NodeId;

impl Builder<'_> {
    /// Writes the call `node` of the built-in `name` with `arguments` into `place`, and returns
    /// whether it is one of this module's.
    pub(crate) fn everyday_builtin(
        &mut self,
        place: &Place,
        name: &str,
        arguments: &[NodeId],
        node: NodeId,
    ) -> bool {
        let (method, argument) = match (name, arguments) {
            ("any" | "all", &[values]) => {
                self.truth_of_values(place.clone(), name == "all", values, node);
                return true;
            }
            ("next", &[iterator, default]) => {
                self.next_or_default(place, (iterator, default), node);
                return true;
            }
            ("cut" | "qcut", _) => {
                self.frame_bins(place.clone(), name, node);
                return true;
            }
            ("divmod", &[left, right]) => {
                self.quotient_and_remainder(place.clone(), (left, right), node);
                return true;
            }
            ("pow", &[base, exponent]) => {
                self.power_call(place.clone(), (base, exponent), node);
                return true;
            }
            ("hex" | "bin" | "oct", &[value]) => {
                self.digits_of_value(place.clone(), name, value, node);
                return true;
            }
            ("_carrying_product", &[a, b, carry]) => {
                self.carrying_product(place.clone(), [a, b, carry], node);
                return true;
            }
            ("chr", &[code]) => {
                let code = self.operand_as(code, self.int_type());
                (TextMethod::FromCode, Argument::Owned(code))
            }
            ("ord", &[character]) => {
                let character = self.borrow(character);
                (TextMethod::CodeOf, Argument::Borrow(character))
            }
            _ => return false,
        };
        self.text_call(place.clone(), Builtin::Text(method), vec![argument], node);
        true
    }

    /// `len(t)` of a tuple into `place`: `count`, which its type gives. The tuple `argument` is
    /// still evaluated, as in Python, since it may be a call that prints.
    pub(crate) fn tuple_length(
        &mut self,
        place: Place,
        count: usize,
        argument: NodeId,
        node: NodeId,
    ) {
        self.borrow(argument);
        let count = i128::try_from(count).unwrap_or_default();
        let length = Operand::Constant(Constant::integer(self.int_type(), count));
        self.assign(place, Rvalue::Use(length), node);
    }
}
