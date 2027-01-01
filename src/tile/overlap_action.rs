use crate::hedron::parse::{DENY_SYMBOL, HARD_SYMBOL, KILL_SYMBOL, MOVE_SYMBOL, NONE_SYMBOL};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum OverlapAction {
    /// Allow intersection
    #[default]
    None,
    /// Reject attempts to overlap
    Deny,
    /// Shove the overlapped tile and tiles behind it, if there's space
    Move,
    /// Destroy the overlapped tile
    Kill,
    /// Reject attempts to overlap and cannot be pushed
    Hard,
}

impl OverlapAction {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Deny => "deny",
            Self::Move => "move",
            Self::Kill => "kill",
            Self::Hard => "hard",
        }
    }

    pub const fn as_char(self) -> char {
        match self {
            Self::None => NONE_SYMBOL,
            Self::Deny => DENY_SYMBOL,
            Self::Move => MOVE_SYMBOL,
            Self::Kill => KILL_SYMBOL,
            Self::Hard => HARD_SYMBOL,
        }
    }

    pub const fn from_char(c: char) -> Option<Self> {
        Some(match c {
            NONE_SYMBOL => Self::None,
            DENY_SYMBOL => Self::Deny,
            MOVE_SYMBOL => Self::Move,
            KILL_SYMBOL => Self::Kill,
            HARD_SYMBOL => Self::Hard,
            _ => return None,
        })
    }

    /// Ignores collision
    pub const fn is_transparent(self) -> bool {
        // `Kill` allows collision, because colliding with it destroys the thing being collided
        matches!(self, Self::None | Self::Kill)
    }

    pub const fn is_immovable(self) -> bool {
        matches!(self, Self::Hard)
    }
}

impl std::fmt::Display for OverlapAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
