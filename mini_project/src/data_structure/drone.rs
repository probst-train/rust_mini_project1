use crate::parser::parse;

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
        match input {
            input if input.contains("model") => self.model = parse::get_entry_data_str(input), //cut start of
            input if input.contains("battery_capacity_mah") => self.battery_capacity_mah = parse::get_entry_data_int(input),
            input if input.contains("flight_hours") => self.flight_hours = parse::get_entry_data_float(input),
            _ => (),
        }
    }
    // a check valid (all fields?)
}