#[derive(Debug, PartialEq)]
pub struct Drone {
    pub model: String,
    pub battery_capacity_mah: u32,
    pub flight_hours: f64,
}
