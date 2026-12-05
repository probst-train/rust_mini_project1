use crate::data_structure::{drone, common::Common, rover};

pub enum device_type {
    Drone(drone::Drone),
    Rover(rover::Rover),
}
pub struct Record {
    id: String,
    common: Common,
    device: device_type,
}