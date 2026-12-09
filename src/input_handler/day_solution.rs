use std::{fmt::{self, Debug, Display}, ops::Deref};
use chrono::TimeDelta;

use crate::input_handler::{day_input::DayInput, day_solver::DaySolver};

pub(super) struct DaySolution<R> {
    day_number: u32,
    result: R,
    duration: TimeDelta
}

impl <R> DaySolution<R> {
    pub(super) fn new(day_number: u32, result: R, duration: std::time::Duration) -> Self {
        Self {day_number, result, duration: TimeDelta::from_std(duration).unwrap()}
    }
}

impl <R: Display> Display for DaySolution<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Solution for Day {}: {}, Duration: {}", self.day_number, self.result, self.duration)
    }
}

impl <R: Debug> Debug for DaySolution<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Solution for Day {}: {:?}, Duration: {}", self.day_number, self.result, self.duration)
    }
}

impl <T, F, I, R> From<DaySolver<T, F, I, R>> for DaySolution<R>
where 
    T: Deref<Target = str>,
    F: Fn(I) -> R,
    I: From<DayInput<T>>
{
    fn from(value: DaySolver<T, F, I, R>) -> Self {
        value.solve()
    }
}