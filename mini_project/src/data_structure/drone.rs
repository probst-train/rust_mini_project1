use crate::parser::parse_helpers;
use crate::parser::parse_helpers2;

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
    pub fn fill(&mut self, input: &str) {
        let field_name: String = parse_helpers2::get_field_name(input);
        match input {
            input if field_name.contains("model") => self.model = parse_helpers::get_entry_data_str(input), //cut start of
            input if field_name.contains("battery_capacity_mah") => {
                self.battery_capacity_mah = parse_helpers::get_entry_data_int(input)
            }
            input if field_name.contains("flight_hours") => {
                self.flight_hours = parse_helpers::get_entry_data_float(input)
            }
            _ => (),
        }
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
        drone.fill("    model = \"Surveyor\"");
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
        drone.fill("battery_capacity_mah = 6000");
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
        drone.fill("    flight_hours = 42.5");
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
        drone.fill("");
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
        drone.fill("mileage_km = 128");
        assert_eq!(expected_drone, drone);
    }
}
