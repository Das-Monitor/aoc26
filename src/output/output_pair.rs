use std::fmt::Display;

pub(crate) struct OutputPair<X: Display, Y: Display> (X, Y);

impl <X: Display, Y: Display> Display for OutputPair<X, Y> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Part 1: {}, Part 2: {}", self.0, self.1)
    }
}