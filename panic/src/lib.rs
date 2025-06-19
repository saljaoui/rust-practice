use std::fs::File;

pub fn open_file(s: &str) -> File {
    File::open("foo.txt").unwrap()
}