use super::ivec2::IVec2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Cardinal {
    Up,
    Right,
    Down,
    Left,
}

impl Cardinal {
    pub const fn to_delta(self) -> IVec2 {
        match self {
            Self::Up => IVec2 { x: 0, y: -1 },
            Self::Right => IVec2 { x: 1, y: 0 },
            Self::Down => IVec2 { x: 0, y: 1 },
            Self::Left => IVec2 { x: -1, y: 0 },
        }
    }
}

impl From<Cardinal> for IVec2 {
    fn from(value: Cardinal) -> Self {
        value.to_delta()
    }
}
