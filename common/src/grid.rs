use crate::point::Point;
use std::cmp::{max, min};
use std::fmt;
use std::fmt::{Display, Formatter, Write};
use std::iter::{StepBy, repeat_with};
use std::ops::{Index, IndexMut};
use std::slice::{Iter, IterMut};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    data: Vec<T>,
}

pub trait GridIndex {
    fn to_xy(self) -> (usize, usize);
}

impl GridIndex for (usize, usize) {
    fn to_xy(self) -> (usize, usize) {
        self
    }
}

impl GridIndex for Point<usize> {
    fn to_xy(self) -> (usize, usize) {
        (self.x, self.y)
    }
}

// region core
impl<T> Grid<T> {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    fn in_bounds(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height
    }

    fn offset_of(&self, index: impl GridIndex) -> usize {
        let (x, y) = index.to_xy();

        self.checked_offset_of((x, y)).unwrap_or_else(|| {
            panic!(
                "point ({x},{y}) out of bounds ({},{})",
                self.width, self.height
            )
        })
    }

    fn checked_offset_of(&self, index: impl GridIndex) -> Option<usize> {
        let (x, y) = index.to_xy();

        self.in_bounds(x, y).then_some(x + y * self.width)
    }

    fn xy_of(&self, offset: usize) -> (usize, usize) {
        (offset % self.width, offset / self.width)
    }
}
// endregion

// region construction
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
    fn from(rows: Vec<Vec<T>>) -> Self {
        rows.into_iter().collect()
    }
}

impl<T, R: IntoIterator<Item = T>> FromIterator<R> for Grid<T> {
    fn from_iter<I: IntoIterator<Item = R>>(rows: I) -> Self {
        let mut data = Vec::new();
        let mut width: Option<usize> = None;

        for (y, row) in rows.into_iter().enumerate() {
            let before = data.len();
            data.extend(row);

            let row_width = data.len() - before;
            let expected_width = *width.get_or_insert(row_width);

            assert_eq!(
                row_width, expected_width,
                "row {y} holds {row_width} items, expected {expected_width}"
            );
        }

        assert!(!data.is_empty(), "expected more than 0 elements");

        let width = width.unwrap();

        Grid {
            width,
            height: data.len() / width,
            data,
        }
    }
}
// endregion

// region access
impl<T> Grid<T> {
    pub fn get<I: GridIndex>(&self, index: I) -> Option<&T> {
        let offset = self.checked_offset_of(index)?;
        self.data.get(offset)
    }

    pub fn get_mut<I: GridIndex>(&mut self, index: I) -> Option<&mut T> {
        let offset = self.checked_offset_of(index)?;
        self.data.get_mut(offset)
    }

    pub fn row(&self, y: usize) -> &[T] {
        assert!(
            y < self.height,
            "row {y} out of bounds (height {})",
            self.height
        );
        &self.data[y * self.width..(y + 1) * self.width]
    }

    pub fn row_mut(&mut self, y: usize) -> &mut [T] {
        assert!(
            y < self.height,
            "row {y} out of bounds (height {})",
            self.height
        );
        &mut self.data[y * self.width..(y + 1) * self.width]
    }
}

impl<T, I: GridIndex> Index<I> for Grid<T> {
    type Output = T;

    fn index(&self, index: I) -> &Self::Output {
        &self.data[self.offset_of(index)]
    }
}

impl<T, I: GridIndex> IndexMut<I> for Grid<T> {
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        let offset = self.offset_of(index);
        &mut self.data[offset]
    }
}
// endregion

// region iteration
impl<T> Grid<T> {
    pub fn iter(&self) -> Iter<'_, T> {
        self.data.iter()
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        self.data.iter_mut()
    }

    pub fn indexed_iter(&self) -> impl Iterator<Item = ((usize, usize), &T)> {
        self.data
            .iter()
            .enumerate()
            .map(|(i, element)| (self.xy_of(i), element))
    }

    pub fn rows(&self) -> std::slice::ChunksExact<'_, T> {
        self.data.chunks_exact(self.width)
    }

    pub fn column(&self, x: usize) -> StepBy<Iter<'_, T>> {
        assert!(
            x < self.width,
            "column {x} out of bounds (width {})",
            self.width
        );
        self.data[x..].iter().step_by(self.width)
    }

    pub fn columns(&self) -> impl Iterator<Item = StepBy<Iter<'_, T>>> {
        (0..self.width).map(move |x| self.column(x))
    }
}

impl<'a, T> IntoIterator for &'a Grid<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut Grid<T> {
    type Item = &'a mut T;
    type IntoIter = IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.iter_mut()
    }
}
// endregion

// region bulk mutation
impl<T> Grid<T> {
    fn rect_bounds(
        &self,
        corner_a: impl GridIndex,
        corner_b: impl GridIndex,
    ) -> (usize, usize, usize, usize) {
        let (ax, ay) = corner_a.to_xy();
        let (bx, by) = corner_b.to_xy();

        assert!(
            self.in_bounds(ax, ay),
            "point a ({ax},{ay}) out of bounds ({},{})",
            self.width,
            self.height
        );

        assert!(
            self.in_bounds(bx, by),
            "point b ({bx},{by}) out of bounds ({},{})",
            self.width,
            self.height
        );

        (min(ax, bx), max(ax, bx), min(ay, by), max(ay, by))
    }

