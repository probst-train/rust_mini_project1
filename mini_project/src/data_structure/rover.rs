#[derive(Debug, PartialEq)]
pub struct Rover {
    pub drive_type: Option<String>,
    pub mileage_km: Option<u32>,
    pub operating_hours: Option<u32>,
}
