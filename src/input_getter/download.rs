use std::{fs::File, ops::Deref, path::Path};

use aoc_client::{AocClient, AocClientBuilder, AocError, PuzzleDay};

use crate::input_getter::InputGetter;

pub(crate) enum TokenSource<S, P> 
where 
    S: Deref<Target = str>,
    P: Deref<Target = Path>
{
    Direct(S),
    File(P),
}

impl <S, P> InputGetter<S, P> 
where 
    S: Deref<Target = str>,
    P: Deref<Target = Path>
{
    pub(super) fn try_download(day: u32, year: i32, token_source: TokenSource<S, P>) -> Result<String, AocError> 
    {
        let mut builder = AocClientBuilder::default();
        match token_source {
            Direct(s) => builder.session_cookie(s),
            File(P) => builder.session_cookie_from_file(P)
        }?.day(day)?.year(year)?.build()?.get_input()
    }
}