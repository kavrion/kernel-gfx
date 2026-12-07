//! Damage tracking: coalesce dirty rectangles between frames.

use crate::rect::Rect;

/// Maximum number of rectangles kept before coalescing into the last one.
pub const MAX_DAMAGE_RECTS: usize = 16;

/// Snapshot of dirty rectangles.
#[derive(Clone, Debug)]
pub struct DamageList {
    rects: [Option<Rect>; MAX_DAMAGE_RECTS],
    len: usize,
}

impl Default for DamageList {
    fn default() -> Self {
        Self {
            rects: [None; MAX_DAMAGE_RECTS],
            len: 0,
        }
    }
}

impl DamageList {
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = Rect> + '_ {
        self.rects[..self.len].iter().filter_map(|r| *r)
    }

    pub fn bounding_box(&self) -> Option<Rect> {
        let mut iter = self.iter();
        let first = iter.next()?;
        Some(iter.fold(first, |acc, r| acc.union(r)))
    }
}

/// Accumulates damage for the next frame.
#[derive(Clone, Debug)]
pub struct DamageTracker {
    rects: [Option<Rect>; MAX_DAMAGE_RECTS],
    len: usize,
}

impl Default for DamageTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl DamageTracker {
    pub const fn new() -> Self {
        Self {
            rects: [None; MAX_DAMAGE_RECTS],
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Add a dirty rectangle, merging it with an existing one when possible.
    pub fn add(&mut self, rect: Rect) {
        if rect.is_empty() {
            return;
        }

        // Merge with every intersecting rectangle, repeating until stable.
        let mut merged = rect;
        let mut i = 0;
        while i < self.len {
            if let Some(existing) = self.rects[i].filter(|e| e.intersect(merged).is_some()) {
                merged = existing.union(merged);
                self.remove_at(i);
                i = 0;
                continue;
            }
            i += 1;
        }

        if self.len < MAX_DAMAGE_RECTS {
            self.rects[self.len] = Some(merged);
            self.len += 1;
        } else if let Some(last) = self.rects[MAX_DAMAGE_RECTS - 1] {
            self.rects[MAX_DAMAGE_RECTS - 1] = Some(last.union(merged));
        }
    }

    /// Take the current damage and reset the tracker.
    pub fn take(&mut self) -> DamageList {
        let list = DamageList {
            rects: self.rects,
            len: self.len,
        };
        self.clear();
        list
    }

    pub fn clear(&mut self) {
        self.rects = [None; MAX_DAMAGE_RECTS];
        self.len = 0;
    }

    fn remove_at(&mut self, index: usize) {
        if index >= self.len {
            return;
        }
        for i in index..self.len - 1 {
            self.rects[i] = self.rects[i + 1];
        }
        self.len -= 1;
        self.rects[self.len] = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_overlapping_rects() {
        let mut d = DamageTracker::new();
        d.add(Rect::new(0, 0, 10, 10));
        d.add(Rect::new(5, 5, 10, 10));
        assert_eq!(d.len(), 1);
        let list = d.take();
        assert_eq!(list.len(), 1);
        assert_eq!(list.iter().next(), Some(Rect::new(0, 0, 15, 15)));
        assert!(d.is_empty());
    }

    #[test]
    fn keeps_disjoint_rects() {
        let mut d = DamageTracker::new();
        d.add(Rect::new(0, 0, 5, 5));
        d.add(Rect::new(10, 10, 5, 5));
        assert_eq!(d.len(), 2);
        assert_eq!(d.take().len(), 2);
    }

    #[test]
    fn ignores_empty() {
        let mut d = DamageTracker::new();
        d.add(Rect::new(0, 0, 0, 0));
        assert!(d.is_empty());
    }

    #[test]
    fn caps_rect_count() {
        let mut d = DamageTracker::new();
        for i in 0..(MAX_DAMAGE_RECTS as i32 + 8) {
            d.add(Rect::new(i * 100, 0, 10, 10));
        }
        assert_eq!(d.len(), MAX_DAMAGE_RECTS);
    }
}
