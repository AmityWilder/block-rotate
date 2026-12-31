use crate::{
    hedron::Hedron,
    math::{cardinal::Cardinal, ivec2::IVec2},
    tile::{Tile, overlap_action::OverlapAction},
};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct World {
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

    /// Clears the hedron's tiles
    pub fn insert_hedron(&mut self, hedron: &mut Hedron) {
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

    pub fn get(&self, pos: IVec2) -> Option<&[Tile]> {
        match self.tiles.binary_search_by_key(&pos, |tile| tile.pos) {
            Ok(i) => {
                let start = self.tiles[..i].partition_point(|tile| tile.pos == pos);
                let tail = &self.tiles[start..];
                let end = tail.partition_point(|tile| tile.pos == pos);
                Some(&tail[..end])
            }
            Err(_) => None,
        }
    }

    pub fn get_mut(&mut self, pos: IVec2) -> Option<&mut [Tile]> {
        match self.tiles.binary_search_by_key(&pos, |tile| tile.pos) {
            Ok(i) => {
                let start = self.tiles[..i].partition_point(|tile| tile.pos == pos);
                let tail = &mut self.tiles[start..];
                let end = tail.partition_point(|tile| tile.pos == pos);
                Some(&mut tail[..end])
            }
            Err(_) => None,
        }
    }

    pub fn can_move(&self, from: IVec2, dir: Cardinal) -> bool {
        self.get(from).is_none_or(|tiles| {
            tiles
                .iter()
                .all(|tile| matches!(tile.on_overlap, OverlapAction::None))
                || self.can_move(from + dir.to_delta(), dir)
        })
    }
}
