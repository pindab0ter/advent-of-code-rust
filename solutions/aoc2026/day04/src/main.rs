//! [Perilous Pier](https://adventofcode.com/2026/day/4)

use crate::Color::*;
use aoc_client::input;
use std::fmt::Debug;

type Barcode = Vec<Option<Color>>;

#[derive(Debug, PartialEq, Copy, Clone)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn main() {
    let input = input(2026, 4);

    let sum_of_shortest_instructions: usize = input
        .lines()
        .map(parse)
        .map(generate_instructions)
        .map(|instructions| instructions.len())
        .sum();

    println!("The total number of required instructions is {sum_of_shortest_instructions}");

    let shortest_instruction = generate_instructions(parse(&input.replace("\n", ""))).len();

    println!("The shortest possible instruction is {shortest_instruction}");
}

fn generate_instructions(barcode: Barcode) -> Vec<Option<Color>> {
    let mut candidate = vec![];
    'instruction_size: for instruction_size in 1..=barcode.len() {
        candidate = barcode[..instruction_size].to_vec();
        let mut candidate_failed = false;
        'barcode_chunk: for barcode_chunk in barcode.chunks(instruction_size) {
            for i in 0..barcode_chunk.len() {
                let candidate_i = i % instruction_size;
                if let a = candidate[candidate_i]
                    && let b = barcode_chunk[i]
                    && a.is_some()
                    && b.is_some()
                    && a != b
                {
                    candidate_failed = true;
                    break 'barcode_chunk;
                }
                if candidate[candidate_i].is_none() && barcode_chunk[i].is_some() {
                    candidate[candidate_i] = barcode_chunk[i]
                }
            }
        }
        if !candidate_failed {
            break 'instruction_size;
        }
    }
    candidate
}

fn parse(line: &str) -> Barcode {
    line.chars()
        .map(|c| match c {
            'r' => Some(Red),
            'o' => Some(Orange),
            'y' => Some(Yellow),
            'g' => Some(Green),
            'b' => Some(Blue),
            'v' => Some(Violet),
            '?' => None,
            _ => panic!("unexpected value {c}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    // Provided cases
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    // Custom cases
    #[case("ry", 2)]
    fn generates_shortest_possible_instructions(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(generate_instructions(parse(input)).len(), expected);
    }

    #[rstest]
    #[case(
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
        16
    )]
    fn generates_shortest_possible_instruction(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(generate_instructions(parse(input)).len(), expected);
    }
}
