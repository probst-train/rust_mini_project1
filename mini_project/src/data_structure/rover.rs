use crate::parser::parse_helpers;

#[derive(Debug, PartialEq)]
pub struct Rover {
    pub drive_type: Option<String>,
    pub mileage_km: Option<u32>,
    pub operating_hours: Option<u32>,
}

impl Rover {
    pub fn new() -> Self {
        Rover {
            drive_type: None,
            mileage_km: None,
            operating_hours: None,
        }
    }

    pub fn fill(&mut self, input: &str, errors: &mut Vec<Box<dyn std::error::Error>>) {
        let field_name: String = parse_helpers::get_field_name(input, errors);
        match input {
            input if field_name.eq("drive_type") => 
                if self.drive_type == None { 
                    self.drive_type = match parse_helpers::get_entry_data_str(input) {
                        Ok(v) => Some(v),
                        Err(error) => {errors.push(Box::new(error)); None}
                    }
                } else {
                    errors.push(Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("Can not overwrite field_name: drive_type"),
                    )))
                },
            input if field_name.eq("mileage_km") => 
                if self.mileage_km == None { 
                    self.mileage_km = parse_helpers::get_entry_data_int(input, errors)
                } else {
                    errors.push(Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("Can not overwrite field_name: mileage_km"),
                    )))
                },
            input if field_name.eq("operating_hours") => 
                if self.operating_hours == None { 
                    self.operating_hours = parse_helpers::get_entry_data_int(input, errors)
                } else {
                    errors.push(Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("Can not overwrite field_name: operating_hours"),
                    )))
                },
            _ => (),
        }
    }

    //Return true if any member is None, else false
    pub fn is_any_None(&self) -> bool {
        self.drive_type.is_none() || self.mileage_km.is_none() || self.operating_hours.is_none()
    }
}

//################
//### UNITTEST ###
//################
//cmd: cargo test data_structure::rover::tests -- --nocapture
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_drive_type() {
        let mut rover: Rover = Rover::new();
        let expected_rover: Rover = Rover {
            drive_type: Some("tracks".to_string()),
            mileage_km: None,
            operating_hours: None,
        };
        let mut errors = Vec::new();
        rover.fill("drive_type = \"tracks\"", &mut errors);
        assert_eq!(expected_rover, rover);
    }

    #[test]
    fn fill_mileage() {
        let mut rover: Rover = Rover::new();
        let expected_rover: Rover = Rover {
            drive_type: None,
            mileage_km: Some(128),
            operating_hours: None,
        };
        let mut errors = Vec::new();
        rover.fill("mileage_km = 128", &mut errors);
        assert_eq!(expected_rover, rover);
    }

    #[test]
    fn fill_operating_hours() {
        let mut rover: Rover = Rover::new();
        let expected_rover: Rover = Rover {
            drive_type: None,
            mileage_km: None,
            operating_hours: Some(64),
        };
        let mut errors = Vec::new();
        rover.fill("     operating_hours = 64", &mut errors);
        assert_eq!(expected_rover, rover);
    }

    #[test]
    fn fill_fail_empty_string() {
        let mut rover: Rover = Rover::new();
        let expected_rover: Rover = Rover {
            drive_type: None,
            mileage_km: None,
            operating_hours: None,
        };
        let mut errors = Vec::new();
        rover.fill("", &mut errors);
        assert_eq!(expected_rover, rover);
    }

    #[test]
    fn fill_fail() {
        let mut rover: Rover = Rover::new();
        let expected_rover: Rover = Rover {
            drive_type: None,
            mileage_km: None,
            operating_hours: None,
        };
        let mut errors = Vec::new();
        rover.fill("flight_hours = 42.5", &mut errors);
        assert_eq!(expected_rover, rover);
    }

    #[test]
    fn is_any_none_true() {
        let mut rover = Rover::new();
        let expected_result = true;

        //=== all None ===
        assert_eq!(rover.is_any_None(), expected_result);

        //=== single member is NOT None ===
        rover.drive_type = Some(String::from("Is not None"));
        assert_eq!(rover.is_any_None(), expected_result);

        rover.drive_type = None;
        rover.mileage_km = Some(123u32);
        assert_eq!(rover.is_any_None(), expected_result);

        rover.mileage_km = None;
        rover.operating_hours = Some(123u32);
        assert_eq!(rover.is_any_None(), expected_result);

        //=== Rover.milage_km is None ===
        rover.drive_type = Some(String::from("Is not None"));
        assert_eq!(rover.is_any_None(), expected_result);
    }

    #[test]
    fn is_any_none_false() {
        let mut rover = Rover::new();
        let expected_result = false;

        rover.drive_type = Some(String::from("Is not None"));
        rover.mileage_km = Some(123u32);
        rover.operating_hours = Some(123u32);
        assert_eq!(rover.is_any_None(), expected_result);
    }
}
