use crate::point::Point;
use std::cmp::{max, min};
use std::fmt;
use std::fmt::{Display, Formatter, Write};
use std::iter::{StepBy, repeat_with};
use std::ops::{Index, IndexMut};
use std::slice::Iter;

#[derive(Debug)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    data: Vec<T>,
}

impl<T> Grid<T> {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    fn offset(&self, index: impl GridIndex) -> usize {
        let (x, y) = index.coords();
        assert!(
            x < self.width && y < self.height,
            "point ({x},{y}) out of bounds ({},{})",
            self.width,
            self.height
        );

        x + y * self.width
    }

    pub fn iter(&self) -> Iter<'_, T> {
        self.data.iter()
    }
}

// region Constructors
impl<T: Default> Grid<T> {
    pub fn new(width: usize, height: usize) -> Self {
        Grid {
            width,
            height,
            data: repeat_with(T::default).take(width * height).collect(),
        }
    }
}

impl<T: Clone> Grid<T> {
    pub fn from_element(width: usize, height: usize, value: T) -> Self {
        Grid {
            width,
            height,
            data: vec![value; width * height],
        }
    }
}

impl<T> From<Vec<Vec<T>>> for Grid<T> {
    fn from(vec: Vec<Vec<T>>) -> Self {
        let element_count: usize = vec.iter().map(Vec::len).sum();
        assert!(element_count > 0, "expected more than 0 elements");

        let width = vec[0].len();
        let height = vec.len();

        let uneven_row_index = vec.iter().position(|row| row.len() != width);
        assert!(
            uneven_row_index.is_none(),
            "row {} holds {} items, expected {width}",
            uneven_row_index.unwrap(),
            vec[uneven_row_index.unwrap()].len()
        );

        Grid {
            width,
            height,
            data: vec.into_iter().flatten().collect(),
        }
    }
}

impl<A> FromIterator<Vec<A>> for Grid<A> {
    fn from_iter<T>(iter: T) -> Self
    where
        T: IntoIterator<Item = Vec<A>>,
    {
        iter.into_iter().collect::<Vec<_>>().into()
    }
}
// endregion

// region Rectangle-in-grid
impl<T: Copy> Grid<T> {
    fn rect_bounds(&self, a: impl GridIndex, b: impl GridIndex) -> (usize, usize, usize, usize) {
        let (ax, ay) = a.coords();
        let (bx, by) = b.coords();

        assert!(
            ax < self.width && ay < self.height,
            "point a ({ax},{ay}) out of bounds ({},{})",
            self.width,
            self.height
        );

        assert!(
            bx < self.width && by < self.height,
            "point b ({bx},{by}) out of bounds ({},{})",
            self.width,
            self.height
        );

        (min(ax, bx), max(ax, bx), min(ay, by), max(ay, by))
    }

    pub fn set_rect(&mut self, a: impl GridIndex, b: impl GridIndex, value: T) {
        let (x_min, x_max, y_min, y_max) = self.rect_bounds(a, b);

        for y in y_min..=y_max {
            let start = y * self.width + x_min;
            let end = y * self.width + x_max;
            self.data[start..=end].fill(value)
        }
    }

    pub fn map_rect<F: Fn((usize, usize), T) -> T>(
        &mut self,
        corner_a: impl GridIndex,
        corner_b: impl GridIndex,
        callback: F,
    ) {
        let (x_min, x_max, y_min, y_max) = self.rect_bounds(corner_a, corner_b);

        for y in y_min..=y_max {
            let start = y * self.width + x_min;
            let end = y * self.width + x_max;
            for (delta_x, cell) in self.data[start..=end].iter_mut().enumerate() {
                *cell = callback((x_min + delta_x, y), *cell);
            }
        }
    }
}

impl<T> Grid<T> {
    pub fn enumerate(&self) -> impl Iterator<Item = ((usize, usize), &T)> {
        self.data
            .iter()
            .enumerate()
            .map(|(i, element)| (self.coords(i), element))
    }
}
// endregion

// region Indexing
pub trait GridIndex {
    fn coords(self) -> (usize, usize);
}

impl GridIndex for (usize, usize) {
    fn coords(self) -> (usize, usize) {
        self
    }
}

impl GridIndex for Point<usize> {
    fn coords(self) -> (usize, usize) {
        (self.x, self.y)
    }
}

impl<T, I: GridIndex> Index<I> for Grid<T> {
    type Output = T;

    fn index(&self, index: I) -> &Self::Output {
        &self.data[self.offset(index)]
    }
}

impl<T, I: GridIndex> IndexMut<I> for Grid<T> {
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        let offset = self.offset(index);
        &mut self.data[offset]
    }
}

impl<T> Grid<T> {
    pub fn get<I: GridIndex>(&self, index: I) -> Option<&T> {
        let (x, y) = index.coords();
        if x >= self.width || y >= self.height {
            return None;
        }

        self.data.get(self.offset((x, y)))
    }

    fn coords(&self, i: usize) -> (usize, usize) {
        (i % self.width, i / self.width)
    }

    pub fn row(&self, y: usize) -> &[T] {
        assert!(
            y <= self.height,
            "row {y} out of bounds (height {})",
            self.height
        );
        &self.data[y * self.width..(y + 1) * self.width]
    }

    pub fn rows(&self) -> std::slice::ChunksExact<'_, T> {
        self.data.chunks_exact(self.width)
    }

    pub fn column(&self, x: usize) -> StepBy<Iter<'_, T>> {
        assert!(
            x <= self.width,
            "column {x} out of bounds (width {})",
            self.width
        );
        self.data[x..].iter().step_by(self.width)
    }

    pub fn columns(&self) -> impl Iterator<Item = StepBy<Iter<'_, T>>> {
        (0..self.width).map(move |x| self.column(x))
    }
}
// endregion

// region Display
struct CountLen(usize);

impl Write for CountLen {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.0 += s.len();
        Ok(())
    }
}

impl<T: Display> Display for Grid<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let max_width = self.data.iter().fold(0, |acc: usize, cell| {
            let mut count_len = CountLen(0);
            write!(count_len, "{cell}").unwrap();
            max(acc, count_len.0)
        });

        for y in 0..self.height {
            for x in 0..self.width {
                if x > 0 {
                    write!(f, " ")?;
                }
                write!(f, "{:>w$}", self.data[x + y * self.width], w = max_width,)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
// endregion
