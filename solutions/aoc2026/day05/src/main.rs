//! [Rhythmic Factory](https://adventofcode.com/2026/day/5)

mod button;
mod fancy_microwave;

use crate::button::Button;
use crate::fancy_microwave::FancyMicrowave;
use aoc_client::input;
use common::benchmarked;
use itertools::{Itertools, iproduct};
use std::collections::HashSet;

fn main() {
    let buttons = parse(&input(2026, 5));

    let three_press_sum: u32 =
        benchmarked("summing three button values", || three_press_sum(&buttons));

    println!("The sum of every number reachable in three button presses is: {three_press_sum}");

    let sum_of_all_numbers: u32 =
        benchmarked("summing reachable values", || reachable_sum(&buttons));

    println!("The sum of all reachable numbers with at most four digits is: {sum_of_all_numbers}");
}

fn three_press_sum(buttons: &[Button]) -> u32 {
    let first_buttons = buttons
        .iter()
        .filter(|&button| button.is_valid_first_button());

    iproduct!(first_buttons, buttons, buttons)
        .map(|(&a, &b, &c)| [a, b, c])
        .map(|sequence| FancyMicrowave::from_buttons(&sequence).get())
        .unique()
        .sum()
}

fn reachable_sum(buttons: &[Button]) -> u32 {
    fn explore(value: u32, reached: &mut HashSet<u32>, buttons: &[Button]) {
        if !reached.insert(value) {
            return;
        }

        for &button in buttons {
            if let Ok(next) = FancyMicrowave::from_value(value).press(button) {
                explore(next, reached, buttons);
            }
        }
    }

    let mut reached = HashSet::new();
    explore(0, &mut reached, buttons);
    reached.iter().sum()
}

fn parse(line: &str) -> Vec<Button> {
    line.split(['[', ']', ' '])
        .filter(|s| !s.is_empty())
        .map(Button::parse)
        .collect()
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
    #[case("[9][9][9][9]", 9999)]
    #[case("[9][9][9][9][9]", 9999)]
    #[case("[4][0][9][6][*2]", 8192)]
    #[case("[4][0][9][6][*2][*2]", 8192)]
    fn shows_value_after_presses(#[case] input: &str, #[case] expected: u32) {
        let fancy_microwave = FancyMicrowave::from_buttons(&parse(input));
        assert_eq!(fancy_microwave.get(), expected);
    }
}
