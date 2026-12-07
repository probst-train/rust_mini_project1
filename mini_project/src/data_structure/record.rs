use crate::data_structure::{common::Common, drone, rover};

#[derive(Debug, PartialEq)]
pub enum DeviceType {
    Drone(drone::Drone),
    Rover(rover::Rover),
}

#[derive(Debug, PartialEq)]
pub struct Record {
    pub id: Option<String>,
    pub common: Option<Common>,
    pub device: Option<DeviceType>,
}
