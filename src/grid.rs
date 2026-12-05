use std::ops::{Index, IndexMut};

use crate::idx::Idx;

#[derive(Debug, Clone)]
pub(crate) struct Grid<T> {
    width: usize,
    height: usize,
    data: Vec<T>,
}

impl<T> Grid<T> {
    fn idx(&self, idx: impl Into<Idx>) -> usize {
        let idx = idx.into();
        assert!(idx.x() < self.width, "x index out of bounds");
        assert!(idx.y() < self.height, "y index out of bounds");
        idx.y() * self.width + idx.x()
    }
}

impl<T> Grid<T> {
    pub(crate) fn new(width: usize, height: usize, fill: T) -> Self
    where
        T: Clone,
    {
        assert!(width != 0, "grid must have non-zero width");
        assert!(height != 0, "grid must have non-zero height");
        let capacity = width
            .checked_mul(height)
            .expect("grid dimensions too large");

        Self {
            width,
            height,
            data: vec![fill; capacity],
        }
    }

    pub(crate) const fn width(&self) -> usize {
        self.width
    }

    pub(crate) const fn height(&self) -> usize {
        self.height
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (Idx, &T)> {
        self.data.iter().enumerate().map(|(i, value)| {
            let x = i % self.width;
            let y = i / self.width;

            (Idx::new(x, y), value)
        })
    }

    pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = (Idx, &mut T)> {
        self.data.iter_mut().enumerate().map(|(i, value)| {
            let x = i % self.width;
            let y = i / self.width;

            (Idx::new(x, y), value)
        })
    }
}

impl<T, I: Into<Idx>> Index<I> for Grid<T> {
    type Output = T;

    fn index(&self, idx: I) -> &Self::Output {
        let idx = self.idx(idx);
        &self.data[idx]
    }
}

impl<T, I: Into<Idx>> IndexMut<I> for Grid<T> {
    fn index_mut(&mut self, idx: I) -> &mut Self::Output {
        let idx = self.idx(idx);
        &mut self.data[idx]
    }
}
