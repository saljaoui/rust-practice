// Empty file
pub fn check_ms(message: &str) -> Result<&str, &str> {

  if message == "stupid" {
    return Ok("hello there")
  }
  Err("ERROR: illegal")
}