mod input_handler;
use input_handler::day_solver::DaySolver;

mod input_transformer;
mod output;

mod input_getter;

mod day1;
use day1::day1;

use std::ffi::OsStr;
use std::sync::LazyLock;

struct Paths {
    day1: &'static OsStr,
    /*day2: &'static OsStr,
    day3: &'static OsStr,
    day4: &'static OsStr,
    day5: &'static OsStr,
    day6: &'static OsStr,
    day7: &'static OsStr,
    day8: &'static OsStr,
    day9: &'static OsStr,*/
}

static PATHS: LazyLock<Paths> = LazyLock::new(|| Paths {
    day1: OsStr::new(r"data/day1/input.txt"),
    /*day2: OsStr::new(r"data/day2/input.txt"),
    day3: OsStr::new("data/day3/input.txt"),
    day4: OsStr::new(r"data/day4/input.txt"),
    day5: OsStr::new(r"data/day5/input.txt"),
    day6: OsStr::new(r"data/day6/input.txt"),
    day7: OsStr::new(r"data/day7/input.txt"),
    day8: OsStr::new(r"data/day8/input.txt"),
    day9: OsStr::new(r"data/day9/input.txt"),*/
});

fn main() {
    //day 1
    let day1 = DaySolver::new(PATHS.day1, 1, day1);

    println!("{}", day1.solve())

    //day 2 (Currently not correct)
    /*run_day(DaySolution::new(PATHS.day2, 2, day2));

    //day 3
    run_day(DaySolution::new(PATHS.day3, 3, day3));

    //day 4
    run_day(DaySolution::new(PATHS.day4, 4, day4));

    //day 5
    run_day(DaySolution::new(PATHS.day5, 5, day5));

    //day 6
    run_day(DaySolution::new(PATHS.day6, 6, day6));*/
}