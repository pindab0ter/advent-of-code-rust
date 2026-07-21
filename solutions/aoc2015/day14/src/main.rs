//! [Reindeer Olympics](https://adventofcode.com/2015/day/14)

use aoc_client::input;
use common::timed;
use std::cmp::min;
use std::convert::Infallible;
use std::str::FromStr;

#[derive(Debug)]
struct Reindeer {
    fly_speed: u32,
    fly_duration: u32,
    rest_duration: u32,
}

impl FromStr for Reindeer {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (_, rest) = s.split_once(" can fly ").unwrap();
        let (fly_speed, rest) = rest.split_once(" km/s for ").unwrap();
        let (fly_duration, rest) = rest
            .split_once(" seconds, but then must rest for ")
            .unwrap();
        let (rest_duration, _) = rest.split_once(" seconds.").unwrap();

        Ok(Reindeer {
            fly_speed: fly_speed.parse().unwrap(),
            fly_duration: fly_duration.parse().unwrap(),
            rest_duration: rest_duration.parse().unwrap(),
        })
    }
}

impl Reindeer {
    fn race(&self, seconds: u32) -> u32 {
        let mut flying = true;
        let mut seconds_remaining = seconds;
        let mut kilometers_traveled = 0;

        while seconds_remaining > 0 {
            if flying {
                kilometers_traveled += min(seconds_remaining, self.fly_duration) * self.fly_speed;
                seconds_remaining = seconds_remaining.saturating_sub(self.fly_duration);
                flying = !flying;
            } else {
                seconds_remaining = seconds_remaining.saturating_sub(self.rest_duration);
                flying = !flying;
            }
        }

        kilometers_traveled
    }
}

fn main() {
    let input = input(2015, 14);
    let reindeer = input.lines().map(|line| line.parse().unwrap());

    let winning_distance = timed("racing all reindeer", || {
        reindeer
            .map(|reindeer: Reindeer| reindeer.race(2503))
            .max()
            .unwrap()
    });

    println!("The distance the winning reindeer traveled is: {winning_distance}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(Reindeer { fly_speed: 14, fly_duration: 10, rest_duration: 127 }, 1120)]
    #[case(Reindeer { fly_speed: 16, fly_duration: 11, rest_duration: 162 }, 1056)]
    fn finds_the_traveled_distance(#[case] reindeer: Reindeer, #[case] expected: u32) {
        assert_eq!(reindeer.race(1000), expected);
    }
}
