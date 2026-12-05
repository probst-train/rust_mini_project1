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
                id: String::from("dr-001"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
            record::Record {
                id: String::from("rv-001"),
                common: common::Common {
                    name: String::from("Pebble"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("G-2001"),
                    status: crate::data_structure::device_status::Status::Maintenance,
                },
                device: record::DeviceType::Rover(rover::Rover {
                    drive_type: String::from("tracks"),
                    mileage_km: 128,
                    operating_hours: 64,
                }),
            },
            record::Record {
                id: String::from("dr-001"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: crate::data_structure::device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
        ];

        let expected_output = vec![
            record::Record {
                id: String::from("dr-001"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: crate::data_structure::device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
            record::Record {
                id: String::from("rv-001"),
                common: common::Common {
                    name: String::from("Pebble"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("G-2001"),
                    status: crate::data_structure::device_status::Status::Maintenance,
                },
                device: record::DeviceType::Rover(rover::Rover {
                    drive_type: String::from("tracks"),
                    mileage_km: 128,
                    operating_hours: 64,
                }),
            },
        ];

        remove_duplicates_by_id(&mut test_vec);
        assert_eq!(test_vec, expected_output);
    }

    #[test]
    fn remove_duplicate_no_duplicate() {
        let mut test_vec = vec![
            record::Record {
                id: String::from("dr-001"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: crate::data_structure::device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
            record::Record {
                id: String::from("rv-001"),
                common: common::Common {
                    name: String::from("Pebble"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("G-2001"),
                    status: crate::data_structure::device_status::Status::Maintenance,
                },
                device: record::DeviceType::Rover(rover::Rover {
                    drive_type: String::from("tracks"),
                    mileage_km: 128,
                    operating_hours: 64,
                }),
            },
        ];

        let expected_output = vec![
            record::Record {
                id: String::from("dr-001"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: crate::data_structure::device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
            record::Record {
                id: String::from("rv-001"),
                common: common::Common {
                    name: String::from("Pebble"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("G-2001"),
                    status: crate::data_structure::device_status::Status::Maintenance,
                },
                device: record::DeviceType::Rover(rover::Rover {
                    drive_type: String::from("tracks"),
                    mileage_km: 128,
                    operating_hours: 64,
                }),
            },
        ];

        remove_duplicates_by_id(&mut test_vec);
        assert_eq!(test_vec, expected_output);
    }

    #[test]
    fn remove_duplicate_dublicates_same_content_different_id() {
        let mut test_vec = vec![
            record::Record {
                id: String::from("dr-001"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: crate::data_structure::device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
            record::Record {
                id: String::from("rv-001"),
                common: common::Common {
                    name: String::from("Pebble"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("G-2001"),
                    status: crate::data_structure::device_status::Status::Maintenance,
                },
                device: record::DeviceType::Rover(rover::Rover {
                    drive_type: String::from("tracks"),
                    mileage_km: 128,
                    operating_hours: 64,
                }),
            },
            record::Record {
                id: String::from("dr-002"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: crate::data_structure::device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
        ];

        let expected_output = vec![
            record::Record {
                id: String::from("dr-001"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: crate::data_structure::device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
            record::Record {
                id: String::from("dr-002"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: crate::data_structure::device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
            record::Record {
                id: String::from("rv-001"),
                common: common::Common {
                    name: String::from("Pebble"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("G-2001"),
                    status: crate::data_structure::device_status::Status::Maintenance,
                },
                device: record::DeviceType::Rover(rover::Rover {
                    drive_type: String::from("tracks"),
                    mileage_km: 128,
                    operating_hours: 64,
                }),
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
                id: String::from("dr-001"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: crate::data_structure::device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
            record::Record {
                id: String::from("rv-001"),
                common: common::Common {
                    name: String::from("Pebble"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("G-2001"),
                    status: crate::data_structure::device_status::Status::Maintenance,
                },
                device: record::DeviceType::Rover(rover::Rover {
                    drive_type: String::from("tracks"),
                    mileage_km: 128,
                    operating_hours: 64,
                }),
            },
            record::Record {
                id: String::from("rv-001"),
                common: common::Common {
                    name: String::from("Pebble"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("G-2001"),
                    status: crate::data_structure::device_status::Status::Maintenance,
                },
                device: record::DeviceType::Rover(rover::Rover {
                    drive_type: String::from("tracks"),
                    mileage_km: 128,
                    operating_hours: 64,
                }),
            },
            record::Record {
                id: String::from("dr-001"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: crate::data_structure::device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
        ];

        let expected_output = vec![
            record::Record {
                id: String::from("dr-001"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: crate::data_structure::device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
            record::Record {
                id: String::from("rv-001"),
                common: common::Common {
                    name: String::from("Pebble"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("G-2001"),
                    status: crate::data_structure::device_status::Status::Maintenance,
                },
                device: record::DeviceType::Rover(rover::Rover {
                    drive_type: String::from("tracks"),
                    mileage_km: 128,
                    operating_hours: 64,
                }),
            },
        ];

        remove_duplicates_by_id(&mut test_vec);
        assert_eq!(test_vec, expected_output);
    }

    #[test]
    fn remove_duplicate_three_duplicates_same_id() {
        let mut test_vec = vec![
            record::Record {
                id: String::from("dr-001"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: crate::data_structure::device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
            record::Record {
                id: String::from("rv-001"),
                common: common::Common {
                    name: String::from("Pebble"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("G-2001"),
                    status: crate::data_structure::device_status::Status::Maintenance,
                },
                device: record::DeviceType::Rover(rover::Rover {
                    drive_type: String::from("tracks"),
                    mileage_km: 128,
                    operating_hours: 64,
                }),
            },
            record::Record {
                id: String::from("dr-001"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: crate::data_structure::device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
            record::Record {
                id: String::from("dr-001"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: crate::data_structure::device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
        ];

        let expected_output = vec![
            record::Record {
                id: String::from("dr-001"),
                common: common::Common {
                    name: String::from("Northwind"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("D-1001"),
                    status: crate::data_structure::device_status::Status::Available,
                },
                device: record::DeviceType::Drone(drone::Drone {
                    model: String::from("Surveyor"),
                    battery_capacity_mah: 6000,
                    flight_hours: 42.5,
                }),
            },
            record::Record {
                id: String::from("rv-001"),
                common: common::Common {
                    name: String::from("Pebble"),
                    manufacturer: String::from("FERROS Demo"),
                    serial_number: String::from("G-2001"),
                    status: crate::data_structure::device_status::Status::Maintenance,
                },
                device: record::DeviceType::Rover(rover::Rover {
                    drive_type: String::from("tracks"),
                    mileage_km: 128,
                    operating_hours: 64,
                }),
            },
        ];

        remove_duplicates_by_id(&mut test_vec);
        assert_eq!(test_vec, expected_output);
    }
}
