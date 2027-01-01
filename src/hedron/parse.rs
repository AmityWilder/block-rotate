use crate::{
    IVec2,
    collections::ord_vec::OrdVec,
    hedron::Hedron,
    math::ivec2::IhVec2,
    tile::{Tile, overlap_action::OverlapAction},
};

pub const COORD_SEP: char = '/';
pub const ORIGIN_SEP: char = ':';
pub const ROW_SEP: char = '\\';
pub const SKIP_SYMBOL: char = ' ';
pub const NONE_SYMBOL: char = '*';
pub const DENY_SYMBOL: char = '#';
pub const MOVE_SYMBOL: char = '+';
pub const KILL_SYMBOL: char = '@';
pub const HARD_SYMBOL: char = 'W';

#[inline(always)]
fn as_dyn_err<E: std::error::Error>(x: &E) -> &dyn std::error::Error {
    x
}

/// Expects `.5`; this error represents that *something else* was found
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidHalfError;

impl std::fmt::Display for InvalidHalfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("only `.5` supported for fractional part of coordinate")
    }
}

impl std::error::Error for InvalidHalfError {}

/// Prepends the inner error with "while parsing (x|y):"
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseCoordSubError<const IS_Y: bool, E>(pub E);

impl<const IS_Y: bool, E: std::fmt::Display> std::fmt::Display for ParseCoordSubError<IS_Y, E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "within origin {}-coordinate: {}",
            if IS_Y { 'y' } else { 'x' },
            self.0,
        )
    }
}

impl<const IS_Y: bool, E: std::error::Error + 'static> std::error::Error
    for ParseCoordSubError<IS_Y, E>
{
    #[inline]
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// If `IS_Y` is false, this is the `x` coordinate. Otherwise, it is the `y` coordinate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseCoordErrorsInner<const IS_Y: bool> {
    /// Integer part
    pub ipart: Result<(), ParseCoordSubError<IS_Y, std::num::ParseIntError>>,

    /// Fractional part
    pub fpart: Result<(), ParseCoordSubError<IS_Y, InvalidHalfError>>,
}

impl<const IS_Y: bool> ParseCoordErrorsInner<IS_Y> {
    pub const OK: Self = Self {
        ipart: Ok(()),
        fpart: Ok(()),
    };

    pub fn errors(&self) -> impl Iterator<Item = &dyn std::error::Error> {
        std::iter::chain(
            self.ipart.as_ref().err().map(as_dyn_err),
            self.fpart.as_ref().err().map(as_dyn_err),
        )
    }
}

/// Expects `/`; this error represents that it was not found
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissingOriginSepError;

impl std::fmt::Display for MissingOriginSepError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("origin missing a `/` to separate coordinates")
    }
}

impl std::error::Error for MissingOriginSepError {}

/// Expects `/`; this error represents that it was not found
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissingCoordinateError<const IS_Y: bool>;

impl<const IS_Y: bool> std::fmt::Display for MissingCoordinateError<IS_Y> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "origin missing {}-coordinate",
            if IS_Y { 'y' } else { 'x' }
        )
    }
}

impl<const IS_Y: bool> std::error::Error for MissingCoordinateError<IS_Y> {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseCoordinateError<const IS_Y: bool>(
    pub Result<ParseCoordErrorsInner<IS_Y>, MissingCoordinateError<IS_Y>>,
);

impl<const IS_Y: bool> From<ParseCoordErrorsInner<IS_Y>> for ParseCoordinateError<IS_Y> {
    fn from(e: ParseCoordErrorsInner<IS_Y>) -> Self {
        Self(Ok(e))
    }
}

impl<const IS_Y: bool> From<MissingCoordinateError<IS_Y>> for ParseCoordinateError<IS_Y> {
    fn from(e: MissingCoordinateError<IS_Y>) -> Self {
        Self(Err(e))
    }
}

impl<const IS_Y: bool> ParseCoordinateError<IS_Y> {
    pub const OK: Self = Self(Ok(ParseCoordErrorsInner::OK));

