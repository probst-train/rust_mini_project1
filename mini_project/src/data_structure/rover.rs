use crate::parser::parse;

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
    pub fn fill(&mut self, input: &str) {
        match input {
            input if input.contains("drive_type") => self.drive_type = parse::get_entry_data_str(input),
            input if input.contains("mileage_km") => self.mileage_km = parse::get_entry_data_int(input),
            input if input.contains("operating_hours") => self.operating_hours = parse::get_entry_data_int(input),
            _ => (),
        }
    }
    // a check valid (all fields?)
}