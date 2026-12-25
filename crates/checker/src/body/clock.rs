//! The standard `time` module's clocks (roadmap 1.13.19, card 61): `time.perf_counter()`,
//! `time.monotonic()` and `time.time()`, each an `f64` of seconds with Python's meaning, and
//! `time.sleep(seconds)` (roadmap 1.7.92).
//!
//! The compiler builds them in, as it builds in `sys.exit` and `os.getenv`, so they are checked
//! here rather than against declared signatures. The rest of the module is `time.byn` in the
//! standard library (roadmap 1.7.155). A member in neither, such as `time.process_time`, is reported
//! as not in Baryon yet.

use super::Body;
use super::calls::Arguments;
use syntax::NodeId;
use types::{Float, Primitive, Type, TypeKind};

/// Whether `member` of `time` is one of the clocks the compiler builds in.
pub(super) fn is_clock(member: &str) -> bool {
    matches!(member, "perf_counter" | "monotonic" | "time")
}

impl<'db> Body<'db> {
    /// `time.member()`, where `member` is one of the clocks [`is_clock`] names: an `f64` of
    /// seconds. A clock takes no arguments, as in Python.
    pub(super) fn clock_call(
        &mut self,
        node: NodeId,
        member: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        if !arguments.positional.is_empty() || !arguments.keywords.is_empty() {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                &format!("`time.{member}` takes no arguments"),
                "wrong arguments",
                Some(&format!("call it as `time.{member}()`")),
            );
        }
        Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)))
    }

    /// `time._local_offset(seconds)`, which only the standard library may call: how many seconds
    /// the computer's own clock is ahead of UTC that long after 1970 began, an `int`. So is
    /// `time._system_number(what)`, a clock in nanoseconds, the process id or the number of
    /// processors (roadmap 1.7.155).
    pub(super) fn number_of_number_call(&mut self, arguments: &Arguments) -> Type<'db> {
        for &given in &arguments.positional {
            self.expression(given, Some(self.int_type()));
        }
        self.int_type()
    }

    /// `time.sleep(seconds)`: one `f64`, and no value.
    pub(super) fn sleep_call(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let (&[seconds], true) = (&arguments.positional[..], arguments.keywords.is_empty()) else {
            self.untyped(arguments);
            return self.lowerer.error(
                node,
                "`time.sleep` takes a number of seconds",
                "wrong arguments",
                Some("for example `time.sleep(0.5)`"),
            );
        };
        let f64 = Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)));
        let found = self.expression(seconds, Some(f64));
        self.expect(seconds, f64, found, "a number of seconds is");
        Type::new(self.db, TypeKind::None)
    }
}
