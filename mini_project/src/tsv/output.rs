//##############
//### IMPORT ###
//##############
use crate::data_structure::record;
use std::io::{self, Write};

//######################
//### IMPLEMENTATION ###
//######################
pub fn get_records_list_as_buffer(
    records: &Vec<record::Record>,
    std_out_writer: &mut impl Write,
) -> io::Result<()> {
    let tsv_header = String::from(
        "id\ttype\tname\tmanufacturer\tserial_number\tstatus\tmodel\tbattery_capacity_mah\tflight_hours\tdrive_type\tmileage_km\toperating_hours",
    );
    writeln!(std_out_writer, "{tsv_header}")?;

    for record in records {
        // let id = &record.id.clone().unwrap_or(String::from(""));
        let id = &record.id.as_deref().unwrap_or("");
        let mut device_type = "";
        let name = record
            .common
            .as_ref()
            .and_then(|common| common.name.as_deref())
            .unwrap_or("");
        let manufactorer = record
            .common
            .as_ref()
            .and_then(|common| common.manufacturer.as_deref())
            .unwrap_or("");
        let serial_number = record
            .common
            .as_ref()
            .and_then(|common| common.serial_number.as_deref())
            .unwrap_or("");
        let status = record
            .common
            .as_ref()
            .and_then(|common| common.status.as_ref())
            .map_or("", |v| v.as_string());
        let mut model = "";
        let mut battery_capacity_mah = String::from("");
        let mut flight_hours = String::from("");
        let mut drive_type = "";
        let mut mileage_km = String::from("");
        let mut operating_hours = String::from("");

        match &record.device {
            Some(record::DeviceType::Drone(drone)) => {
                device_type = "Drone";
                model = drone.model.as_ref().map_or("", |v| v);
                battery_capacity_mah = drone
                    .battery_capacity_mah
                    .as_ref()
                    .map_or(String::from(""), |v| v.to_string());
                flight_hours = drone
                    .flight_hours
                    .as_ref()
                    .map_or(String::from(""), |v| v.to_string());
            }
            Some(record::DeviceType::Rover(rover)) => {
                device_type = "Rover";
                drive_type = rover.drive_type.as_ref().map_or("", |v| v);
                mileage_km = rover
                    .mileage_km
                    .as_ref()
                    .map_or(String::from(""), |v| v.to_string());
                operating_hours = rover
                    .operating_hours
                    .as_ref()
                    .map_or(String::from(""), |v| v.to_string());
            }
            None => {}
        }

        writeln!(
            std_out_writer,
            "{id}\t{device_type}\t{name}\t{manufactorer}\t{serial_number}\t{status}\t{model}\t{battery_capacity_mah}\t{flight_hours}\t{drive_type}\t{mileage_km}\t{operating_hours}"
        )?;
    }

    Ok(())
}

//################
//### UNITTEST ###
//################
//cmd: cargo test tsv::output::tests -- --nocapture
#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;
    use crate::data_structure::{common, drone, rover};

    #[test]
    fn buffer_passed() {
        let test_vec = vec![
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

        let expected_output = String::from("id	type	name	manufacturer	serial_number	status	model	battery_capacity_mah	flight_hours	drive_type	mileage_km	operating_hours
dr-001	Drone	Northwind	FERROS Demo	D-1001	available	Surveyor	6000	42.5			
rv-001	Rover	Pebble	FERROS Demo	G-2001	maintenance				tracks	128	64
");

        let mut buffer = Vec::new();
        assert_matches!(get_records_list_as_buffer(&test_vec, &mut buffer), Ok(()));
        assert_eq!(String::from_utf8(buffer).unwrap(), expected_output);
    }

    #[test]
    fn buffer_failed() {
        let test_vec = vec![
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

        let expected_output = String::from("id	type	name	manufacturer	serial_number	status	model	battery_capacity_mah	flight_hours	drive_type	mileage_km	operating_hours
dr-001	Drone	Northwind	FERROS Demo	D-1001	available	Surveyor	6000	42.5			
rv-001	Rover	Pebble	FERROS Demo	G-2001	maintenance				tracks	128	64");

        let mut buffer = Vec::new();
        assert_matches!(get_records_list_as_buffer(&test_vec, &mut buffer), Ok(()));
        assert_ne!(String::from_utf8(buffer).unwrap(), expected_output);
    }

    #[test]
    fn buffer_none_option_values_passed() {
        let test_vec = vec![
            record::Record {
                id: None,
                common: None,
                device: None,
            },
            record::Record {
                id: Some(String::from("rv-001")),
                common: Some(common::Common {
                    name: None,
                    manufacturer: None,
                    serial_number: None,
                    status: None,
                }),
                device: Some(record::DeviceType::Rover(rover::Rover {
                    drive_type: None,
                    mileage_km: None,
                    operating_hours: None,
                })),
            },
        ];

        let expected_output = String::from("id	type	name	manufacturer	serial_number	status	model	battery_capacity_mah	flight_hours	drive_type	mileage_km	operating_hours
											
rv-001	Rover										");

        let mut buffer = Vec::new();
        assert_matches!(get_records_list_as_buffer(&test_vec, &mut buffer), Ok(()));
        assert_ne!(String::from_utf8(buffer).unwrap(), expected_output);
    }
}
