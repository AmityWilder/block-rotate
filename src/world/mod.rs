use crate::{
    collections::ord_vec::OrdVec,
    hedron::Hedron,
    math::{cardinal::Cardinal, ivec2::IVec2},
    tile::{Tile, overlap_action::OverlapAction},
};
use std::{
    collections::{BTreeSet, HashSet},
    range::Range,
};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct World {
    /// Ordering is not technically *required*, it just allows binary searching for neighbors
    tiles: OrdVec<Tile>,
}

impl World {
    pub const fn new() -> Self {
        Self {
            tiles: OrdVec::new(),
        }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            tiles: OrdVec::with_capacity(capacity),
        }
    }

    /// Clears the hedron's tiles and inserts them into self
    ///
    /// Does not apply [`Self::can_insert`] rules or `on_overlap` effects
    pub fn insert_hedron(&mut self, hedron: Hedron) {
        self.tiles.extend(hedron.tiles.into_vec());
    }

    /// Does not apply [`Self::can_insert`] rules or `on_overlap` effects
    pub fn insert(&mut self, tile: Tile) {
        self.tiles.insert(tile);
    }

    pub const fn tiles(&self) -> &[Tile] {
        self.tiles.as_slice()
    }

    /// There is no `get_mut` because modifying or rearranging tiles could mean they would no longer be sorted
    pub fn get(&self, pos: &IVec2) -> &[Tile] {
        self.tiles.get_by(|tile| tile.pos.cmp(pos))
    }

    pub fn retain(&mut self, f: impl FnMut(&Tile) -> bool) {
        self.tiles.retain(f);
    }

    #[must_use = "use `clear_pos` instead if you aren't using the return"]
    pub fn drain_pos(&mut self, pos: &IVec2) -> std::vec::Drain<'_, Tile> {
        self.tiles.drain_by(|tile| tile.pos.cmp(pos))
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
        is_enterable(self.get(pos))
    }

    /// Test if the position is either enterable or can itself be moved in `dir`
    pub fn can_move(&self, from: IVec2, dir: Cardinal) -> bool {
        let at_pos = self.get(&from);
        is_enterable(at_pos) || !is_immovable(at_pos) && self.can_move(from + dir.to_delta(), dir)
    }

    fn movement_dependencies<F>(&self, from: IVec2, dir: Cardinal, visit: &mut F)
    where
        F: FnMut(IVec2, Range<usize>),
    {
        let range = self.tiles.search_by_key(&from, |tile| tile.pos);
        let at_pos = &self.tiles[range];
        if !is_enterable(at_pos) {
            // need to move
            visit(from, range);
            debug_assert!(
                !is_immovable(at_pos),
                "should have ensured `can_move` prior to dependency search"
            );
            self.movement_dependencies(from + dir.to_delta(), dir, visit)
        }
    }

    /// Apply `on_overlap` rules between `hedron` and overlapping tiles.
    /// Assumes `can_insert_hedron` is true.
    pub fn apply(&mut self, hedron: &Hedron, dir: Cardinal) {
        debug_assert!(self.can_insert_hedron(hedron, dir));
        let mut remove_positions = HashSet::new();
        for tile in &hedron.tiles {
            if matches!(tile.on_overlap, OverlapAction::Kill) {
                remove_positions.insert(tile.pos);
            }
        }
        self.retain(|tile| !remove_positions.contains(&tile.pos));

        // induction
        if cfg!(debug_assertions) {
            for chunk in self.tiles.chunk_by(|a, b| a.pos == b.pos) {
                let non_transparent = chunk
                    .iter()
                    .filter(|tile| !tile.on_overlap.is_transparent())
                    .count();
                debug_assert!(non_transparent <= 1, "rules should be upheld");
            }
        }

        // relies on the assumption that, until sorted, the ranges will still be the same
        // even if the positions are changed
        let mut to_move = HashSet::new();
        for tile in &hedron.tiles {
            if tile.on_overlap == OverlapAction::Move {
                self.movement_dependencies(tile.pos, dir, &mut |_pos, range| {
                    to_move.insert(range);
                });
            }
        }
        self.tiles.update(|tiles| {
            for range in to_move {
                for tile in &mut tiles[range] {
                    tile.pos += dir.to_delta();
                }
            }
        });
    }
}

fn is_enterable(tiles: &[Tile]) -> bool {
    tiles.iter().all(|tile| tile.on_overlap.is_transparent())
}

fn is_immovable(tiles: &[Tile]) -> bool {
    tiles.iter().any(|tile| tile.on_overlap.is_immovable())
}
