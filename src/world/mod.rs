use std::range::Range;

use crate::{
    hedron::Hedron,
    math::{cardinal::Cardinal, ivec2::IVec2},
    tile::{Tile, overlap_action::OverlapAction},
};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct World {
    /// Must be sorted
    tiles: Vec<Tile>,
}

impl FromIterator<Tile> for World {
    fn from_iter<I: IntoIterator<Item = Tile>>(iter: I) -> Self {
        let mut tiles = Vec::from_iter(iter);
        // equal `Tile`s are identical
        tiles.sort_unstable();
        Self { tiles }
    }
}

impl Extend<Tile> for World {
    fn extend<I: IntoIterator<Item = Tile>>(&mut self, iter: I) {
        self.tiles.extend(iter);
        // equal `Tile`s are identical
        self.tiles.sort_unstable();
    }
}

impl World {
    pub const fn new() -> Self {
        Self { tiles: Vec::new() }
    }

    /// Clears the hedron's tiles and inserts them into self
    pub fn insert_hedron(&mut self, hedron: &mut Hedron) {
        // TODO: destroy tiles where there are Kill
        if hedron.tiles.len() == 1 {
            self.insert(hedron.tiles.pop().unwrap());
        } else {
            self.tiles.append(&mut hedron.tiles);
            // equal `Tile`s are identical
            self.tiles.sort_unstable();
        }
    }

    pub fn insert(&mut self, value: Tile) {
        let (Ok(index) | Err(index)) = self.tiles.binary_search(&value);
        self.tiles.insert(index, value);
    }

    /// There is no `tiles_mut` because modifying or rearranging tiles could mean they would no longer be sorted
    pub const fn tiles(&self) -> &[Tile] {
        self.tiles.as_slice()
    }

    fn get_range(&self, pos: &IVec2) -> Option<Range<usize>> {
        self.tiles
            .binary_search_by_key(pos, |tile| tile.pos)
            .ok()
            .map(|i| {
                let start = self.tiles[..i].partition_point(|tile| tile.pos == *pos);
                let len = self.tiles[start..].partition_point(|tile| tile.pos == *pos);
                Range {
                    start,
                    end: start + len,
                }
            })
    }

    /// There is no `get_mut` because modifying or rearranging tiles could mean they would no longer be sorted
    pub fn get(&self, pos: &IVec2) -> Option<&[Tile]> {
        self.get_range(pos).map(|range| &self.tiles[range])
    }

    pub fn retain(&mut self, f: impl FnMut(&Tile) -> bool) {
        self.tiles.retain(f);
    }

    #[must_use = "use `clear_pos` instead if you aren't using the return"]
    pub fn drain_pos(&mut self, pos: &IVec2) -> Option<std::vec::Drain<'_, Tile>> {
        self.get_range(pos).map(|range| self.tiles.drain(range))
    }

    pub fn clear_pos(&mut self, pos: &IVec2) {
        _ = self.drain_pos(pos);
    }

    /// `dir` is needed in case any tile in `hedron` is [`OverlapAction::Move`],
    /// since that tile would need to move any overlapped tiles in that direction
    pub fn can_insert_hedron(&self, hedron: &Hedron, dir: Cardinal) -> bool {
        hedron.tiles.iter().all(|tile| self.can_insert(tile, dir))
    }

    /// `dir` is needed in case any `tile` is [`OverlapAction::Move`],
    /// since it would need to move any overlapped tiles in that direction
    pub fn can_insert(&self, tile: &Tile, dir: Cardinal) -> bool {
        // transparent can always insert
        tile.on_overlap.is_transparent()
            || if tile.on_overlap == OverlapAction::Move {
                self.can_move(tile.pos, dir)
            } else {
                self.can_enter(&tile.pos)
            }
    }

    /// Test if the position only contains tranparent tiles
    pub fn can_enter(&self, pos: &IVec2) -> bool {
        self.get(pos).is_none_or(is_enterable)
    }

    /// Test if the position is either enterable or can itself be moved in `dir`
    pub fn can_move(&self, from: IVec2, dir: Cardinal) -> bool {
        self.get(&from).is_none_or(|at_pos| {
            is_enterable(at_pos)
                || !is_immovable(at_pos) && self.can_move(from + dir.to_delta(), dir)
        })
    }
}

fn is_enterable(tiles: &[Tile]) -> bool {
    tiles.iter().all(|tile| tile.on_overlap.is_transparent())
}

fn is_immovable(tiles: &[Tile]) -> bool {
    tiles.iter().any(|tile| tile.on_overlap.is_immovable())
}
