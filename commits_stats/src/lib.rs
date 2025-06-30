use std::collections::HashMap;
use chrono::Utc;
use chrono::DateTime;
use chrono::Datelike;

pub fn commits_per_week(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut res = HashMap::new();
    for c in data.members() {
       let date_str = c["commit"]["author"]["date"].to_string();
        let date_str = date_str.trim_matches('"');

        let date = DateTime::parse_from_rfc3339(date_str).unwrap();
        let date = date.with_timezone(&Utc);
        let iso_week = date.iso_week();
        let year = iso_week.year();
        let week = iso_week.week();

        let count = res.entry(format!("{}-W{}", year, week)).or_insert(0);
        *count += 1;

    }
    // res.insert("".to_string(), 0);
    res
}

pub fn commits_per_author(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut res = HashMap::new();
    for c in data.members() {
        let date = c["author"]["login"].to_string();
        let count = res.entry(date.clone()).or_insert(0);
        *count += 1;
    }
    res
}