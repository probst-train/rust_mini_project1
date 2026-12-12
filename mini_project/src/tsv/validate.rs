use std::{error, io};

//##############
//### IMPORT ###
//##############
use crate::data_structure::record;

//######################
//### IMPLEMENTATION ###
//######################

//This function removes all elements of input parameter Vec<Record> if any
//Record.member inside is None.
//If invalid record was found and removed, the record will be part of errors.
pub fn remove_invalid_record_by_none_value(
    records: &mut Vec<record::Record>,
    errors: &mut Vec<Box<dyn error::Error>>,
) {
    records.retain(|record| {
        let invalid = record.is_any_None();
        if invalid {
            errors.push(Box::new(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Found none data for {:?}", record),
            )));
        }
        !invalid
    });
}

//This function removes a record if it has one or more duplicate inside for it
//It does not look for validity. Therefore you have to use other methods.
//If a duplicate is detected the detected record will be put to errors.
pub fn remove_duplicates_by_id(
    records: &mut Vec<record::Record>,
    errors: &mut Vec<Box<dyn error::Error>>,
) {
    records.sort_by(|a, b| a.id.cmp(&b.id));
    records.dedup_by(|a, b| {
        let is_duplicate = a.id == b.id;
        if is_duplicate {
            errors.push(Box::new(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("Data duplicate removed: {:?}", a),
            )));
        }
        is_duplicate
    });
}

//################
//### UNITTEST ###
//################
//cmd: cargo test tsv::validate::tests -- --nocapture
#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_structure::{common, device_status, drone, rover};

    fn assert_duplicate_errors(errors: &[Box<dyn error::Error>], expected_messages: &[String]) {
        assert_eq!(errors.len(), expected_messages.len());
        for (error, expected_message) in errors.iter().zip(expected_messages) {
            assert_eq!(
                error.downcast_ref::<io::Error>().map(io::Error::kind),
                Some(io::ErrorKind::AlreadyExists)
            );
            assert_eq!(format!("{error}"), *expected_message);
        }
    }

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

        let mut errors = Vec::new();
        remove_duplicates_by_id(&mut test_vec, &mut errors);
        assert_eq!(test_vec, expected_output);
        assert_duplicate_errors(
            &errors,
            &[format!("Data duplicate removed: {:?}", expected_output[0])],
        );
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

        let mut errors = Vec::new();
        remove_duplicates_by_id(&mut test_vec, &mut errors);
        assert_eq!(test_vec, expected_output);
        assert_duplicate_errors(&errors, &[]);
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

        let mut errors = Vec::new();
        remove_duplicates_by_id(&mut test_vec, &mut errors);
        // dbg!(&test_vec);
        // dbg!(&expected_output);
        assert_eq!(test_vec, expected_output);
        assert_duplicate_errors(&errors, &[]);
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

        let mut errors = Vec::new();
        remove_duplicates_by_id(&mut test_vec, &mut errors);
        assert_eq!(test_vec, expected_output);
        assert_duplicate_errors(
            &errors,
            &[
                format!("Data duplicate removed: {:?}", expected_output[0]),
                format!("Data duplicate removed: {:?}", expected_output[1]),
            ],
        );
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

        let mut errors = Vec::new();
        remove_duplicates_by_id(&mut test_vec, &mut errors);
        assert_eq!(test_vec, expected_output);
        assert_duplicate_errors(
            &errors,
            &[
                format!("Data duplicate removed: {:?}", expected_output[0]),
                format!("Data duplicate removed: {:?}", expected_output[0]),
            ],
        );
    }

    #[test]
    fn remove_invalid_record_by_none_value_removes_invalid_records_and_records_error() {
        let invalid_record = record::Record {
            id: Some(String::from("dr-002")),
            common: Some(common::Common {
                name: Some(String::from("Southwind")),
                manufacturer: Some(String::from("FERROS Demo")),
                serial_number: None,
                status: Some(device_status::Status::Available),
            }),
            device: Some(record::DeviceType::Drone(drone::Drone {
                model: Some(String::from("Surveyor")),
                battery_capacity_mah: Some(6000),
                flight_hours: Some(42.5),
            })),
        };
        let expected_error = format!("Found none data for {:?}", invalid_record);
        let mut records = vec![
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
            invalid_record,
        ];
        let expected_records = vec![record::Record {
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
        }];
        let mut errors: Vec<Box<dyn error::Error>> = Vec::new();

        remove_invalid_record_by_none_value(&mut records, &mut errors);

        assert_eq!(records, expected_records);
        assert_eq!(errors.len(), 1);
        assert_eq!(
            errors[0].downcast_ref::<io::Error>().map(io::Error::kind),
            Some(io::ErrorKind::InvalidData)
        );
        assert_eq!(format!("{}", errors[0]), expected_error);
    }

    #[test]
    fn remove_invalid_record_by_none_value_keeps_valid_records_without_errors() {
        let mut records = vec![record::Record {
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
        }];
        let expected_records = vec![record::Record {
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
        }];
        let mut errors: Vec<Box<dyn error::Error>> = Vec::new();

        remove_invalid_record_by_none_value(&mut records, &mut errors);

        assert_eq!(records, expected_records);
        assert!(errors.is_empty());
    }
}