    pub fn errors(&self) -> impl Iterator<Item = &dyn std::error::Error> {
        let (ok, err) = match &self.0 {
            Ok(x) => (Some(x.errors()), None),
            Err(e) => (None, Some(as_dyn_err(e))),
        };
        ok.into_iter().flatten().chain(err)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseOriginErrorsInner {
    pub x: ParseCoordinateError<false>,
    pub y: ParseCoordinateError<true>,
}

impl ParseOriginErrorsInner {
    pub const OK: Self = Self {
        x: ParseCoordinateError::OK,
        y: ParseCoordinateError::OK,
    };

    pub fn errors(&self) -> impl Iterator<Item = &dyn std::error::Error> {
        self.x.errors().chain(self.y.errors())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseOriginErrors {
    /// `/`
    pub sep: Result<ParseOriginErrorsInner, MissingOriginSepError>,
}

impl From<ParseOriginErrorsInner> for ParseOriginErrors {
    fn from(e: ParseOriginErrorsInner) -> Self {
        Self { sep: Ok(e) }
    }
}

impl From<MissingOriginSepError> for ParseOriginErrors {
    fn from(e: MissingOriginSepError) -> Self {
        Self { sep: Err(e) }
    }
}

impl ParseOriginErrors {
    pub const OK: Self = Self {
        sep: Ok(ParseOriginErrorsInner::OK),
    };

    pub fn errors(&self) -> impl Iterator<Item = &dyn std::error::Error> {
        let (ok, err) = match &self.sep {
            Ok(x) => (Some(x.errors()), None),
            Err(e) => (None, Some(as_dyn_err(e))),
        };
        ok.into_iter().flatten().chain(err)
    }
}

/// Expects `:`; this error represents that it was not found
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissingHedronSepError;

impl std::fmt::Display for MissingHedronSepError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("hedron missing a `:` to separate origin from body")
    }
}

impl std::error::Error for MissingHedronSepError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissingOriginError;

impl std::fmt::Display for MissingOriginError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "missing origin")
    }
}

impl std::error::Error for MissingOriginError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownTileCharError(usize, char);

impl std::fmt::Display for UnknownTileCharError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let &Self(index, c) = self;
        debug_assert_ne!(c.len_utf8(), 0);
        f.write_str("while parsing body: at byte")?;
        if c.len_utf8() != 1 {
            write!(f, "s {:?}", index..index + c.len_utf8())?;
        } else {
            write!(f, " {index}")?;
        }
        write!(f, ": unknown tile symbol: {c:?}")
    }
}

impl std::error::Error for UnknownTileCharError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyError {
    Missing,
    UnknownTileChar(Vec<UnknownTileCharError>),
}

impl std::fmt::Display for BodyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing => f.write_str("missing body"),
            Self::UnknownTileChar(list) => {
                assert_ne!(list.len(), 0, "should not be an error to have 0 errors");
                write!(
                    f,
                    "{} invalid tile symbol{}",
                    list.len(),
                    if list.len() == 1 { "" } else { "s" }
                )
            }
        }
    }
}

impl std::error::Error for BodyError {}

