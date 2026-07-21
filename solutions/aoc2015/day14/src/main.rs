//! [Reindeer Olympics](https://adventofcode.com/2015/day/14)

use aoc_client::input;
use common::timed;
use common_macros::timed;
use std::convert::Infallible;
use std::iter::repeat_n;
use std::str::FromStr;

#[derive(Debug, Copy, Clone)]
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
    fn distance_at(&self, seconds: u32) -> u32 {
        let cycle_duration = self.fly_duration + self.rest_duration;
        let full_cycles = seconds / cycle_duration;
        let remaining_seconds = seconds % cycle_duration;
        let seconds_spent_flying =
            full_cycles * self.fly_duration + remaining_seconds.min(self.fly_duration);

        seconds_spent_flying * self.fly_speed
    }
}

const RACE_DURATION: u32 = 2503;

fn main() {
    let input = input(2015, 14);
    let reindeer = input
        .lines()
        .flat_map(|line| line.parse())
        .collect::<Vec<Reindeer>>();

    let winning_distance = timed("racing all reindeer", || {
        reindeer
            .iter()
            .map(|reindeer| reindeer.distance_at(RACE_DURATION))
            .max()
            .unwrap()
    });

    println!("The distance the winning reindeer traveled is: {winning_distance}\n");

    let scores = scoring_race(&reindeer, RACE_DURATION);
    let winning_score = scores.iter().max().unwrap();
    println!("The winning reindeer scored {winning_score} points");
}

#[timed]
fn scoring_race(reindeer: &[Reindeer], seconds: u32) -> Vec<u32> {
    let mut scores = repeat_n(0, reindeer.len()).collect::<Vec<_>>();

    for t in 1..=seconds {
        // Determine which distance is the furthest ahead
        let leading_distance = reindeer.iter().map(|r| r.distance_at(t)).max().unwrap();

        // Award score to each reindeer that is currently (tied for) first
        for (r, score) in reindeer.iter().zip(scores.iter_mut()) {
            if r.distance_at(t) == leading_distance {
                *score += 1;
            }
        }
    }

    scores
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const RACE_DURATION: u32 = 1000;
    const COMET: Reindeer = Reindeer {
        fly_speed: 14,
        fly_duration: 10,
        rest_duration: 127,
    };
    const DANCER: Reindeer = Reindeer {
        fly_speed: 16,
        fly_duration: 11,
        rest_duration: 162,
    };

    #[rstest]
    #[case(COMET, 1120)]
    #[case(DANCER, 1056)]
    fn calculates_the_distance_at_a_given_moment(
        #[case] reindeer: Reindeer,
        #[case] expected: u32,
    ) {
        assert_eq!(reindeer.distance_at(RACE_DURATION), expected);
    }

    #[test]
    fn determines_the_score() {
        let reindeer = vec![DANCER, COMET];

        let scores = scoring_race(&reindeer, RACE_DURATION);

        assert_eq!(scores[0], 689);
        assert_eq!(scores[1], 312);
    }
}
