use std::fmt::{self, Display};
use chrono::TimeDelta;

pub(crate) struct DaySolution<R: Display> {
    day_number: u32,
    result: R,
    duration: TimeDelta
}

impl <R: Display> DaySolution<R> {
    pub(super) fn new(day_number: u32, result: R, duration: std::time::Duration) -> Self {
        Self {day_number, result, duration: TimeDelta::from_std(duration).unwrap()}
    }
}

impl <R: Sized + Display> Display for DaySolution<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Solution for Day {}: {}, Duration: {}", self.day_number, self.result, self.duration)
    }
}