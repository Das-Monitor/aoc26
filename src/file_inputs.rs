use std::ffi::OsStr;
use std::fs::File;
use std::io::{BufReader, Read};

pub(crate) fn get_input(path_string: &OsStr) -> String {
    let mut ret_string = String::new();
    BufReader::new(File::open(path_string).unwrap())
        .read_to_string(&mut ret_string)
        .unwrap();
    ret_string
}

pub(crate) fn get_lines(string: &str) -> Vec<&str> {
    string.trim().lines().collect()
}