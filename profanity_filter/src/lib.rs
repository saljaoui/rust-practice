// Empty file
pub fn check_ms(message: &str) -> Result<&str, &str> {

  if message == "stupid" {
    Ok("hello there")
  }
  Err("ERROR: illegal")
}