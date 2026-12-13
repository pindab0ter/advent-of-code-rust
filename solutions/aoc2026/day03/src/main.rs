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

    let rotated_square_count = rotated_square_count(&grid);
    println!("There are {rotated_square_count} squares in the map when including rotations");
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

fn rotated_square_count(grid: &Grid<Plot>) -> usize {
    let mut count = 0;

    for ((x, y), plot) in grid.enumerate() {
        if *plot == Ground {
            continue;
        }

        for dx in 1..grid.width - x {
            for dy in 0..grid.height - y {
                let (x1, y1) = (x, y);
                let (x2, y2) = (x + dx, y + dy);
                let (Some(x3), y3) = (x2.checked_sub(dy), y2 + dx) else {
                    continue;
                };
                let (Some(x4), y4) = (x3.checked_sub(dx), y3 - dy) else {
                    continue;
                };

                if grid[(x2, y2)] == Tree
                    && grid.get((x3, y3)) == Some(&Tree)
                    && grid.get((x4, y4)) == Some(&Tree)
                {
                    count += 1;
                }
            }
        }
    }

    count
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
