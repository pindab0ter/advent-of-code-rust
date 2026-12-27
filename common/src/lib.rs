pub mod direction;
pub mod grid;
pub mod point;
pub mod vector;

pub use direction::Direction;
use std::hint::black_box;

use std::time::{Duration, Instant};

pub fn timed<T>(label: &str, work: impl FnOnce() -> T) -> T {
    if cfg!(debug_assertions) {
        println!("warning: debug build, timings are not representative");
    }

    let start = Instant::now();
    let result = work();

    println!("{label} took {:.0?}", start.elapsed());

    result
}

pub fn benchmarked<T>(label: &str, mut work: impl FnMut() -> T) -> T {
    if cfg!(debug_assertions) {
        println!("warning: debug build, timings are not representative");
    }

    let warmup_deadline = Instant::now() + Duration::from_millis(100);
    while Instant::now() < warmup_deadline {
        black_box(work());
    }

    let measurement_deadline = Instant::now() + Duration::from_secs(1);
    let mut durations = vec![];

    let result = loop {
        let start = Instant::now();
        let result = black_box(work());
        durations.push(start.elapsed());
        if durations.len() >= 10 && Instant::now() >= measurement_deadline {
            break result;
        }
    };

    durations.sort_unstable();

    println!(
        "{label} took {:.0?} (median of {} runs, min {:.0?})",
        durations[durations.len() / 2],
        durations.len(),
        durations[0],
    );

    result
}
