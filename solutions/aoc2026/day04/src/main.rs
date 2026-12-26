//! [Perilous Pier](https://adventofcode.com/2026/day/4)

use aoc_client::input;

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

    let total_instruction_count: usize = input
        .lines()
        .map(parse)
        .map(|barcode| find_shortest_instructions(&barcode))
        .map(|instructions| instructions.len())
        .sum();

    println!("The total number of required instructions is {total_instruction_count}");

    let combined_barcode = parse(&input.replace('\n', ""));
    let combined_instruction_count = find_shortest_instructions(&combined_barcode).len();

    println!("The shortest possible instruction is {combined_instruction_count}");
}

fn find_shortest_instructions(barcode: &[Option<Color>]) -> Vec<Option<Color>> {
    (1..=barcode.len())
        .find_map(|len| instructions_of_len(barcode, len))
        .unwrap()
}

fn instructions_of_len(barcode: &[Option<Color>], len: usize) -> Option<Vec<Option<Color>>> {
    let mut candidate = barcode[..len].to_vec();
    for chunk in barcode.chunks(len).skip(1) {
        for (instruction, &barcode_element) in candidate.iter_mut().zip(chunk) {
            match (*instruction, barcode_element) {
                (Some(x), Some(y)) if x != y => return None,
                (None, Some(y)) => *instruction = Some(y),
                _ => {}
            }
        }
    }
    Some(candidate)
}

fn parse(line: &str) -> Vec<Option<Color>> {
    use crate::Color::*;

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
    // Part 2
    #[case(
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
        16
    )]
    fn generates_shortest_possible_instructions(#[case] input: &str, #[case] expected: usize) {
        assert_eq!(find_shortest_instructions(&parse(input)).len(), expected);
    }
}
