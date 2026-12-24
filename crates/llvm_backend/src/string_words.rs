//! The everyday methods of `str` (roadmap 1.7.74), `count`, `isdigit`, `title`, `splitlines`,
//! `ljust`, `rjust` and `center`, `chr` and `ord` (roadmap 1.7.71), and `isalpha` and the tests
//! beside it, `capitalize`, `swapcase` and `zfill` (roadmap 1.7.91): what each passes to its
//! runtime function. The [`string_methods`](crate::string_methods) module, which writes every
//! other method, makes the calls.
//!
//! What Python raises an error for that is a mistake in the program, a fill that is not one
//! character or a code point that is no character, is checked before the call and panics where
//! the source calls it.

use crate::Unsupported;
use crate::function::Function;
use crate::panic::Failure;
use crate::string_methods::{Returns, shape};
use mir::{Argument, TextMethod};

/// A runtime function, what it returns, and the LLVM arguments of the call.
pub(crate) type RuntimeCall = (&'static str, Returns, Vec<String>);

impl<'db> Function<'_, '_, 'db> {
    /// The call of the runtime function for `method`, one of this module's, with `arguments`,
    /// after the checks Python makes of them.
    pub(crate) fn everyday_text(
        &mut self,
        method: TextMethod,
        arguments: &[Argument<'db>],
    ) -> Result<RuntimeCall, Unsupported> {
        let shape = |count| shape(method, arguments, count);
        Ok(match method {
            TextMethod::Count => {
                shape(4)?;
                let values = vec![
                    self.text_value(&arguments[0])?,
                    self.text_value(&arguments[1])?,
                    self.position(&arguments[2])?,
                    self.position(&arguments[3])?,
                ];
                ("baryon_rt_str_count", Returns::Integer, values)
            }
            TextMethod::IsDigit => {
                shape(1)?;
                let values = vec![self.text_value(&arguments[0])?];
                ("baryon_rt_str_is_digit", Returns::Boolean, values)
            }
            TextMethod::IsAlphabetic
            | TextMethod::IsAlphanumeric
            | TextMethod::IsDecimal
            | TextMethod::IsNumeric
            | TextMethod::IsWhitespace
            | TextMethod::IsLower
            | TextMethod::IsUpper => {
                shape(1)?;
                let kind = match method {
                    TextMethod::IsAlphabetic => 0,
                    TextMethod::IsAlphanumeric => 1,
                    TextMethod::IsDecimal => 2,
                    TextMethod::IsNumeric => 3,
                    TextMethod::IsWhitespace => 4,
                    TextMethod::IsLower => 5,
                    _ => 6,
                };
                let values = vec![self.text_value(&arguments[0])?, format!("i32 {kind}")];
                ("baryon_rt_str_is_kind", Returns::Boolean, values)
            }
            TextMethod::Title | TextMethod::Capitalize | TextMethod::SwapCase => {
                shape(1)?;
                let symbol = match method {
                    TextMethod::Title => "baryon_rt_str_title",
                    TextMethod::Capitalize => "baryon_rt_str_capitalize",
                    _ => "baryon_rt_str_swap_case",
                };
                let values = vec![self.text_value(&arguments[0])?];
                (symbol, Returns::Text, values)
            }
            TextMethod::ZeroFill => {
                shape(2)?;
                let text = self.text_value(&arguments[0])?;
                let width = self.position(&arguments[1])?;
                ("baryon_rt_str_zero_fill", Returns::Text, vec![text, width])
            }
            TextMethod::SplitLines => {
                shape(2)?;
                let text = self.text_value(&arguments[0])?;
                let keep = format!("i1 zeroext {}", self.owned_value(&arguments[1])?);
                ("baryon_rt_str_split_lines", Returns::List, vec![text, keep])
            }
            TextMethod::PadEnd | TextMethod::PadStart | TextMethod::Center => {
                shape(3)?;
                let text = self.text_value(&arguments[0])?;
                let width = self.position(&arguments[1])?;
                let fill = self.text_value(&arguments[2])?;
                self.one_character(
                    &fill,
                    "the fill character must be exactly one character long",
                );
                let side = match method {
                    TextMethod::PadStart => 1,
                    TextMethod::PadEnd => 2,
                    _ => 0,
                };
                let values = vec![text, width, fill, format!("i32 {side}")];
                ("baryon_rt_str_pad", Returns::Text, values)
            }
            TextMethod::FromCode => {
                shape(1)?;
                let code = self.owned_value(&arguments[0])?;
                let inside = self.emit(&format!("icmp ult i64 {code}, {}", 0x0011_0000));
                let message = "`chr` of a number that is not in range(0x110000)".to_owned();
                self.check(&inside, &Failure::Message(message));
                let above = self.emit(&format!("sub i64 {code}, {}", 0xd800));
                let character = self.emit(&format!("icmp uge i64 {above}, {}", 0x0800));
                let message = "`chr` of a surrogate, 0xd800 to 0xdfff, which is no character";
                self.check(&character, &Failure::Message(message.to_owned()));
                let values = vec![format!("i64 {code}")];
                ("baryon_rt_str_from_code", Returns::Text, values)
            }
            TextMethod::CodeOf => {
                shape(1)?;
                let text = self.text_value(&arguments[0])?;
                self.one_character(&text, "`ord` of a `str` that is not one character long");
                ("baryon_rt_str_code_of", Returns::Integer, vec![text])
            }
            _ => self.text_search(method, arguments)?,
        })
    }

    /// The number `argument` passes `Owned`, as an LLVM operand.
    fn owned_value(&mut self, argument: &Argument<'db>) -> Result<String, Unsupported> {
        let Argument::Owned(operand) = argument else {
            return Err(Unsupported::new("a number that is not owned"));
        };
        Ok(self.value(operand)?.0)
    }

    /// The `i64` that `argument` passes, as an LLVM call argument.
    pub(crate) fn position(&mut self, argument: &Argument<'db>) -> Result<String, Unsupported> {
        Ok(format!("i64 {}", self.owned_value(argument)?))
    }

    /// Checks that `text`, the LLVM arguments of a `str`, is one character long, and panics
    /// with `message` otherwise.
    fn one_character(&mut self, text: &str, message: &str) {
        self.declare(
            "baryon_rt_str_length",
            "declare i64 @baryon_rt_str_length(ptr, i64) nounwind",
        );
        let length = self.emit(&format!("call i64 @baryon_rt_str_length({text})"));
        let one = self.emit(&format!("icmp eq i64 {length}, 1"));
        self.check(&one, &Failure::Message(message.to_owned()));
    }
}
