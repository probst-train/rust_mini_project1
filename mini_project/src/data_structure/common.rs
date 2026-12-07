use crate::data_structure::device_status;

#[derive(Debug, PartialEq)]
pub struct Common {
    pub name: Option<String>,
    pub manufacturer: Option<String>,
    pub serial_number: Option<String>,
    pub status: Option<device_status::Status>,
}
