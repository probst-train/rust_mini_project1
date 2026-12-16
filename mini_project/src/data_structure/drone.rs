use crate::parser::parse_helpers;

#[derive(Debug, PartialEq)]
pub struct Drone {
    pub model: Option<String>,
    pub battery_capacity_mah: Option<u32>,
    pub flight_hours: Option<f64>,
}

impl Drone {
    pub fn new() -> Self {
        Drone {
            model: None,
            battery_capacity_mah: None,
            flight_hours: None,
        }
    }
    pub fn fill(&mut self, input: &str, errors: &mut Vec<Box<dyn std::error::Error>>) {
        let field_name: String = parse_helpers::get_field_name(input, errors);
        match input {
            input if field_name.eq("model") => 
                if self.model == None { 
                    self.model = match parse_helpers::get_entry_data_str(input) {
                        Ok(v) => Some(v),
                        Err(error) => {errors.push(Box::new(error)); None}
                    }
                } else {
                    errors.push(Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("Can not overwrite field_name: model"),
                    )))
                },
            input if field_name.eq("battery_capacity_mah") => 
                if self.battery_capacity_mah == None { 
                    self.battery_capacity_mah = parse_helpers::get_entry_data_int(input, errors)
                } else {
                    errors.push(Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("Can not overwrite field_name: battery_capacity_mah"),
                    )))
                },
            input if field_name.eq("flight_hours") => 
                if self.flight_hours == None { 
                    self.flight_hours = parse_helpers::get_entry_data_float(input, errors)
                } else {
                    errors.push(Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("Can not overwrite field_name: flight_hours"),
                    )))
                },
            _ => (),
        }
    }

    //Return true if any member is None, else false
    pub fn is_any_None(&self) -> bool {
        self.model.is_none() || self.battery_capacity_mah.is_none() || self.flight_hours.is_none()
    }
}

//################
//### UNITTEST ###
//################
//cmd: cargo test data_structure::drone::tests -- --nocapture
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_model() {
        let mut drone: Drone = Drone::new();
        let expected_drone: Drone = Drone {
            model: Some("Surveyor".to_string()),
            battery_capacity_mah: None,
            flight_hours: None,
        };
        let mut errors = Vec::new();
        drone.fill("    model = \"Surveyor\"", &mut errors);
        assert_eq!(expected_drone, drone);
    }

    #[test]
    fn fill_battery() {
        let mut drone: Drone = Drone::new();
        let expected_drone: Drone = Drone {
            model: None,
            battery_capacity_mah: Some(6000),
            flight_hours: None,
        };
        let mut errors = Vec::new();
        drone.fill("battery_capacity_mah = 6000", &mut errors);
        assert_eq!(expected_drone, drone);
    }

    #[test]
    fn fill_flight_hours() {
        let mut drone: Drone = Drone::new();
        let expected_drone: Drone = Drone {
            model: None,
            battery_capacity_mah: None,
            flight_hours: Some(42.5),
        };
        let mut errors = Vec::new();
        drone.fill("    flight_hours = 42.5", &mut errors);
        assert_eq!(expected_drone, drone);
    }

    #[test]
    fn fill_fail_empty_string() {
        let mut drone: Drone = Drone::new();
        let expected_drone: Drone = Drone {
            model: None,
            battery_capacity_mah: None,
            flight_hours: None,
        };
        let mut errors = Vec::new();
        drone.fill("", &mut errors);
        assert_eq!(expected_drone, drone);
    }

    #[test]
    fn fill_fail() {
        let mut drone: Drone = Drone::new();
        let expected_drone: Drone = Drone {
            model: None,
            battery_capacity_mah: None,
            flight_hours: None,
        };
        let mut errors = Vec::new();
        drone.fill("mileage_km = 128", &mut errors);
        assert_eq!(expected_drone, drone);
    }

    #[test]
    fn is_any_none_true() {
        let mut drone = Drone::new();
        let expected_result = true;

        //=== all None ===
        assert_eq!(drone.is_any_None(), expected_result);

        //=== single member NOT None ===
        drone.model = Some(String::from("Is not None"));
        assert_eq!(drone.is_any_None(), expected_result);

        drone.model = None;
        drone.battery_capacity_mah = Some(123u32);
        assert_eq!(drone.is_any_None(), expected_result);

        drone.battery_capacity_mah = None;
        drone.flight_hours = Some(123.45f64);
        assert_eq!(drone.is_any_None(), expected_result);

        //=== Drone.model is NONE only===
        drone.battery_capacity_mah = Some(123u32);
        drone.flight_hours = Some(123.45f64);
        assert_eq!(drone.is_any_None(), expected_result);
    }

    #[test]
    fn is_any_none_false() {
        let mut drone = Drone::new();
        let expected_result = false;

        drone.model = Some(String::from("Is not None"));
        drone.battery_capacity_mah = Some(123u32);
        drone.flight_hours = Some(123.45f64);
        assert_eq!(drone.is_any_None(), expected_result);
    }
}
