use crate::data_structure::{drone::Drone, common::Common, rover::Rover};
pub struct Record {
    id: String,
    common: Common,
    rover: Rover,
    drone: Drone,
}