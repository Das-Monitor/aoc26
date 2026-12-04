use std::{fmt::Display, marker::PhantomData};

pub struct PhantomDisplay(PhantomData<()>);

impl Display for PhantomDisplay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("")
    }
}

pub(crate) enum Output<X: Display, Y: Display = PhantomDisplay> {
    Singular(X),
    Pair(X, Y),
    Custom(X)
}

impl <X: Display, Y: Display> Display for Output<X, Y> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Singular(x) => write!(f, "Solution for Part 1: {}", x),
            Self::Pair(x, y) => write!(f, "Part 1: {}, Part 2: {}", x, y),
            Self::Custom(c) => c.fmt(f),
        }
    }
}