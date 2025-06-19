#[derive(PartialEq)]
pub enum Security {
    Unknown,
    Message,
    Warning,
    NotFound,
    UnexpectedUrl,
}

pub fn fetch_data(server: Result<&str, &str>, security_level: Security) -> String {
    if security_level == Security::Unknown {
        return server.unwrap().to_string();
    } else if security_level == Security::Message {
        return server.expect("ERROR: program stops").to_string();
    } else if security_level == Security::Warning {
       return server.unwrap_or("WARNING: check the server").to_string();
    } else if security_level == Security::NotFound {
        match server {
            Ok(url) => return url.to_string(),
            Err(err) => return format!("Not found: {}", err),
        }
    } else {
       return server.unwrap_err().to_string()
    }
}