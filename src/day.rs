use std::ops::Deref;
use std::path::Path;
use std::{marker::PhantomData};
use std::fmt::Debug;
use std::time::Instant;

use crate::file_inputs::{DayInput};

pub(crate) struct DaySolver<'a, T, F, I, R>
where 
    T: Deref<Target = &'a str> + 'a,
    I: From<&'a DayInput<'a, T>>,
    R: Sized + Debug,
    F: Fn(I) -> R
{
    input: DayInput<'a, T>,
    day_number: u32,
    solve_function: F,
    phantom: PhantomData<(I, R)>,
}

impl <'a, T, F, I, R> DaySolver<'a, T, F, I, R>
where 
    T: Deref<Target = &'a str> + From<String>,
    I: From<&'a DayInput<'a, T>>,
    R: Sized + Debug,
    F: Fn(I) -> R,
{
    pub(crate) fn new<P: AsRef<Path>>(
        input_path: P, 
        day_number: u32, 
        solve_function: F
    ) -> Self {
        DaySolver { input: input_path.into(), day_number, solve_function, phantom: PhantomData{} }
    }

}

impl <'a, T, F, I, R> DaySolver<'a, T, F, I, R>
where 
    T: Deref<Target = &'a str>,
    I: From<&'a DayInput<'a, T>>,
    R: Sized + Debug,
    F: Fn(I) -> R
{

    pub(crate) fn solve(&'a self) {
        let start = Instant::now();
        let res = (self.solve_function)(I::from(&self.input));
        let duration = start.elapsed();
        println!("Day {} Result: {:?}, Duration: {:?}", self.day_number, res, duration)
    }
}


