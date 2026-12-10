use std::fs::File;
use std::io::{self, BufReader, Read};
use std::ops::Deref;
use std::path::Path;

use aoc_client::{AocClient, AocError};

pub(crate) struct DayInput<T: Deref<Target = str>>(T);

impl <T: Deref<Target = str>> Deref for DayInput<T>{
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl <T: Deref<Target = str> + From<String>, P: Deref<Target = Path>> TryFrom<P> for DayInput<T> {
    type Error = io::Error;
    
    fn try_from(value: P) -> Result<Self, Error> {
        let mut ret_string = String::new();
        BufReader::new(File::open(value).unwrap())
        .read_to_string(&mut ret_string)?;
        Ok(DayInput(ret_string.into()))
    }
}

impl From<String> for DayInput<String> {
    fn from(value: String) -> Self {
        Self(value)
    }
}