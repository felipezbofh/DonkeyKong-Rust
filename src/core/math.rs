#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vec2f {
    pub x: f32,
    pub y: f32,
}

impl Vec2f {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn normalise(&mut self) {
        let h = self.x.hypot(self.y);
        self.x /= h;
        self.y /= h;
    }

    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    pub fn zero(&mut self) {
        self.x = 0.0;
        self.y = 0.0;
    }
}

impl std::ops::Add for Vec2f {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl std::ops::AddAssign for Vec2f {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl std::ops::Sub for Vec2f {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl std::ops::SubAssign for Vec2f {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl std::ops::Mul<f32> for Vec2f {
    type Output = Self;
    fn mul(self, scalar: f32) -> Self::Output {
        Self {
            x: self.x * scalar,
            y: self.y * scalar,
        }
    }
}

impl std::ops::MulAssign<f32> for Vec2f {
    fn mul_assign(&mut self, scalar: f32) {
        self.x *= scalar;
        self.y *= scalar;
    }
}

pub fn norm(a: Vec2f) -> Vec2f {
    let h = a.x.hypot(a.y);
    Vec2f {
        x: a.x / h,
        y: a.y / h,
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Vec2i {
    pub x: i32,
    pub y: i32,
}

impl Vec2i {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn length(self) -> f32 {
        (self.x as f32).hypot(self.y as f32)
    }

    pub fn zero(&mut self) {
        self.x = 0;
        self.y = 0;
    }
}

impl std::ops::Add for Vec2i {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl std::ops::AddAssign for Vec2i {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl std::ops::Sub for Vec2i {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl std::ops::SubAssign for Vec2i {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl std::ops::Mul<i32> for Vec2i {
    type Output = Self;
    fn mul(self, scalar: i32) -> Self::Output {
        Self {
            x: self.x * scalar,
            y: self.y * scalar,
        }
    }
}

impl std::ops::MulAssign<i32> for Vec2i {
    fn mul_assign(&mut self, scalar: i32) {
        self.x *= scalar;
        self.y *= scalar;
    }
}

/// Represents an axis-aligned bounding box.
/// Note: in this codebase's screen-down coordinate convention, `bottom` is the
/// smaller Y value and `top` is the larger Y value (`bottom <= top`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Aabb {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

/// Tests for an inclusive intersection between 2 AABBs.
pub fn is_collision(a: &Aabb, b: &Aabb) -> bool {
    (a.left <= b.right) && (a.right >= b.left) && (a.bottom <= b.top) && (a.top >= b.bottom)
}

/// Test for an intersection between an AABB and a horizontal line.
pub fn is_collision_hline(a: &Aabb, left: f32, right: f32, top: f32) -> bool {
    (a.left <= right) && (a.right >= left) && (a.top >= top) && (a.bottom <= top)
}

/// Test for an intersection between an AABB and a vertical line.
pub fn is_collision_vline(a: &Aabb, bottom: f32, top: f32, left: f32) -> bool {
    (a.left <= left) && (a.right >= left) && (a.top >= bottom) && (a.bottom <= top)
}

/// Test if an AABB contains a point.
pub fn is_collision_point(a: &Aabb, point: Vec2f) -> bool {
    (a.left <= point.x) && (a.right >= point.x) && (a.top >= point.y) && (a.bottom <= point.y)
}

pub fn aabb_to_rect(a: &Aabb) -> Rect {
    Rect {
        x: a.left,
        y: a.bottom,
        w: a.right - a.left,
        h: a.top - a.bottom,
    }
}

pub fn rect_to_aabb(r: &Rect) -> Aabb {
    Aabb {
        left: r.x,
        right: r.x + r.w,
        top: r.y,
        bottom: r.y + r.h,
    }
}

/// Linear interpolation.
pub fn lerp(v0: f32, v1: f32, t: f32) -> f32 {
    (1.0 - t) * v0 + t * v1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aabb_inclusive_edge_collisions() {
        let a = Aabb {
            left: 10.0,
            right: 20.0,
            bottom: 30.0,
            top: 40.0,
        };
        let touching = Aabb {
            left: 20.0,
            right: 30.0,
            bottom: 40.0,
            top: 50.0,
        };
        let separate = Aabb {
            left: 21.0,
            right: 30.0,
            bottom: 30.0,
            top: 40.0,
        };
        assert!(is_collision(&a, &touching));
        assert!(!is_collision(&a, &separate));
        assert!(is_collision_hline(&a, 15.0, 25.0, 40.0));
        assert!(is_collision_point(&a, Vec2f::new(10.0, 30.0)));
        assert!(!is_collision_point(&a, Vec2f::new(9.9, 30.0)));
    }
}
