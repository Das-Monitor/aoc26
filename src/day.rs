use std::{ffi::OsStr, marker::PhantomData};
use std::fmt::Debug;
use std::time::Instant;

use crate::file_inputs::{get_input, get_lines};

pub(crate) struct DaySolver<F, I, R>
where 
    I: for <'a> From<Vec<&'a str>>,
    R: Sized + Debug,
    F: Fn(I) -> R
{
    input_path: &'static OsStr,
    day_number: u32,
    solve_function: F,
    _phantom1: PhantomData<I>,
    _phantom2: PhantomData<R>
}

impl <F, I, R> DaySolver<F, I, R>
where 
    I: for <'a> From<Vec<&'a str>>,
    R: Sized + Debug,
    F: Fn(I) -> R
    
{
    pub(crate) fn new(
        input_path: &'static OsStr, 
        day_number: u32, 
        solve_function: F
    ) -> DaySolver<F, I, R> {
        DaySolver { input_path, day_number, solve_function }
    }

    pub(crate) fn run_day(self) {
        let start = Instant::now();
        let input = get_input(self.input_path);
        let lines = get_lines(&input);
        let res = (self.solve_function)(I::from(lines));
        let duration = start.elapsed();
        println!("Day {} Result: {:?}, Duration: {:?}", self.day_number, res, duration)
    }
}


