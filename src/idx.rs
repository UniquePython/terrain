#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Idx {
    x: usize,
    y: usize,
}

impl Idx {
    pub(crate) const fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    pub(crate) const fn x(self) -> usize {
        self.x
    }

    pub(crate) const fn y(self) -> usize {
        self.y
    }
}

impl From<(usize, usize)> for Idx {
    fn from(value: (usize, usize)) -> Self {
        Self::new(value.0, value.1)
    }
}

impl From<Idx> for (usize, usize) {
    fn from(value: Idx) -> Self {
        (value.x, value.y)
    }
}
