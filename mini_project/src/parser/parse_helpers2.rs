pub fn get_field_name(line: &str, ) -> String {
    /* TODO
    Field names start with a-z and contain only a-z, 0-9, or underscores.
    Spaces and tabs around the equals sign are optional. Each field has
    exactly one value. */
    //TODO: Check for more than one value?
    let mut it = line.split('=');
    let first = it.next();
    let field_name = match first {
        Some(s) => s.trim().to_string(),
        None => return "".to_string(),
    };

    //split at underscore
    let mut split_underscore: Vec<&str> = field_name.split('_').collect();

    for part in split_underscore.iter() {
        if !part.chars().all(|c| c.is_ascii_alphanumeric()) {
            //error, found non alphanumeric Charackter
            return "".to_string();
        }
    }

    let mut field_name: String = "".to_string();

    for (i, part) in split_underscore.iter().enumerate() {
        field_name.push_str(part);
        //stop one early
        if i == split_underscore.len() - 1 {
            break;
        }
        field_name.push('_');
    }

    return field_name;
}

//################
//### UNITTEST ###
//################
//cmd: cargo test parser::parse_helpers2::tests -- --nocapture
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_field_name_pass() {
        assert_eq!("foo", get_field_name("foo=bar"));
        assert_eq!("foo", get_field_name("      foo = bar"));
        assert_eq!("foo_2", get_field_name("foo_2=bar"));
        assert_eq!("", get_field_name("foo_&=bar"));
        assert_eq!("", get_field_name("=foo_2=bar"));
        assert_eq!("", get_field_name("=foo_2=bar"));
        assert_eq!("foo", get_field_name("foo=_2=bar"));
        assert_eq!("foo___2", get_field_name("foo___2=bar"));
    }
}