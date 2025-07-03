pub fn delete_prefix<'s>(prefix: &'s str, s: &'s str) -> Option<&'s str> {
    if s.starts_with(prefix) {
        Some(&s[prefix.len()..])
    } else {
        None
    }
}