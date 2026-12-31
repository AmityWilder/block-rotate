use crate::math::ivec2::IVec2;
use overlap_action::OverlapAction;

pub mod overlap_action;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Tile {
    pub pos: IVec2,
    pub on_overlap: OverlapAction,
}

impl PartialOrd for Tile {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Tile {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.pos.y.cmp(&other.pos.y) {
            std::cmp::Ordering::Equal => {}
            ord => return ord,
        }
        match self.pos.x.cmp(&other.pos.x) {
            std::cmp::Ordering::Equal => {}
            ord => return ord,
        }
        self.on_overlap.cmp(&other.on_overlap)
    }
}
