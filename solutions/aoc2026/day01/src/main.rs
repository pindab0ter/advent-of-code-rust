//! [Dusty Shed](https://adventofcode.com/2026/day/1)

use aoc_client::input;
use std::collections::HashMap;

fn main() {
    let input = input(2026, 1);
    let ids = parse(&input);
    let top_three_product = top_three_product(&ids);

    println!(
        "The three most often occurring IDs multiplied: {}",
        top_three_product
    );
}

fn parse(input: &str) -> Vec<u32> {
    input
        .lines()
        .map(|line| line.parse::<u32>().expect("invalid id"))
        .collect()
}

fn top_three_product(ids: &[u32]) -> u32 {
    let mut counts_by_id: HashMap<u32, u32> = HashMap::new();

    for id in ids {
        *counts_by_id.entry(*id).or_default() += 1;
    }

    let mut counts: Vec<u32> = counts_by_id.values().copied().collect();
    counts.sort_unstable_by(|a, b| b.cmp(a));

    let threshold = counts[2];

    counts_by_id
        .into_iter()
        .filter(|(_id, count)| *count >= threshold)
        .take(3)
        .map(|(id, _count)| id)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    #[test]
    fn solves_part_1() {
        let input = indoc! {"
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

        let ids = parse(input);

        assert_eq!(top_three_product(&ids), 186276);
    }
}
