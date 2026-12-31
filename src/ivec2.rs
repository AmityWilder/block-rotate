use raylib::math::{Vector2, rvec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct IVec2 {
    pub x: i32,
    pub y: i32,
}

impl IVec2 {
    /// clamps the vector to (-1..=1, -1..=1)
    pub fn saturate(&self) -> Self {
        let Self { x, y } = *self;
        Self {
            x: x.clamp(-1, 1),
            y: y.clamp(-1, 1),
        }
    }
}

impl std::ops::Add for IVec2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl std::ops::AddAssign for IVec2 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl std::ops::Sub for IVec2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl std::ops::SubAssign for IVec2 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl std::ops::Mul<i32> for IVec2 {
    type Output = Self;

    fn mul(self, rhs: i32) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl std::ops::MulAssign<i32> for IVec2 {
    fn mul_assign(&mut self, rhs: i32) {
        *self = *self * rhs;
    }
}

impl std::ops::Div<i32> for IVec2 {
    type Output = Self;

    fn div(self, rhs: i32) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl std::ops::DivAssign<i32> for IVec2 {
    fn div_assign(&mut self, rhs: i32) {
        *self = *self / rhs;
    }
}

impl std::ops::Rem<i32> for IVec2 {
    type Output = Self;

    fn rem(self, rhs: i32) -> Self::Output {
        Self {
            x: self.x % rhs,
            y: self.y % rhs,
        }
    }
}

impl std::ops::RemAssign<i32> for IVec2 {
    fn rem_assign(&mut self, rhs: i32) {
        *self = *self % rhs;
    }
}

/// Half-unit Vec2
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct IhVec2 {
    pub x2: i32,
    pub y2: i32,
}

impl std::ops::Add for IhVec2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x2: self.x2 + rhs.x2,
            y2: self.y2 + rhs.y2,
        }
    }
}

impl std::ops::AddAssign for IhVec2 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl std::ops::Add<IVec2> for IhVec2 {
    type Output = Self;

    fn add(self, rhs: IVec2) -> Self::Output {
        self + Self::from(rhs)
    }
}

impl std::ops::AddAssign<IVec2> for IhVec2 {
    fn add_assign(&mut self, rhs: IVec2) {
        *self = *self + rhs;
    }
}

impl std::ops::Sub for IhVec2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x2: self.x2 - rhs.x2,
            y2: self.y2 - rhs.y2,
        }
    }
}

impl std::ops::SubAssign for IhVec2 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl std::ops::Sub<IVec2> for IhVec2 {
    type Output = Self;

    fn sub(self, rhs: IVec2) -> Self::Output {
        self - Self::from(rhs)
    }
}

impl std::ops::SubAssign<IVec2> for IhVec2 {
    fn sub_assign(&mut self, rhs: IVec2) {
        *self = *self - rhs;
    }
}

impl std::ops::Mul<i32> for IhVec2 {
    type Output = Self;

    fn mul(self, rhs: i32) -> Self::Output {
        Self {
            x2: self.x2 * rhs,
            y2: self.y2 * rhs,
        }
    }
}

impl std::ops::MulAssign<i32> for IhVec2 {
    fn mul_assign(&mut self, rhs: i32) {
        *self = *self * rhs;
    }
}

impl std::ops::Div<i32> for IhVec2 {
    type Output = Self;

    fn div(self, rhs: i32) -> Self::Output {
        Self {
            x2: self.x2 / rhs,
            y2: self.y2 / rhs,
        }
    }
}

impl std::ops::DivAssign<i32> for IhVec2 {
    fn div_assign(&mut self, rhs: i32) {
        *self = *self / rhs;
    }
}

impl std::ops::Rem<i32> for IhVec2 {
    type Output = Self;

    fn rem(self, rhs: i32) -> Self::Output {
        Self {
            x2: self.x2 % rhs,
            y2: self.y2 % rhs,
        }
    }
}

impl std::ops::RemAssign<i32> for IhVec2 {
    fn rem_assign(&mut self, rhs: i32) {
        *self = *self % rhs;
    }
}

impl From<IVec2> for IhVec2 {
    fn from(IVec2 { x, y }: IVec2) -> Self {
        Self {
            x2: x * 2,
            y2: y * 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PrecisionLossError;

impl TryFrom<IhVec2> for IVec2 {
    type Error = PrecisionLossError;

    fn try_from(IhVec2 { x2, y2 }: IhVec2) -> Result<Self, Self::Error> {
        if x2 & 1 == 0 && y2 & 1 == 0 {
            Ok(Self {
                x: x2 / 2,
                y: y2 / 2,
            })
        } else {
            Err(PrecisionLossError)
        }
    }
}

impl From<IhVec2> for Vector2 {
    fn from(IhVec2 { x2, y2 }: IhVec2) -> Self {
        rvec2(x2, y2) * 0.5
    }
}
