pub fn get_field_name(line: &str, errors: &mut Vec<Box<dyn std::error::Error>>) -> String {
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
            errors.push(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("Found non alphanumeric character while parsing"),
            )));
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
        let mut errors = Vec::new();
        assert_eq!("foo", get_field_name("foo=bar", &mut errors));
        assert_eq!("foo", get_field_name("      foo = bar", &mut errors));
        assert_eq!("foo_2", get_field_name("foo_2=bar", &mut errors));
        assert_eq!("", get_field_name("foo_&=bar", &mut errors));
        assert_eq!("", get_field_name("=foo_2=bar", &mut errors));
        assert_eq!("", get_field_name("=foo_2=bar", &mut errors));
        assert_eq!("foo", get_field_name("foo=_2=bar", &mut errors));
        assert_eq!("foo___2", get_field_name("foo___2=bar", &mut errors));
    }
}