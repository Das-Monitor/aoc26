use std::ops::Deref;
use std::path::Path;
use std::rc::Rc;
use std::{marker::PhantomData};
use std::fmt::{Display};
use std::time::{Instant};

use super::day_solution::DaySolution;
use super::day_input::{DayInput};

pub(crate) struct DaySolver<F, I, R, T = Rc<str>>
where 
    T: Deref<Target = str>,
    I: From<DayInput<T>>,
    R: Display,
    F: Fn(I) -> R
{
    input: DayInput<T>,
    day_number: u32,
    solve_function: F,
    phantom: PhantomData<(I, R)>,
}

impl <T, F, I, R> DaySolver<F, I, R, T>
where 
    T: Deref<Target = str> + From<String>,
    I: From<DayInput<T>>,
    R: Display,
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

impl <T, F, I, R> DaySolver<F, I, R, T>
where 
    T: Deref<Target = str>,
    I: From<DayInput<T>>,
    R: Display,
    F: Fn(I) -> R
{

    pub(crate) fn solve(self) -> DaySolution<R> {
        let start = Instant::now();
        let res = (self.solve_function)(I::from(self.input));
        let duration = start.elapsed();
        
        DaySolution::new(self.day_number, res, duration)
    }
}

