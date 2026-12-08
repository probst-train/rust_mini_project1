use crate::data_structure::device_status;
use crate::parser::parse::get_entry_data_str;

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
            status: None
        }
    }
    pub fn fill(&mut self, input: &str) {
        match input {
            input if input.contains("name") => self.name = get_entry_data_str(input), //cut start of
            input if input.contains("manufacturer") => self.manufacturer = get_entry_data_str(input),
            input if input.contains("serial_number") => self.serial_number = get_entry_data_str(input),
            input if input.contains("status") => self.status = device_status::Status::from_string(&get_entry_data_str(input).unwrap()),
            _ => (),
        }
    }
}