    pub fn map_rect<F: FnMut((usize, usize), &T) -> T>(
        &mut self,
        corner_a: impl GridIndex,
        corner_b: impl GridIndex,
        mut callback: F,
    ) {
        let (x_min, x_max, y_min, y_max) = self.rect_bounds(corner_a, corner_b);

        for y in y_min..=y_max {
            for (delta_x, cell) in self.row_mut(y)[x_min..=x_max].iter_mut().enumerate() {
                *cell = callback((x_min + delta_x, y), cell);
            }
        }
    }
}

impl<T: Clone> Grid<T> {
    pub fn set_rect(&mut self, corner_a: impl GridIndex, corner_b: impl GridIndex, value: T) {
        let (x_min, x_max, y_min, y_max) = self.rect_bounds(corner_a, corner_b);

        for y in y_min..=y_max {
            self.row_mut(y)[x_min..=x_max].fill(value.clone());
        }
    }
}
// endregion

// region display
struct CountLen(usize);

impl Write for CountLen {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.0 += s.len();
        Ok(())
    }
}

impl<T: Display> Display for Grid<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let max_width = self
            .data
            .iter()
            .map(|cell| {
                let mut count_len = CountLen(0);
                write!(count_len, "{cell}").unwrap();
                count_len.0
            })
            .max()
            .unwrap();

        for row in self.rows() {
            for (x, item) in row.iter().enumerate() {
                if x > 0 {
                    write!(f, " ")?;
                }
                write!(f, "{:>w$}", item, w = max_width)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
// endregion

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;
    use rstest::rstest;

    fn sample_grid(width: usize, height: usize) -> Grid<char> {
        Grid {
            width,
            height,
            data: ('a'..).take(width * height).collect(),
        }
    }

    fn grid_from(text: &str) -> Grid<char> {
        text.lines().map(str::chars).collect()
    }

    #[test]
    fn collects_rows_of_iterators() {
        let grid = grid_from("abc\ndef");
        let expected = Grid {
            width: 3,
            height: 2,
            data: vec!['a', 'b', 'c', 'd', 'e', 'f'],
        };

        assert_eq!(grid, expected);
    }

    #[test]
    fn from_nested_vecs_matches_collect() {
        let nested_vecs: Grid<char> = vec![vec!['a', 'b', 'c'], vec!['d', 'e', 'f']].into();
        let collect = grid_from("abc\ndef");

        assert_eq!(nested_vecs, collect);
    }

    #[test]
    #[should_panic(expected = "row 1 holds 2 items, expected 3")]
    fn collect_panics_on_uneven_rows() {
        let _ = grid_from("abc\nde");
    }

    #[test]
    #[should_panic(expected = "expected more than 0 elements")]
    fn collect_panics_on_empty_input() {
        let _ = grid_from("");
    }

    #[test]
    fn new_fills_with_default() {
        let grid: Grid<i32> = Grid::new(3, 2);
        let expected = [0, 0, 0, 0, 0, 0];
        assert_eq!(grid.iter().copied().collect::<Vec<_>>(), expected);
    }

    #[test]
    fn from_element_fills_with_value() {
        let grid: Grid<char> = Grid::from_element(3, 2, 'j');
        let expected = ['j', 'j', 'j', 'j', 'j', 'j'];
        assert_eq!(grid.iter().copied().collect::<Vec<_>>(), expected);
    }

    mod get {
        use super::*;

        #[test]
        fn returns_cell() {
            let grid = sample_grid(3, 2);
            let cell = grid.get((1, 1));
            assert_eq!(cell, Some(&'e'));
        }

        #[rstest]
        #[case(3, 0)]
        #[case(0, 2)]
        fn returns_none_when_out_of_bounds(#[case] x: usize, #[case] y: usize) {
            let grid = sample_grid(3, 2);
            let cell = grid.get((x, y));
            assert_eq!(cell, None);
        }
    }

    #[test]
    #[should_panic(expected = "point (3,0) out of bounds (3,2)")]
    fn index_panics_out_of_bounds() {
        let grid = sample_grid(3, 2);
        let _ = grid[(3, 0)];
    }

    #[test]
    fn index_mut_changes_only_that_cell() {
        let mut grid = sample_grid(3, 2);
        grid[(1, 1)] = 'z';
        assert_eq!(grid, grid_from("abc\ndzf"));
    }

    #[test]
    fn get_mut_changes_only_that_cell() {
        let mut grid = sample_grid(3, 2);
        *grid.get_mut((1, 1)).unwrap() = 'z';
        assert_eq!(grid, grid_from("abc\ndzf"));
    }

    #[test]
    fn index_by_point_matches_tuple() {
        let grid = sample_grid(3, 2);
        assert_eq!(grid[(1, 1)], grid[Point { x: 1, y: 1 }])
    }

    mod row {
        use super::*;

        #[test]
        fn returns_cells_left_to_right() {
            let grid = sample_grid(3, 2);
            let expected = vec!['d', 'e', 'f'];
            assert_eq!(grid.row(1), expected);
        }

        #[test]
        #[should_panic(expected = "row 2 out of bounds (height 2)")]
        fn panics_out_of_bounds() {
            let grid = sample_grid(3, 2);
            let _ = grid.row(grid.height());
        }
    }

    #[test]
    fn indexed_iter_yields_xy_in_row_major_order() {
        let grid = sample_grid(3, 2);
        let iter = grid.indexed_iter().collect::<Vec<_>>();
        let expected = vec![
            ((0, 0), &'a'),
            ((1, 0), &'b'),
            ((2, 0), &'c'),
            ((0, 1), &'d'),
            ((1, 1), &'e'),
            ((2, 1), &'f'),
        ];

        assert_eq!(iter, expected);
    }

    #[test]
    fn rows_yields_height_rows_of_width() {
        let grid = sample_grid(3, 2);
        let rows = grid.rows();

        assert_eq!(rows.len(), 2);
        rows.for_each(|row| assert_eq!(row.len(), 3));
    }

    mod column {
        use super::*;

        #[test]
        fn returns_cells_top_to_bottom() {
            let grid = sample_grid(3, 2);
            let column = grid.column(1).copied().collect::<Vec<_>>();
            let expected = ['b', 'e'];

            assert_eq!(column, expected);
        }

        #[test]
        #[should_panic(expected = "column 3 out of bounds (width 3)")]
        fn panics_out_of_bounds() {
            let grid = sample_grid(3, 2);
            let _ = grid.column(grid.width());
        }
    }

    #[test]
    fn columns_yields_width_columns() {
        let grid = sample_grid(3, 2);
        let columns = grid.columns().collect::<Vec<_>>();

        assert_eq!(columns.len(), 3);
    }

    #[test]
    fn iterating_mut_ref_changes_every_cell() {
        let mut grid = sample_grid(3, 2);

        #[allow(clippy::manual_slice_fill)]
        for element in &mut grid {
            *element = 'z';
        }

        assert_eq!(grid, Grid::from_element(3, 2, 'z'))
    }

    #[test]
    fn iter_mut_changes_every_cell() {
        let mut grid = sample_grid(3, 2);

        grid.iter_mut()
            .for_each(|element| *element = element.to_ascii_uppercase());

        assert_eq!(grid, grid_from("ABC\nDEF"));
    }

    mod set_rect {
        use super::*;
        #[rstest]
        #[case((1, 1), (2, 2))]
        #[case((2, 2), (1, 1))]
        fn fills_inclusive_rect(
            #[case] corner_a: (usize, usize),
            #[case] corner_b: (usize, usize),
        ) {
            let mut grid = sample_grid(4, 4);
            grid.set_rect(corner_a, corner_b, 'z');

            let expected = grid_from(indoc! {"
                abcd
                ezzh
                izzl
                mnop
            "});

            assert_eq!(grid, expected);
        }

        #[test]
        fn changes_one_cell_when_corners_equal() {
            let mut grid = sample_grid(3, 3);
            grid.set_rect((1, 1), (1, 1), 'z');

            let expected = grid_from(indoc! {"
                abc
                dzf
                ghi
            "});

            assert_eq!(grid, expected);
        }

        #[test]
        #[should_panic(expected = "point b (3,3) out of bounds (3,3)")]
        fn panics_on_corner_out_of_bounds() {
            let mut grid = sample_grid(3, 3);
            grid.set_rect((1, 1), (3, 3), 'z');
        }
    }

    mod map_rect {
        use super::*;
        #[test]
        fn passes_xy_of_every_cell_inside() {
            let mut grid = sample_grid(4, 4);
            let mut visited = Vec::new();

            grid.map_rect((1, 1), (2, 2), |xy, &element| {
                visited.push(xy);
                element
            });

            assert_eq!(visited, [(1, 1), (2, 1), (1, 2), (2, 2)]);
        }

        #[test]
        fn writes_returned_value_only_inside() {
            let mut grid = sample_grid(4, 4);

            grid.map_rect((1, 1), (2, 2), |_, &element| element.to_ascii_uppercase());

            let expected = grid_from(indoc! {"
                abcd
                eFGh
                iJKl
                mnop
            "});
            assert_eq!(grid, expected);
        }
    }

    #[test]
    fn display_separates_cells_with_spaces() {
        let grid = sample_grid(3, 2);
        let result = format!("{grid}");
        let expected = indoc! {"
            a b c
            d e f
        "};

        assert_eq!(result, expected);
    }

    #[test]
    fn display_right_aligns_to_widest_cell() {
        let grid = [[1, 2, 3], [4, 5, 67]].iter().collect::<Grid<_>>();
        let result = format!("{grid}");
        let expected = " 1  2  3\n 4  5 67\n";

        assert_eq!(result, expected);
    }
}
