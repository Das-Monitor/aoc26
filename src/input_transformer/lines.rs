use std::ops::Deref;

use crate::input_handler::day_input::DayInput;

pub(crate) struct Lines<'a>(std::str::Lines<'a>);

impl <'a, T: Deref<Target = str>> From<&'a DayInput<T>> for Lines<'a> {
    fn from(value: &'a DayInput<T>) -> Self {
        Self(value.trim().lines())
    }
}

impl <'a> Deref for Lines<'a> {
    type Target = std::str::Lines<'a>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}