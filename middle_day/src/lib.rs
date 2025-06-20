// use chrono::prelude::*;
use chrono::*;

pub fn middle_day(year: u32) -> Option<chrono::Weekday> {
// leap years
let dt =  NaiveDate::from_ymd_opt(year as i32, 7, 2)?;


if !dt.leap_year() {
    return Some(dt.weekday());
}
None
}
