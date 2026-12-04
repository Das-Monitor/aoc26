use std::fmt::Display;

pub(crate) struct Output<T: Display>(T);

impl <T: Display> Display for Output<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Solution for Part 1: {}", self.0)
    }
}