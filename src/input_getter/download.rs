use std::{path::Path};

use aoc_client::{AocClient, AocError};

pub(crate) enum TokenSource<S, P> 
where 
    S: Deref<Target = str>,
    P: Deref<Target = Path>
{
    This(S),
    File(P),
}

fn try_download<S, P>(day: u64, year: u64, token_source: TokenSource<S, P>) -> Result<AocClient, AocError> 
where 
    S: Deref<Target = str>,
    P: Deref<Target = Path>
{
    
}