impl BodyError {
    pub fn errors(&self) -> impl Iterator<Item = &dyn std::error::Error> {
        let (a, b) = match self {
            Self::Missing => (Some(as_dyn_err(self)), None),
            Self::UnknownTileChar(list) => (None, Some(list.iter().map(as_dyn_err))),
        };
        std::iter::chain(a, b.into_iter().flatten())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseHedronErrorsInner {
    pub origin: Result<ParseOriginErrors, MissingOriginError>,
    /// Only stores the FIRST instance of an unknown character
    pub body: Result<(), BodyError>,
}

impl ParseHedronErrorsInner {
    pub const OK: Self = Self {
        origin: Ok(ParseOriginErrors::OK),
        body: Ok(()),
    };

    pub fn errors(&self) -> impl Iterator<Item = &dyn std::error::Error> {
        self.origin.iter().flat_map(|x| x.errors()).chain(
            self.body
                .as_ref()
                .err()
                .into_iter()
                .flat_map(|e| e.errors()),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseHedronErrors {
    /// `:`
    pub sep: Result<ParseHedronErrorsInner, MissingHedronSepError>,
}

impl From<ParseHedronErrorsInner> for ParseHedronErrors {
    fn from(e: ParseHedronErrorsInner) -> Self {
        Self { sep: Ok(e) }
    }
}

impl From<MissingHedronSepError> for ParseHedronErrors {
    fn from(e: MissingHedronSepError) -> Self {
        Self { sep: Err(e) }
    }
}

impl ParseHedronErrors {
    pub const OK: Self = Self {
        sep: Ok(ParseHedronErrorsInner::OK),
    };

    pub fn errors(&self) -> impl Iterator<Item = &dyn std::error::Error> {
        let (ok, err) = match &self.sep {
            Ok(x) => (Some(x.errors()), None),
            Err(e) => (None, Some(as_dyn_err(e))),
        };
        ok.into_iter().flatten().chain(err)
    }
}

fn parse_coord<const IS_Y: bool>(s: &str) -> Result<i32, ParseCoordinateError<IS_Y>> {
    if s.is_empty() {
        return Err(MissingCoordinateError.into());
    }
    let (s, has_half, fpart_err) = if let Some(t) = s.strip_suffix(".5") {
        (t, true, None)
    } else {
        (s, false, s.contains('.').then_some(InvalidHalfError))
    };
    let ipart = s.parse::<i32>();
    if let Ok(ipart) = ipart
        && fpart_err.is_none()
    {
        let mut n = ipart * 2;
        if has_half {
            n += if ipart < 0 { -1 } else { 1 };
        }
        Ok(n)
    } else {
        Err(ParseCoordErrorsInner {
            ipart: ipart.map(|_| ()).map_err(ParseCoordSubError::<IS_Y, _>),
            fpart: if let Some(e) = fpart_err {
                Err(ParseCoordSubError::<IS_Y, _>(e))
            } else {
                Ok(())
            },
        }
        .into())
    }
}

fn parse_origin(s: &str) -> Result<IhVec2, ParseOriginErrors> {
    let (x, y) = s.split_once(COORD_SEP).ok_or(MissingOriginSepError)?;
    let x = parse_coord(x);
    let y = parse_coord(y);
    if let Ok(x) = x
        && let Ok(y) = y
    {
        Ok(IhVec2 { x2: x, y2: y })
    } else {
        debug_assert!(x.is_err() || y.is_err(), "at least one should be an error");
        Err(ParseOriginErrorsInner {
            x: x.err().unwrap_or(ParseCoordinateError::OK),
            y: y.err().unwrap_or(ParseCoordinateError::OK),
        }
        .into())
    }
}

fn parse_tiles(s: &str, mut offset: usize) -> Result<OrdVec<Tile>, BodyError> {
    if s.is_empty() {
        return Err(BodyError::Missing);
    }
    let len = s.len() - s.matches([ROW_SEP, SKIP_SYMBOL]).count();
    let mut tiles = Vec::with_capacity(len);
    let mut errors = Vec::new();
    for (y, row) in s.split(ROW_SEP).enumerate().map(|(i, x)| (i as i32, x)) {
        for (x, (i, tile)) in row.char_indices().enumerate().map(|(i, x)| (i as i32, x)) {
            if tile == SKIP_SYMBOL {
                continue;
            }
            let Some(on_overlap) = OverlapAction::from_char(tile) else {
                debug_assert_ne!(tile, ROW_SEP, "should be filtered out by split");
                errors.push(UnknownTileCharError(i + offset, tile));
                continue;
            };
            tiles.push(Tile {
                on_overlap,
                pos: IVec2 { x, y },
            });
        }
        offset += row.len() + ROW_SEP.len_utf16()
    }
    if errors.is_empty() {
        debug_assert_eq!(tiles.len(), len);
        debug_assert_eq!(tiles.len(), tiles.capacity());
        Ok(tiles.into())
    } else {
        Err(BodyError::UnknownTileChar(errors))
    }
}

impl std::str::FromStr for Hedron {
    type Err = ParseHedronErrors;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (origin, body) = s.split_once(ORIGIN_SEP).ok_or(MissingHedronSepError)?;
        let origin = parse_origin(origin);
        let tiles = parse_tiles(body, s.substr_range(body).unwrap().start);
        if let Ok(origin) = origin
            && let Ok(tiles) = tiles
        {
            Ok(Self::new(origin, tiles))
        } else {
            Err(ParseHedronErrorsInner {
                origin: Ok(origin.err().unwrap_or(ParseOriginErrors::OK)),
                body: tiles.map(|_| ()),
            }
            .into())
        }
    }
}
