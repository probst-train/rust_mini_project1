use crate::data_structure::device_status;
use crate::parser::parse_helpers;

#[derive(Debug, PartialEq)]
pub struct Common {
    pub name: Option<String>,
    pub manufacturer: Option<String>,
    pub serial_number: Option<String>,
    pub status: Option<device_status::Status>,
}

impl Common {
    pub fn new() -> Self {
        Common {
            name: None,
            manufacturer: None,
            serial_number: None,
            status: None,
        }
    }

    pub fn fill(&mut self, input: &str, errors: &mut Vec<Box<dyn std::error::Error>>) {
        let field_name: String = parse_helpers::get_field_name(input, errors);
        match input {
            //search for = and make exact match instead of contains
            input if field_name.eq("name") => 
                if self.name == None { 
                    self.name = match parse_helpers::get_entry_data_str(input) {
                        Ok(v) => Some(v),
                        Err(error) => {errors.push(Box::new(error)); None}
                }} else {
                    errors.push(Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("Can not overwrite field_name: name"),
                    )))
                },
            input if field_name.eq("manufacturer") => 
                if self.manufacturer == None { 
                    self.manufacturer =  match parse_helpers::get_entry_data_str(input) {
                        Ok(v) => Some(v),
                        Err(error) => {errors.push(Box::new(error)); None}
                    }
                } else {
                    errors.push(Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("Can not overwrite field_name: manufacturer"),
                    )))
                },
            input if field_name.eq("serial_number") => 
                if self.serial_number == None { 
                    self.serial_number =  match parse_helpers::get_entry_data_str(input) {
                        Ok(v) => Some(v),
                        Err(error) => {errors.push(Box::new(error)); None}
                    }
                } else {
                    errors.push(Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("Can not overwrite field_name: serial_number"),
                    )))
                },
            input if field_name.eq("status") => 
                if self.status == None { 
                    self.status = device_status::Status::from_string(
                        &parse_helpers::get_entry_data_str(input).unwrap(),
                    )
                } else {
                    errors.push(Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("Can not overwrite field_name: status"),
                    )))
                },
            _ => (),
        }
    }

    //Return true if any member is None, else false
    pub fn is_any_None(&self) -> bool {
        self.name.is_none()
            || self.manufacturer.is_none()
            || self.serial_number.is_none()
            || self.status.is_none()
    }
}

//################
//### UNITTEST ###
//################
//cmd: cargo test data_structure::common::tests -- --nocapture
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_name() {
        let mut common: Common = Common::new();
        let expected_common: Common = Common {
            name: Some("Pebble".to_string()),
            manufacturer: None,
            serial_number: None,
            status: None,
        };
        let mut errors = Vec::new();
        common.fill("    name = \"Pebble\"", &mut errors);
        assert_eq!(expected_common, common);
    }

    #[test]
    fn fill_manufacturer() {
        let mut common: Common = Common::new();
        let expected_common: Common = Common {
            name: None,
            manufacturer: Some("FERROS Demo".to_string()),
            serial_number: None,
            status: None,
        };
        let mut errors = Vec::new();
        common.fill("manufacturer = \"FERROS Demo\"", &mut errors);
        assert_eq!(expected_common, common);
    }

    #[test]
    fn fill_operating_hours() {
        let mut common: Common = Common::new();
        let expected_common: Common = Common {
            name: None,
            manufacturer: None,
            serial_number: Some("G-2001".to_string()),
            status: None,
        };
        let mut errors = Vec::new();
        common.fill("serial_number = \"G-2001\"", &mut errors);
        assert_eq!(expected_common, common);
    }

    #[test]
    fn fill_status() {
        let mut common: Common = Common::new();
        let expected_common: Common = Common {
            name: None,
            manufacturer: None,
            serial_number: None,
            status: Some(device_status::Status::Maintenance),
        };
        let mut errors = Vec::new();
        common.fill("status = \"maintenance\"", &mut errors);
        assert_eq!(expected_common, common);
    }

    #[test]
    fn fill_fail_empty_string() {
        let mut common: Common = Common::new();
        let expected_common: Common = Common {
            name: None,
            manufacturer: None,
            serial_number: None,
            status: None,
        };
        let mut errors = Vec::new();
        common.fill("", &mut errors);
        assert_eq!(expected_common, common);
    }

    #[test]
    fn fill_fail() {
        let mut common: Common = Common::new();
        let expected_common: Common = Common {
            name: None,
            manufacturer: None,
            serial_number: None,
            status: None,
        };
        let mut errors = Vec::new();
        common.fill("flight_hours = 42.5", &mut errors);
        assert_eq!(expected_common, common);
    }

    #[test]
    fn fill_fail_2() {
        let mut common: Common = Common::new();
        let expected_common: Common = Common {
            name: None,
            manufacturer: None,
            serial_number: None,
            status: None,
        };
        let mut errors = Vec::new();
        common.fill("flight_hours =", &mut errors);
        assert_eq!(expected_common, common);
    }

    #[test]
    fn is_any_none_true() {
        let mut common: Common = Common::new();
        let expected_result = true;

        //=== all None ===

        assert_eq!(common.is_any_None(), expected_result);

        //=== single member NOT None ===
        common.name = Some(String::from("Is not None"));
        assert_eq!(common.is_any_None(), expected_result);
        common.name = None;
        common.manufacturer = Some(String::from("Is not None"));
        assert_eq!(common.is_any_None(), expected_result);

        common.manufacturer = None;
        common.serial_number = Some(String::from("Is not None"));
        assert_eq!(common.is_any_None(), expected_result);

        common.serial_number = None;
        common.status = Some(device_status::Status::Retired);
        assert_eq!(common.is_any_None(), expected_result);

        //=== Common.status is None only ===
        common.name = Some(String::from("Is not None"));
        common.manufacturer = Some(String::from("Is not None"));
        common.serial_number = Some(String::from("Is not None"));
        common.status = None;
        assert_eq!(common.is_any_None(), expected_result);
    }

    #[test]
    fn is_any_none_false() {
        let mut common: Common = Common::new();
        let expected_result = false;

        common.name = Some(String::from("Is not None"));
        common.manufacturer = Some(String::from("Is not None"));
        common.serial_number = Some(String::from("Is not None"));
        common.status = Some(device_status::Status::Available);
        assert_eq!(common.is_any_None(), expected_result);
    }
}
