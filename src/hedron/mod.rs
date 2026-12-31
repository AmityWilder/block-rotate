use crate::{
    math::{
        ivec2::{IVec2, IhVec2},
        qturns::QTurns,
    },
    tile::Tile,
};

/// A shape made up of tiles
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Hedron {
    /// Origin in units of half-tilelength units
    pub origin: IhVec2,
    pub tiles: Vec<Tile>,
}

impl Hedron {
    pub fn new(origin: IhVec2, tiles: Vec<Tile>) -> Self {
        Self { origin, tiles }
    }

    /// Update the positions of every [`Tile`] in `self` according to a translation
    ///
    /// NOTE: Does not apply overlap rules, Only performs transformation!
    pub fn translate(&mut self, delta: IVec2) {
        self.origin += delta;
        for Tile { pos, .. } in &mut self.tiles {
            pos.x += delta.x;
            pos.y += delta.y;
        }
    }

    /// Update the positions of every [`Tile`] in `self` according to a counter-clockwise rotation about the origin
    ///
    /// NOTE: Does not apply overlap rules, Only performs transformation!
    pub fn rotate(&mut self, qturns: QTurns) {
        let (sub_x, sub_y) = match qturns {
            QTurns::N0 => return, // no change
            QTurns::N1 => (1, -1),
            QTurns::N2 => (-1, -1),
            QTurns::N3 => (-1, 1),
        };
        let hu_origin = self.origin;
        for Tile { pos, .. } in &mut self.tiles {
            pos.x = (hu_origin.x2 + sub_x * (2 * pos.y + 1 - hu_origin.y2)) / 2;
            pos.y = (hu_origin.y2 + sub_y * (2 * pos.x + 1 - hu_origin.x2)) / 2;
        }
    }
}
