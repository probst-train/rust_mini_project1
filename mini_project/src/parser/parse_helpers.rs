pub fn get_entry_data_int(line: &str, errors: &mut Vec<Box<dyn std::error::Error>>) -> Option<u32> {
    //println!("trying to parse line to number: {}", line);
    let it = line.split('=');
    let tmp = it.last().unwrap_or("");
    let last = tmp.to_string();

    if last.contains("+") {
        errors.push(Box::new(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{:?} contains invalid character '+'.", last),
        )));
        return None;
    }

    let number = last.trim().parse::<u32>();
    match number {
        Ok(v) => return Some(v),
        Err(e) => {
            errors.push(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("Received Error while parsing number {:?}: {:?}", last, e),
            )));
            return None;
        }
    }
}

pub fn get_entry_data_float(
    line: &str,
    errors: &mut Vec<Box<dyn std::error::Error>>,
) -> Option<f64> {
    //println!("trying to parse line to number: {}", line);
    let it = line.split('=');
    let last = it.last().unwrap_or("");

    let number = last.trim().parse::<f64>();
    match number {
        Ok(v) => return Some(v),
        Err(e) => {
            errors.push(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("Received Error while parsing number {:?}: {:?}", last, e),
            )));
            return None;
        }
    }
}
// Current implementation was passing Some() even in the cases were there was no string after the equal sign.
// to avoid panic in the cases where "name=". I introduced a unwrap_or() that adds "" after which I compare if that value is empty
// othercase string is unmodified
pub fn get_entry_data_str(line: &str) -> Result<String,std::io::Error> {
    let it = line.split('=').last().unwrap_or(""); 
    if it.trim().is_empty() {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, " Parsing String No value after = symbol"));
    }

    //check for string
    //TODO check for number of " it should be 2
    let mut parts: Vec<&str> = it.split('"').collect();
    //Expect at least 3 parts for two "
    if parts.len() < 3 {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, " Parsing String Invalid Amount of Quotation marks "));
    }

    // Remove the first and the last part
    parts.pop();
    parts.remove(0);
    let mut value: String = "".to_string();

    // //add the missing " back in
    for (i, part) in parts.iter().enumerate() {
        value.push_str(part);
        //stop one early
        if i == parts.len() - 1 {
            break;
        }
        value.push('"');
    }

    Ok(value)
}

pub fn get_field_name(line: &str, errors: &mut Vec<Box<dyn std::error::Error>>) -> String {
    let mut it = line.split('=');
    let first = it.next();
    let field_name = match first {
        Some(s) => s.trim().to_string(),
        None => return "".to_string(),
    };

    //split at underscore
    let split_underscore: Vec<&str> = field_name.split('_').collect();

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
//cmd: cargo test parser::parse_helpers::tests -- --nocapture
#[cfg(test)]
mod tests {
    use super::*;
    use crate::my_error::error_handling::output_errors_to_std_err;

    #[test]
    fn get_entry_data_int_pass() {
        let test_lines = vec!["battery_capacity_mah=6000", "battery_capacity_mah=042"];
        let expected: Vec<Option<u32>> = vec![Some(6000u32), Some(42u32)];
        let mut errors = Vec::new();
        let result: Vec<Option<u32>> = test_lines
            .iter()
            .map(|&line| get_entry_data_int(line, &mut errors))
            .collect();
        assert_eq!(result, expected);

        let expected_errors: Vec<Box<dyn std::error::Error>> = Vec::new();
        assert!(errors.is_empty());
    }

    #[test]
    fn get_entry_data_int_fail() {
        let test_lines = vec![
            "battery_capacity_mah=6000.0",
            "battery_capacity_mah=-1",
            "battery_capacity_mah=6e3",
            "battery_capacity_mah=+42",
            "battery_capacity_mah=1.5",
            "battery_capacity_mah=1.5e2",
            "battery_capacity_mah=.5",
            "battery_capacity_mah=5 x",
            "battery_capacity_mah=inf",
            "battery_capacity_mah=true",
            "battery_capacity_mah=True",
            "battery_capacity_mah=false",
            "battery_capacity_mah=False",
        ];
        let mut expected: Vec<Option<u32>> = vec![];
        test_lines.iter().for_each(|_| expected.push(None));
        let mut errors = Vec::new();
        let result: Vec<Option<u32>> = test_lines
            .iter()
            .map(|&line| get_entry_data_int(line, &mut errors))
            .collect();
        assert_eq!(result, expected);

        let expected_errors = vec![
            "Received Error while parsing number \"6000.0\": ParseIntError { kind: InvalidDigit }",
            "Received Error while parsing number \"-1\": ParseIntError { kind: InvalidDigit }",
            "Received Error while parsing number \"6e3\": ParseIntError { kind: InvalidDigit }",
            "\"+42\" contains invalid character '+'.",
            "Received Error while parsing number \"1.5\": ParseIntError { kind: InvalidDigit }",
            "Received Error while parsing number \"1.5e2\": ParseIntError { kind: InvalidDigit }",
            "Received Error while parsing number \".5\": ParseIntError { kind: InvalidDigit }",
            "Received Error while parsing number \"5 x\": ParseIntError { kind: InvalidDigit }",
            "Received Error while parsing number \"inf\": ParseIntError { kind: InvalidDigit }",
            "Received Error while parsing number \"true\": ParseIntError { kind: InvalidDigit }",
            "Received Error while parsing number \"True\": ParseIntError { kind: InvalidDigit }",
            "Received Error while parsing number \"false\": ParseIntError { kind: InvalidDigit }",
            "Received Error while parsing number \"False\": ParseIntError { kind: InvalidDigit }",
        ];
        let actual_errors: Vec<String> = errors.iter().map(|error| format!("{error}")).collect();
        assert_eq!(actual_errors, expected_errors);
    }

    #[test]
    fn check_data_str_after_equal_sign_pass(){
        let input: &str = "name = \"Northwind\"";
        let result = get_entry_data_str(input).unwrap();
        assert_eq!(result, String::from("Northwind"));
    }

    #[test]
    fn check_data_str_after_equal_sign_fail(){
        let input: &str = "name = ";
        let result = get_entry_data_str(input);
        assert_eq!(result.unwrap_err().kind(),std::io::ErrorKind::InvalidData);
    }

    #[test]
    fn check_data_str_not_enough_quotations(){
        let input: &str = "name = \"Northwind";
        let result = get_entry_data_str(input);
        assert_eq!(result.unwrap_err().kind(),std::io::ErrorKind::InvalidData);
    }

    
    #[test]
    fn check_data_str_spaces_within_name(){
        let input: &str = "name = \" Northwind \"";
        let result = get_entry_data_str(input).unwrap();
        assert_eq!(result, String::from(" Northwind "));
    }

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
