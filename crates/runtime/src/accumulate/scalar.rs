//! The scalar types an accumulated array may hold, and the type each holds its changes in.

/// A scalar an accumulated array may hold, with the type a private copy holds its changes in.
/// The changes' additive identity, the value a private copy starts at, is
/// [`Kind::identity_word`](super::Kind).
pub(super) trait Scalar: Copy {
    /// The type of a change to this scalar: itself, or for an unsigned integer the signed
    /// integer one width wider, so that a negative change fits.
    type Change: Scalar<Change = Self::Change>;

    /// `self + other`, two changes added, or `None` when an integer sum overflows. Floats never
    /// fail.
    fn combine(self, other: Self) -> Option<Self>;

    /// `self + change`, the array's value and the loop's change to it, or `None` when the
    /// result does not fit the scalar's type.
    fn apply(self, change: Self::Change) -> Option<Self>;
}

/// Implements [`Scalar`] for signed integer types: changes of the same type, checked addition.
macro_rules! signed_scalar {
    ($($ty:ty),*) => {$(
        impl Scalar for $ty {
            type Change = Self;

            fn combine(self, other: Self) -> Option<Self> {
                self.checked_add(other)
            }

            fn apply(self, change: Self) -> Option<Self> {
                self.checked_add(change)
            }
        }
    )*};
}

signed_scalar!(i8, i16, i32, i64, i128);

/// Implements [`Scalar`] for unsigned integer types, each with its change type: the result is
/// computed in the change type and must fit back in the scalar's.
macro_rules! unsigned_scalar {
    ($($ty:ty => $change:ty),*) => {$(
        impl Scalar for $ty {
            type Change = $change;

            fn combine(self, other: Self) -> Option<Self> {
                self.checked_add(other)
            }

            fn apply(self, change: $change) -> Option<Self> {
                <$change>::from(self)
                    .checked_add(change)
                    .and_then(|sum| Self::try_from(sum).ok())
            }
        }
    )*};
}

unsigned_scalar!(u8 => i16, u16 => i32, u32 => i64, u64 => i128);

/// Implements [`Scalar`] for float types: plain addition. Their identity is `-0.0`, which unlike
/// `0.0` leaves `-0.0` unchanged.
macro_rules! float_scalar {
    ($($ty:ty),*) => {$(
        impl Scalar for $ty {
            type Change = Self;

            fn combine(self, other: Self) -> Option<Self> {
                Some(self + other)
            }

            fn apply(self, change: Self) -> Option<Self> {
                Some(self + change)
            }
        }
    )*};
}

float_scalar!(f32, f64);
