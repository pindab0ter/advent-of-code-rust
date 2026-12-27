//! [Rhythmic Factory](https://adventofcode.com/2026/day/5)

mod button;
mod fancy_microwave;

use crate::button::Button;
use crate::fancy_microwave::FancyMicrowave;
use aoc_client::input;
use common::timed;
use itertools::{Itertools, iproduct};

fn main() {
    let buttons = parse(&input(2026, 5));

    let sum: u32 = timed("processing sequences", || {
        three_button_sequences(&buttons)
            .map(|sequence| FancyMicrowave::from(&sequence).value())
            .unique()
            .sum()
    });

    println!("The sum of every number reachable in at least three button presses is: {sum}");
}

fn parse(line: &str) -> Vec<Button> {
    line.split(['[', ']', ' '])
        .filter(|s| !s.is_empty())
        .map(Button::parse)
        .collect()
}

fn three_button_sequences(buttons: &[Button]) -> impl Iterator<Item = [Button; 3]> {
    let first_buttons = buttons
        .iter()
        .filter(|button| button.is_valid_first_button());

    iproduct!(first_buttons, buttons, buttons).map(|(a, b, c)| [*a, *b, *c])
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("[9][oct][bksp]", 1)]
    #[case("[9][/2][/2]", 2)]
    #[case("[9][/2]", 4)]
    #[case("[9][oct][/2]", 5)]
    #[case("[9][*9][bksp]", 8)]
    #[case("[9]", 9)]
    #[case("[9][oct]", 11)]
    #[case("[9][oct][oct]", 13)]
    #[case("[9][/2][*9]", 36)]
    #[case("[9][*9][/2]", 40)]
    #[case("[9][9][/2]", 49)]
    #[case("[9][*9]", 81)]
    #[case("[9][*9][1->9]", 89)]
    #[case("[9][9]", 99)]
    #[case("[9][oct][9]", 119)]
    #[case("[9][*9][oct]", 121)]
    #[case("[9][9][oct]", 143)]
    #[case("[9][*9][*9]", 729)]
    #[case("[9][*9][9]", 819)]
    #[case("[9][9][*9]", 891)]
    #[case("[9][9][9]", 999)]
    fn solves_part_1(#[case] input: &str, #[case] expected: u32) {
        let fancy_microwave = FancyMicrowave::from(&parse(input));
        assert_eq!(fancy_microwave.value(), expected);
    }
}
