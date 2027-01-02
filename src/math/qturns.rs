/// Quarter Turns
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum QTurns {
    #[default]
    N0 = 0,
    N1 = 1,
    N2 = 2,
    N3 = 3,
}

impl QTurns {
    pub const COUNTER_CWISE: Self = Self::N1;
    pub const CWISE: Self = Self::N3;
}

macro_rules! define_qturns_from {
    ($($T:ty),* $(,)?) => {$(
        impl From<$T> for QTurns {
            #[inline]
            fn from(value: $T) -> Self {
                // bitmasking the 2 least significant bits
                // happens to match modular arithmetic perfectly,
                // regardless of signedness.
                match value & 0b11 {
                    0 => Self::N0,
                    1 => Self::N1,
                    2 => Self::N2,
                    3 => Self::N3,
                    // SAFETY: guaranteed by bitmask
                    _ => unsafe { std::hint::unreachable_unchecked() },
                }
            }
        }
    )*};
}

macro_rules! define_qturns_from_signed {
    ($($T:ty),* $(,)?) => {$(
        impl From<$T> for QTurns {
            #[inline]
            fn from(value: $T) -> Self {
                // only the 2 least significant bits matter,
                // regardless of sign.
                Self::from(value.cast_unsigned())
            }
        }
    )*};
}

define_qturns_from! { u8, u16, u32, u64, u128, usize }
define_qturns_from_signed! { i8, i16, i32, i64, i128, isize }

#[test]
fn test_qturns() {
    assert_eq!(QTurns::from(0), QTurns::N0);
    assert_eq!(QTurns::from(1), QTurns::N1);
    assert_eq!(QTurns::from(2), QTurns::N2);
    assert_eq!(QTurns::from(3), QTurns::N3);
    assert_eq!(QTurns::from(4), QTurns::N0);
    assert_eq!(QTurns::from(5), QTurns::N1);
    assert_eq!(QTurns::from(6), QTurns::N2);
    assert_eq!(QTurns::from(7), QTurns::N3);
    assert_eq!(QTurns::from(-1), QTurns::N3);
    assert_eq!(QTurns::from(-2), QTurns::N2);
    assert_eq!(QTurns::from(-3), QTurns::N1);
    assert_eq!(QTurns::from(-4), QTurns::N0);
    assert_eq!(QTurns::from(-5), QTurns::N3);
    assert_eq!(QTurns::from(-6), QTurns::N2);
    assert_eq!(QTurns::from(-7), QTurns::N1);
}
