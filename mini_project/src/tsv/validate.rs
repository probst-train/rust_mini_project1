//##############
//### IMPORT ###
//##############
use crate::data_structure::record;

//######################
//### IMPLEMENTATION ###
//######################
pub fn remove_duplicates_by_id(records: &mut Vec<record::Record>) {
    records.sort_by(|a, b| a.id.cmp(&b.id));
    records.dedup_by(|a, b| a.id == b.id);
}

//################
//### UNITTEST ###
//################
//cmd: cargo test tsv::validate::tests -- --nocapture
#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_structure::{common, device_status, drone, rover};

    #[test]
    fn remove_duplicate_duplicates_same_id() {
        let mut test_vec = vec![
            record::Record {
                id: Some(String::from("dr-001")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
            record::Record {
                id: Some(String::from("rv-001")),
                common: Some(common::Common {
                    name: Some(String::from("Pebble")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("G-2001")),
                    status: Some(crate::data_structure::device_status::Status::Maintenance),
                }),
                device: Some(record::DeviceType::Rover(rover::Rover {
                    drive_type: Some(String::from("tracks")),
                    mileage_km: Some(128),
                    operating_hours: Some(64),
                })),
            },
            record::Record {
                id: Some(String::from("dr-001")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(crate::data_structure::device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
        ];

        let expected_output = vec![
            record::Record {
                id: Some(String::from("dr-001")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(crate::data_structure::device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
            record::Record {
                id: Some(String::from("rv-001")),
                common: Some(common::Common {
                    name: Some(String::from("Pebble")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("G-2001")),
                    status: Some(crate::data_structure::device_status::Status::Maintenance),
                }),
                device: Some(record::DeviceType::Rover(rover::Rover {
                    drive_type: Some(String::from("tracks")),
                    mileage_km: Some(128),
                    operating_hours: Some(64),
                })),
            },
        ];

        remove_duplicates_by_id(&mut test_vec);
        assert_eq!(test_vec, expected_output);
    }

    #[test]
    fn remove_duplicate_no_duplicate() {
        let mut test_vec = vec![
            record::Record {
                id: Some(String::from("dr-001")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(crate::data_structure::device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
            record::Record {
                id: Some(String::from("rv-001")),
                common: Some(common::Common {
                    name: Some(String::from("Pebble")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("G-2001")),
                    status: Some(crate::data_structure::device_status::Status::Maintenance),
                }),
                device: Some(record::DeviceType::Rover(rover::Rover {
                    drive_type: Some(String::from("tracks")),
                    mileage_km: Some(128),
                    operating_hours: Some(64),
                })),
            },
        ];

        let expected_output = vec![
            record::Record {
                id: Some(String::from("dr-001")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(crate::data_structure::device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
            record::Record {
                id: Some(String::from("rv-001")),
                common: Some(common::Common {
                    name: Some(String::from("Pebble")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("G-2001")),
                    status: Some(crate::data_structure::device_status::Status::Maintenance),
                }),
                device: Some(record::DeviceType::Rover(rover::Rover {
                    drive_type: Some(String::from("tracks")),
                    mileage_km: Some(128),
                    operating_hours: Some(64),
                })),
            },
        ];

        remove_duplicates_by_id(&mut test_vec);
        assert_eq!(test_vec, expected_output);
    }

    #[test]
    fn remove_duplicate_dublicates_same_content_different_id() {
        let mut test_vec = vec![
            record::Record {
                id: Some(String::from("dr-001")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(crate::data_structure::device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
            record::Record {
                id: Some(String::from("rv-001")),
                common: Some(common::Common {
                    name: Some(String::from("Pebble")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("G-2001")),
                    status: Some(crate::data_structure::device_status::Status::Maintenance),
                }),
                device: Some(record::DeviceType::Rover(rover::Rover {
                    drive_type: Some(String::from("tracks")),
                    mileage_km: Some(128),
                    operating_hours: Some(64),
                })),
            },
            record::Record {
                id: Some(String::from("dr-002")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(crate::data_structure::device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
        ];

        let expected_output = vec![
            record::Record {
                id: Some(String::from("dr-001")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(crate::data_structure::device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
            record::Record {
                id: Some(String::from("dr-002")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(crate::data_structure::device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
            record::Record {
                id: Some(String::from("rv-001")),
                common: Some(common::Common {
                    name: Some(String::from("Pebble")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("G-2001")),
                    status: Some(crate::data_structure::device_status::Status::Maintenance),
                }),
                device: Some(record::DeviceType::Rover(rover::Rover {
                    drive_type: Some(String::from("tracks")),
                    mileage_km: Some(128),
                    operating_hours: Some(64),
                })),
            },
        ];

        remove_duplicates_by_id(&mut test_vec);
        // dbg!(&test_vec);
        // dbg!(&expected_output);
        assert_eq!(test_vec, expected_output);
    }

    #[test]
    fn remove_duplicate_two_duplicates_same_id() {
        let mut test_vec = vec![
            record::Record {
                id: Some(String::from("dr-001")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(crate::data_structure::device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
            record::Record {
                id: Some(String::from("rv-001")),
                common: Some(common::Common {
                    name: Some(String::from("Pebble")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("G-2001")),
                    status: Some(crate::data_structure::device_status::Status::Maintenance),
                }),
                device: Some(record::DeviceType::Rover(rover::Rover {
                    drive_type: Some(String::from("tracks")),
                    mileage_km: Some(128),
                    operating_hours: Some(64),
                })),
            },
            record::Record {
                id: Some(String::from("rv-001")),
                common: Some(common::Common {
                    name: Some(String::from("Pebble")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("G-2001")),
                    status: Some(crate::data_structure::device_status::Status::Maintenance),
                }),
                device: Some(record::DeviceType::Rover(rover::Rover {
                    drive_type: Some(String::from("tracks")),
                    mileage_km: Some(128),
                    operating_hours: Some(64),
                })),
            },
            record::Record {
                id: Some(String::from("dr-001")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(crate::data_structure::device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
        ];

        let expected_output = vec![
            record::Record {
                id: Some(String::from("dr-001")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(crate::data_structure::device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
            record::Record {
                id: Some(String::from("rv-001")),
                common: Some(common::Common {
                    name: Some(String::from("Pebble")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("G-2001")),
                    status: Some(crate::data_structure::device_status::Status::Maintenance),
                }),
                device: Some(record::DeviceType::Rover(rover::Rover {
                    drive_type: Some(String::from("tracks")),
                    mileage_km: Some(128),
                    operating_hours: Some(64),
                })),
            },
        ];

        remove_duplicates_by_id(&mut test_vec);
        assert_eq!(test_vec, expected_output);
    }

    #[test]
    fn remove_duplicate_three_duplicates_same_id() {
        let mut test_vec = vec![
            record::Record {
                id: Some(String::from("dr-001")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(crate::data_structure::device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
            record::Record {
                id: Some(String::from("rv-001")),
                common: Some(common::Common {
                    name: Some(String::from("Pebble")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("G-2001")),
                    status: Some(crate::data_structure::device_status::Status::Maintenance),
                }),
                device: Some(record::DeviceType::Rover(rover::Rover {
                    drive_type: Some(String::from("tracks")),
                    mileage_km: Some(128),
                    operating_hours: Some(64),
                })),
            },
            record::Record {
                id: Some(String::from("dr-001")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(crate::data_structure::device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
            record::Record {
                id: Some(String::from("dr-001")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(crate::data_structure::device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
        ];

        let expected_output = vec![
            record::Record {
                id: Some(String::from("dr-001")),
                common: Some(common::Common {
                    name: Some(String::from("Northwind")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("D-1001")),
                    status: Some(crate::data_structure::device_status::Status::Available),
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some(String::from("Surveyor")),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5),
                })),
            },
            record::Record {
                id: Some(String::from("rv-001")),
                common: Some(common::Common {
                    name: Some(String::from("Pebble")),
                    manufacturer: Some(String::from("FERROS Demo")),
                    serial_number: Some(String::from("G-2001")),
                    status: Some(crate::data_structure::device_status::Status::Maintenance),
                }),
                device: Some(record::DeviceType::Rover(rover::Rover {
                    drive_type: Some(String::from("tracks")),
                    mileage_km: Some(128),
                    operating_hours: Some(64),
                })),
            },
        ];

        remove_duplicates_by_id(&mut test_vec);
        assert_eq!(test_vec, expected_output);
    }
}
