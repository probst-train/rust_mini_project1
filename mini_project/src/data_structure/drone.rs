#[derive(Debug, PartialEq)]
pub struct Drone {
    pub model: Option<String>,
    pub battery_capacity_mah: Option<u32>,
    pub flight_hours: Option<f64>,
}
