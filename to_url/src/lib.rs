pub fn to_url(s: &str) -> String {
s.split(' ').collect::<Vec<_>>().join("%20")
}