//! The scalar types an accumulated array may hold, and the type each holds its changes in.
//!
//! An integer's change is the signed integer one width wider: an unsigned change can be
//! negative, since `-=` is allowed, and a chunk's running change can pass the element's range
//! while the final total fits (decision 0030). Only the result added into the array must fit.

/// A type a private copy holds changes in, with their checked addition. Its additive identity,
/// the value a private copy starts at, is [`Kind::identity_word`](super::Kind).
pub(super) trait Change: Copy {
    /// `self + other`, two changes added, or `None` when an integer sum overflows. Floats never
    /// fail.
    fn combine(self, other: Self) -> Option<Self>;
}

/// A scalar an accumulated array may hold, with the type a private copy holds its changes in.
pub(super) trait Scalar: Copy {
    /// The type of a change to this scalar: the signed integer one width wider for an integer,
    /// the float itself for a float.
    type Change: Change;

    /// `self + change`, the array's value and the loop's change to it, or `None` when the
    /// result does not fit the scalar's type.
    fn apply(self, change: Self::Change) -> Option<Self>;
}

/// Implements [`Change`] for the integer change types: checked addition.
macro_rules! integer_change {
    ($($ty:ty),*) => {$(
        impl Change for $ty {
            fn combine(self, other: Self) -> Option<Self> {
                self.checked_add(other)
            }
        }
    )*};
}

integer_change!(i16, i32, i64, i128);

/// Implements [`Scalar`] for integer types, each with its change type: the result is computed
/// in the change type and must fit back in the scalar's.
macro_rules! integer_scalar {
    ($($ty:ty => $change:ty),*) => {$(
        impl Scalar for $ty {
            type Change = $change;

            fn apply(self, change: $change) -> Option<Self> {
                <$change>::from(self)
                    .checked_add(change)
                    .and_then(|sum| Self::try_from(sum).ok())
            }
        }
    )*};
}

integer_scalar!(
    i8 => i16, i16 => i32, i32 => i64, i64 => i128,
    u8 => i16, u16 => i32, u32 => i64, u64 => i128
);

/// Implements [`Change`] and [`Scalar`] for float types: plain addition, and changes of the
/// float's own type. Their identity is `-0.0`, which unlike `0.0` leaves `-0.0` unchanged.
macro_rules! float_scalar {
    ($($ty:ty),*) => {$(
        impl Change for $ty {
            fn combine(self, other: Self) -> Option<Self> {
                Some(self + other)
            }
        }

        impl Scalar for $ty {
            type Change = Self;

            fn apply(self, change: Self) -> Option<Self> {
                Some(self + change)
            }
        }
    )*};
}

float_scalar!(f32, f64);
