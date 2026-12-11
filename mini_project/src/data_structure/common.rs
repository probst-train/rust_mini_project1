use crate::data_structure::device_status;
use crate::parser::parse_helpers;
use crate::parser::parse_helpers2;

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
    //refatctor fill function to return Err
    //Return Empty Ok() in case of success, otherwise Err()
    pub fn fill(&mut self, input: &str) {
        let field_name: String = parse_helpers2::get_field_name(input);
        match input {
            //search for = and make exact match instead of contains
            input if field_name.eq("name") => self.name = parse_helpers::get_entry_data_str(input),
            input if field_name.eq("manufacturer") => {
                self.manufacturer = parse_helpers::get_entry_data_str(input)
            }
            input if field_name.eq("serial_number") => {
                self.serial_number = parse_helpers::get_entry_data_str(input)
            }
            input if field_name.eq("status") => {
                self.status =
                    device_status::Status::from_string(&parse_helpers::get_entry_data_str(input).unwrap())
            }
            _ => (),
        }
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
        common.fill("    name = \"Pebble\"");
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
        common.fill("manufacturer = \"FERROS Demo\"");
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
        common.fill("serial_number = \"G-2001\"");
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
        common.fill("status = \"maintenance\"");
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
        common.fill("");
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
        common.fill("flight_hours = 42.5");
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
        common.fill("flight_hours =");
        assert_eq!(expected_common, common);
    }
}
