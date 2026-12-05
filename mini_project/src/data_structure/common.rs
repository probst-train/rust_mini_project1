use crate::data_structure::device_status;

#[derive(Debug, PartialEq)]
pub struct Common {
    pub name: String,
    pub manufacturer: String,
    pub serial_number: String,
    pub status: device_status::Status,
}
