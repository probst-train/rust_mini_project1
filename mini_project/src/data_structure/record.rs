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

impl Record {
    pub fn new() -> Self {
        Record {
            id: None,
            common: None,
            device: None,
        }
    }

    pub fn is_any_None(&self) -> bool {
        if self.id.is_none() {
            return true;
        }

        match self.common {
            Some(ref c) => {
                if c.is_any_None() {
                    return true;
                }
            }
            None => {
                return true;
            }
        }

        match self.device {
            None => return true,
            Some(DeviceType::Drone(ref drone)) => {
                if drone.is_any_None() {
                    return true;
                }
            }
            Some(DeviceType::Rover(ref rover)) => {
                if rover.is_any_None() {
                    return true;
                }
            }
        }

        false
    }
}

//################
//### UNITTEST ###
//################
//cmd: cargo test data_structure::record::tests -- --nocapture

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_structure::device_status;

    #[test]
    fn create_empty_record() {
        let record = Record::new();
        let expected_result = Record {
            id: None,
            common: None,
            device: None,
        };
        assert_eq!(record, expected_result);
    }

    #[test]
    fn is_any_none_true() {
        let mut record = Record::new();
        let expected_result = true;

        //=== all None ===
        assert_eq!(record.is_any_None(), expected_result);

        //=== single member is None ===
        record.id = None;
        record.common = Some(Common {
            name: Some(String::from("Is Not None")),
            manufacturer: Some(String::from("Is Not None")),
            serial_number: Some(String::from("Is Not None")),
            status: Some(device_status::Status::Available),
        });
        record.device = Some(DeviceType::Drone(drone::Drone {
            model: Some(String::from("Is Not None")),
            battery_capacity_mah: Some(123u32),
            flight_hours: Some(123.45f64),
        }));
        assert_eq!(record.is_any_None(), expected_result);

        record.device = Some(DeviceType::Rover(rover::Rover {
            drive_type: Some(String::from("Is Not None")),
            mileage_km: Some(123u32),
            operating_hours: Some(123u32),
        }));
        assert_eq!(record.is_any_None(), expected_result);

        record.id = Some(String::from("Is not none"));
        record.common = None;
        assert_eq!(record.is_any_None(), expected_result);

        record.common = Some(Common {
            name: Some(String::from("Is Not None")),
            manufacturer: Some(String::from("Is Not None")),
            serial_number: None,
            status: Some(device_status::Status::Available),
        });
        assert_eq!(record.is_any_None(), expected_result);

        record.common = Some(Common {
            name: Some(String::from("Is Not None")),
            manufacturer: Some(String::from("Is Not None")),
            serial_number: Some(String::from("Is Not None")),
            status: Some(device_status::Status::Available),
        });
        record.device = None;
        assert_eq!(record.is_any_None(), expected_result);

        record.device = Some(DeviceType::Drone(drone::Drone {
            model: Some(String::from("Is Not None")),
            battery_capacity_mah: None,
            flight_hours: Some(123.45f64),
        }));
        assert_eq!(record.is_any_None(), expected_result);

        record.device = Some(DeviceType::Rover(rover::Rover {
            drive_type: Some(String::from("Is Not None")),
            mileage_km: None,
            operating_hours: Some(123u32),
        }));
        assert_eq!(record.is_any_None(), expected_result);
    }

    #[test]
    fn is_any_none_false() {
        let mut record = Record::new();
        let expected_result: bool = false;

        record.id = Some(String::from("Is not none"));
        record.common = Some(Common {
            name: Some(String::from("Is Not None")),
            manufacturer: Some(String::from("Is Not None")),
            serial_number: Some(String::from("Is Not None")),
            status: Some(device_status::Status::Available),
        });
        record.device = Some(DeviceType::Drone(drone::Drone {
            model: Some(String::from("Is Not None")),
            battery_capacity_mah: Some(123u32),
            flight_hours: Some(123.45f64),
        }));
        assert_eq!(record.is_any_None(), expected_result);

        record.device = Some(DeviceType::Rover(rover::Rover {
            drive_type: Some(String::from("Is Not None")),
            mileage_km: Some(123u32),
            operating_hours: Some(123u32),
        }));
        assert_eq!(record.is_any_None(), expected_result);
    }
}
