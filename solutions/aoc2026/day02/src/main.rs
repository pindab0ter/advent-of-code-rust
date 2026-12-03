//! [Fulminating Farmland](https://adventofcode.com/2026/day/2)

use aoc_client::input;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let program = input(2026, 2);

    let distance = calculate_distance(&program);

    println!("The robot traveled a distance of {distance}");
}

fn calculate_distance(program: &str) -> usize {
    let mut waypoints = WAYPOINTS.iter().cycle();
    waypoints.next();

    program
        .chars()
        .map(|c| waypoints.position(|&n| n == c).unwrap() + 1)
        .sum()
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
        assert_eq!(calculate_distance(input), expected);
    }
}
