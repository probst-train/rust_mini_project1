use crate::data_structure::device_status;

pub struct Common {
    name: String,
    manufacturer: String,
    serial_number: String,
    status: device_status::Status,
}