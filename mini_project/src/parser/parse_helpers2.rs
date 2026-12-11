

pub fn get_field_name(line: &str) -> String {
    /* TODO
    Field names start with a-z and contain only a-z, 0-9, or underscores.
    Spaces and tabs around the equals sign are optional. Each field has
    exactly one value. */
    let mut it = line.split('=');
    let first = it.next();
    match first {
        Some(s) => return s.trim().to_string(),
        None => return "".to_string(),
    }
}