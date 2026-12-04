//! [Foggy Forest](https://adventofcode.com/2026/day/3)

use crate::Plot::{Ground, Tree};
use aoc_client::input;
use common::grid::Grid;
use itertools::Itertools;

fn main() {
    let input = input(2026, 3);
    let grid = parse(&input);

    let square_count = square_count(&grid);
    println!("There are {square_count} squares in the map");
}

#[derive(PartialEq)]
enum Plot {
    Tree,
    Ground,
}

fn parse(input: &str) -> Grid<Plot> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|plot| match plot {
                    '.' => Ground,
                    _ => Tree,
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

fn square_count(grid: &Grid<Plot>) -> usize {
    grid.rows()
        .enumerate()
        .map(|(y, row)| {
            // Get all possible pairs of trees in this row as row index (x coord)
            row.iter()
                .enumerate()
                .filter(|&(_, plot)| *plot == Tree)
                .map(|(x, _)| x)
                .array_combinations()
                // Check if there are trees below them at the same distance
                .filter(|&[x1, x2]| {
                    let y_below = x2 - x1 + y;

                    y_below < grid.height
                        && grid[(x1, y_below)] == Tree
                        && grid[(x2, y_below)] == Tree
                })
                .count()
        })
        .sum()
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
}
