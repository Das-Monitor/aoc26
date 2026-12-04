use std::rc::Rc;

use crate::{input_handler::day_input::DayInput, input_transformer::lines::Lines, output::Output};

pub fn day1(input: DayInput<Rc<str>>) -> Output<u64> {
    Output::Singular(64)
}