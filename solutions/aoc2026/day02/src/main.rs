//! [Fulminating Farmland](https://adventofcode.com/2026/day/2)

use aoc_client::input;
use std::iter::repeat_n;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let program = input(2026, 2);

    let distance = distance(&program);
    println!("The robot traveled a distance of {distance}");

    let longest_distance = longest_distance(&program);
    println!("The longest distance the robot can travel is {longest_distance}");
}

fn distance(program: &str) -> usize {
    let mut waypoints = WAYPOINTS.into_iter().cycle().skip(1);

    program
        .chars()
        .map(|c| waypoints.position(|n| n == c).unwrap() + 1)
        .sum()
}

fn longest_distance(program: &str) -> usize {
    let mut reverse_waypoints = WAYPOINTS;
    reverse_waypoints.rotate_left(1);
    reverse_waypoints.reverse();

    let sorted_program: String = reverse_waypoints
        .into_iter()
        .flat_map(|waypoint| {
            let count = program
                .chars()
                .filter(|&instruction| instruction == waypoint)
                .count();
            repeat_n(waypoint, count)
        })
        .collect();

    distance(&sorted_program)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn calculates_distance(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(distance(input), expected);
    }

    #[rstest]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn calculates_longest_distance(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(longest_distance(input), expected);
    }
}
