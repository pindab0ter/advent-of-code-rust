//! [Fulminating Farmland](https://adventofcode.com/2026/day/2)

use aoc_client::input;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let program = input(2026, 2);

    let distance = calculate_distance(&program);

    println!("The robot traveled a distance of {distance}");
}

fn calculate_distance(program: &str) -> u32 {
    let mut distance: u32 = 0;
    let mut waypoints = WAYPOINTS.iter().cycle();
    waypoints.next();

    for target in program.chars() {
        distance += 1;
        while *waypoints.next().unwrap() != target {
            distance += 1;
        }
    }

    distance
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn solves_part_1(#[case] input: &str, #[case] expected: u32) {
        assert_eq!(calculate_distance(input), expected);
    }
}
