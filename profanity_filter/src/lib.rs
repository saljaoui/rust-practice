// Empty file
pub fn check_ms(message: &str) -> Result<&str, &str> {

  // println!("{:?}", message);
  if message.contains("stupid") || message.is_empty() {
    return Err("ERROR: illegal")
  }
  Ok("hello there")
  
}