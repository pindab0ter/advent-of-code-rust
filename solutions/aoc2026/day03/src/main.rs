//! [Foggy Forest](https://adventofcode.com/2026/day/3)

use crate::Plot::{Ground, Tree};
use aoc_client::input;
use common::grid::Grid;
use common::timed;
use itertools::Itertools;

fn main() {
    let input = input(2026, 3);
    let grid = parse(&input);

    let square_count = square_count(&grid);
    println!("There are {square_count} squares in the map");

    let rotated_square_count = timed("counting rotated squares", || rotated_square_count(&grid));
    println!("There are {rotated_square_count} squares in the map when including rotations");
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plot {
    Tree,
    Ground,
}

trait TreeLookup {
    fn is_tree(&self, x: usize, y: usize) -> bool;
}

impl TreeLookup for Grid<Plot> {
    fn is_tree(&self, x: usize, y: usize) -> bool {
        self.get((x, y)) == Some(&Tree)
    }
}

fn parse(input: &str) -> Grid<Plot> {
    input
        .lines()
        .map(|line| {
            line.chars().map(|plot| match plot {
                '.' => Ground,
                '#' => Tree,
                other => panic!("unexpected plot {other:?}"),
            })
        })
        .collect()
}

fn square_count(grid: &Grid<Plot>) -> usize {
    grid.rows()
        .enumerate()
        .map(|(y, row)| {
            // Get all possible pairs of trees in this row as row index (x coord)
            row.iter()
                .positions(|&plot| plot == Tree)
                .array_combinations()
                // Check if there are trees below them at the same distance
                .filter(|&[x1, x2]| {
                    let y_below = x2 - x1 + y;

                    grid.is_tree(x1, y_below) && grid.is_tree(x2, y_below)
                })
                .count()
        })
        .sum()
}

fn rotated_square_count(grid: &Grid<Plot>) -> usize {
    grid.indexed_iter()
        .filter_map(|(xy, &plot)| (plot == Tree).then_some(xy))
        .array_combinations()
        .filter(|&[(x1, y1), (x2, y2)]| {
            if x2 <= x1 {
                return false;
            }

            let (dx, dy) = (x2 - x1, y2 - y1);
            let Some(x3) = x2.checked_sub(dy) else {
                return false;
            };

            let y3 = y2 + dx;
            if y3 >= grid.height() {
                return false;
            }

            let Some(x4) = x3.checked_sub(dx) else {
                return false;
            };

            let y4 = y3 - dy;

            grid.is_tree(x3, y3) && grid.is_tree(x4, y4)
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;
    use rstest::rstest;

    #[rstest]
    #[case(indoc!{"
        #...#
        .....
        .....
        .....
        #...#
    "}, 1)]
    #[case(indoc!{"
        .#..#
        .....
        .....
        .#..#
        .....
    "}, 1)]
    #[case(indoc!{"
        .....
        .....
        .##..
        .##..
        .....
    "}, 1)]
    #[case(indoc!{"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "}, 1)]
    #[case(indoc!{"
        #..#
        .##.
        .##.
        #..#
    "}, 2)]
    #[case(indoc!{"
        #...#
        .....
        ..#.#
        .....
        #.#.#
    "}, 2)]
    #[case(indoc!{"
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#
    "}, 2)]
    #[case(indoc!{"
        .##..
        .##.#
        .....
        #.##.
        ..##.
    "}, 2)]
    #[case(indoc!{"
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
    "}, 5)]
    #[case(indoc!{"
        #####
        #####
        #####
        #####
        #####
    "}, 30)]
    fn counts_squares(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(square_count(&parse(input)), expected);
    }

    #[rstest]
    #[case(indoc!{"
        #...#
        .....
        .....
        .....
        #...#
    "}, 1)]
    #[case(indoc!{"
        .#...
        ....#
        .....
        #....
        ...#.
    "}, 1)]
    #[case(indoc!{"
        ..#..
        .....
        #...#
        .....
        ..#..
    "}, 1)]
    #[case(indoc!{"
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....
    "}, 1)]
    #[case(indoc!{"
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
    "}, 6)]
    #[case(indoc!{"
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..
    "}, 6)]
    #[case(indoc!{"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "}, 5)]
    #[case(indoc!{"
        #######
        #######
        #######
        #######
        #######
        #######
        #######
    "}, 196)]

    fn counts_rotated_squares(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(rotated_square_count(&parse(input)), expected);
    }
}
