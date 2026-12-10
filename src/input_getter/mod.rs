use std::{error::Error, ops::Deref};

use chrono::format::Numeric::Day;

use crate::{input_getter::download::TokenSource, input_handler::day_input::DayInput};

mod download;

pub(crate) struct InputGetter <S, P>
where 
    S: Deref<Target = str>,
    P: Deref<Target = Path>
{
    day: u32,
    year: i32,
    source: InputSourceOptions<S, P>
}

enum InputSourceOptions <S, P> 
where 
    S: Deref<Target = str>,
    P: Deref<Target = Path>
{
    Download(TokenSource<S, P>),
    File(P),
    Direct(String)
}


#[derive(Debug)]
enum InputError {
    DownloadError(AocError),
    IOError(io::Error),
    None(!)
}

impl Error for InputError {}

impl <S, P> InputGetter<S, P>
where 
    S: Deref<Target = str>,
    P: Deref<Target = Path>
{
    fn get_input(&self) -> Result<DayInput<String>, InputError> {
        match self.source {
            InputSourceOptions::Download(token_source) => Self::try_download(self.day, self.year, token_source)?.into(),
            InputSourceOptions::File(path) => DayInput::try_from(path).map_err(|e| InputError::IOError(e)),
            InputSourceOptions::Direct(string) => Ok(string.into()),
        }
    }
}