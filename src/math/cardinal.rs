use super::ivec2::IVec2;
use std::iter::{Chain, RepeatN, repeat_n};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Cardinal {
    Up,
    Right,
    Down,
    Left,
}
use Cardinal::*;

impl Cardinal {
    pub fn iter_from_x(x: i32) -> RepeatN<Self> {
        repeat_n(if x < 0 { Left } else { Right }, x.unsigned_abs() as usize)
    }

    pub fn iter_from_y(y: i32) -> RepeatN<Self> {
        repeat_n(if y < 0 { Up } else { Down }, y.unsigned_abs() as usize)
    }

    /// Vertical, then horizontal
    pub fn iter_from(v: IVec2) -> Chain<RepeatN<Self>, RepeatN<Self>> {
        Self::iter_from_y(v.y).chain(Self::iter_from_x(v.x))
    }

    pub const fn reverse(self) -> Self {
        // equivalent to flipping the `0b10` bit
        match self {
            Up => Down,
            Right => Left,
            Down => Up,
            Left => Right,
        }
    }

    pub const fn to_delta(self) -> IVec2 {
        match self {
            Up => IVec2 { x: 0, y: -1 },
            Right => IVec2 { x: 1, y: 0 },
            Down => IVec2 { x: 0, y: 1 },
            Left => IVec2 { x: -1, y: 0 },
        }
    }
}

impl From<Cardinal> for IVec2 {
    fn from(value: Cardinal) -> Self {
        value.to_delta()
    }
}
