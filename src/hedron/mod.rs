use crate::{
    collections::ord_vec::OrdVec,
    math::{
        ivec2::{IVec2, IhVec2},
        qturns::QTurns,
    },
    tile::Tile,
};

pub mod parse;

/// A shape made up of tiles
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Hedron {
    /// Origin in units of half-tilelength units
    pub origin: IhVec2,
    /// Ordering is not technically *required*, it just makes the display and equivalence a little nicer
    pub tiles: OrdVec<Tile>,
}

impl Hedron {
    pub fn new(origin: IhVec2, tiles: OrdVec<Tile>) -> Self {
        Self { origin, tiles }
    }

    /// Update the positions of every [`Tile`] in `self` according to a translation
    ///
    /// NOTE: Does not apply overlap rules, Only performs transformation!
    pub fn translate(&mut self, delta: IVec2) {
        self.origin += delta;
        // SAFETY: global translation does not change order
        unsafe {
            self.tiles.update_unchecked(|tiles| {
                for Tile { pos, .. } in tiles {
                    pos.x += delta.x;
                    pos.y += delta.y;
                }
            })
        };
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
        self.tiles.update(|tiles| {
            for Tile { pos, .. } in tiles {
                *pos = IVec2 {
                    x: (hu_origin.x2 + sub_x * (2 * pos.y + 1 - hu_origin.y2)) / 2,
                    y: (hu_origin.y2 + sub_y * (2 * pos.x + 1 - hu_origin.x2)) / 2,
                };
            }
        });
    }
}

impl std::fmt::Display for IhVec2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use parse::COORD_SEP;
        use std::fmt::Write as _;

        let IhVec2 { x2, y2 } = self;

        (x2 & !1).fmt(f)?;
        if x2 & 1 != 0 {
            f.write_str(".5")?;
        }

        f.write_char(COORD_SEP)?;

        (y2 & !1).fmt(f)?;
        if y2 & 1 != 0 {
            f.write_str(".5")?;
        }

        Ok(())
    }
}

impl std::fmt::Display for Hedron {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use parse::{ORIGIN_SEP, ROW_SEP, SKIP_SYMBOL};
        use std::fmt::Write as _;

        self.origin.fmt(f)?;

        f.write_char(ORIGIN_SEP)?;

        let sorted = &self.tiles;

        let mut prev_y = None;
        let mut prev_x = None;
        for tile in sorted {
            let IVec2 { x, y } = tile.pos;

            if let Some(prev_y) = prev_y.replace(y)
                && prev_y != y
            {
                for _ in prev_y..y {
                    f.write_char(ROW_SEP)?;
                }
                prev_x = None;
            }

            if let Some(prev_x) = prev_x.replace(x)
                && prev_x != x
            {
                for _ in prev_x..x {
                    f.write_char(SKIP_SYMBOL)?;
                }
            }

            f.write_char(tile.on_overlap.as_char())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity_rotation() {
        let mut hedron: Hedron = r"0/0:###".parse().unwrap();
        let expect = hedron.clone();
        hedron.rotate(QTurns::N0);
        assert_eq!(hedron, expect, "\n  left: {hedron}\n right: {expect}");
    }

    #[test]
    fn test_rotate_1() {
        let mut hedron: Hedron = r"0/0:###".parse().unwrap();
        let mut expect: Hedron = r"0/2:#\#\#".parse().unwrap();
        expect.translate(IVec2 { x: 0, y: -2 });
        // expect.tiles.sort_unstable();
        hedron.rotate(QTurns::N1);
        // hedron.tiles.sort_unstable();
        assert_eq!(hedron, expect, "\n  left: {hedron}\n right: {expect}");
    }
}
