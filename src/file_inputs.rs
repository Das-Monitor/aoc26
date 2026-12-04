use std::ffi::OsStr;
use std::fs::File;
use std::io::{BufReader, Read};
use std::ops::Deref;
use std::path::Path;

pub(crate) struct DayInput<'a, T: Deref<Target = &'a str>>(T);

impl <'a, T: Deref<Target = &'a str>> Deref for DayInput<'a, T>{
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl <'a, T: Deref<Target = &'a str> + From<String>, P: AsRef<Path>> From<P> for DayInput<'a, T> {
    fn from(value: P) -> Self {
        let mut ret_string = String::new();
        BufReader::new(File::open(value).unwrap())
        .read_to_string(&mut ret_string)
        .unwrap();
        DayInput(ret_string.into())
    }
}  