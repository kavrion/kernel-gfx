//! Integer rectangles used by the compositor and damage tracker.

/// A screen rectangle in pixels. Coordinates may be negative during clipping.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: u32, h: u32) -> Self {
        Self { x, y, w, h }
    }

    pub const fn is_empty(self) -> bool {
        self.w == 0 || self.h == 0
    }

    pub const fn right(self) -> i64 {
        self.x as i64 + self.w as i64
    }

    pub const fn bottom(self) -> i64 {
        self.y as i64 + self.h as i64
    }

    pub const fn contains(self, x: i32, y: i32) -> bool {
        (x as i64) >= self.x as i64
            && (x as i64) < self.right()
            && (y as i64) >= self.y as i64
            && (y as i64) < self.bottom()
    }

    /// Intersection, or `None` if the rectangles do not overlap.
    pub fn intersect(self, other: Self) -> Option<Self> {
        if self.is_empty() || other.is_empty() {
            return None;
        }
        let x1 = (self.x as i64).max(other.x as i64);
        let y1 = (self.y as i64).max(other.y as i64);
        let x2 = self.right().min(other.right());
        let y2 = self.bottom().min(other.bottom());
        if x2 <= x1 || y2 <= y1 {
            return None;
        }
        Some(Self {
            x: x1 as i32,
            y: y1 as i32,
            w: (x2 - x1) as u32,
            h: (y2 - y1) as u32,
        })
    }

    /// Smallest rectangle containing both.
    pub fn union(self, other: Self) -> Self {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return self;
        }
        let x1 = (self.x as i64).min(other.x as i64);
        let y1 = (self.y as i64).min(other.y as i64);
        let x2 = self.right().max(other.right());
        let y2 = self.bottom().max(other.bottom());
        Self {
            x: x1 as i32,
            y: y1 as i32,
            w: (x2 - x1) as u32,
            h: (y2 - y1) as u32,
        }
    }

    /// Area in pixels, saturating.
    pub fn area(self) -> u64 {
        (self.w as u64).saturating_mul(self.h as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intersection_and_union() {
        let a = Rect::new(0, 0, 10, 10);
        let b = Rect::new(5, 5, 10, 10);
        let i = a.intersect(b).unwrap();
        assert_eq!(i, Rect::new(5, 5, 5, 5));
        assert_eq!(a.union(b), Rect::new(0, 0, 15, 15));
    }

    #[test]
    fn disjoint_has_no_intersection() {
        let a = Rect::new(0, 0, 4, 4);
        let b = Rect::new(10, 10, 4, 4);
        assert_eq!(a.intersect(b), None);
        assert_eq!(a.union(b), Rect::new(0, 0, 14, 14));
    }

    #[test]
    fn empty_rect() {
        let e = Rect::new(0, 0, 0, 10);
        assert!(e.is_empty());
        assert_eq!(e.intersect(Rect::new(0, 0, 1, 1)), None);
        assert_eq!(e.union(Rect::new(0, 0, 1, 1)), Rect::new(0, 0, 1, 1));
    }

    #[test]
    fn contains_points() {
        let r = Rect::new(-2, -2, 4, 4);
        assert!(r.contains(-2, -2));
        assert!(r.contains(1, 1));
        assert!(!r.contains(2, 2));
    }
}
