//! [Dusty Shed](https://adventofcode.com/2026/day/1)

use aoc_client::input;
use std::collections::HashMap;

fn main() {
    let input = input(2026, 1);
    let mut id_counts = parse(&input);
    id_counts.sort_unstable_by_key(|&(_, count)| count);

    let top_three_product: u32 = id_counts.iter().rev().take(3).map(|&(id, _)| id).product();
    println!("The three most often occurring IDs multiplied: {top_three_product}");

    let bottom_three_product: u32 = id_counts.iter().take(3).map(|&(id, _)| id).product();
    println!("The three least often occurring IDs multiplied: {bottom_three_product}");
}

fn parse(input: &str) -> Vec<(u32, u32)> {
    input
        .lines()
        .fold(HashMap::<u32, u32>::new(), |mut acc, line| {
            *acc.entry(line.parse::<u32>().expect("invalid id"))
                .or_default() += 1;
            acc
        })
        .iter()
        .map(|(&id, &count)| (id, count))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const INPUT: &str = indoc! {"
            57
            57
            55
            57
            76
            78
            57
            45
            43
            78
            43
            76
            43
            78
            57
            45
            57
            76
            43
            43
            76
        "};

    #[test]
    fn solves_part_1() {
        let mut id_counts = parse(INPUT);
        id_counts.sort_unstable_by_key(|&(_, count)| count);
        let top_three_product: u32 = id_counts.iter().rev().take(3).map(|&(id, _)| id).product();

        assert_eq!(top_three_product, 186276);
    }

    #[test]
    fn solves_part_2() {
        let mut id_counts = parse(INPUT);
        id_counts.sort_unstable_by_key(|&(_, count)| count);
        let bottom_three_product: u32 = id_counts.iter().take(3).map(|&(id, _)| id).product();

        assert_eq!(bottom_three_product, 193050);
    }
}
