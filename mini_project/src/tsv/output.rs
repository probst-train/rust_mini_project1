//##############
//### IMPORT ###
//##############
use crate::data_structure::{device_status, record};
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
        let id = &record.id;
        let device_type: String;
        let name = &record.common.name;
        let manufactorer = &record.common.manufacturer;
        let serial_number = &record.common.serial_number;
        let status = device_status::as_string(&record.common.status);
        let mut model = String::from("");
        let mut battery_capacity_mah = String::from("");
        let mut flight_hours = String::from("");
        let mut drive_type = String::from("");
        let mut mileage_km = String::from("");
        let mut operating_hours = String::from("");

        match &record.device {
            record::DeviceType::Drone(drone) => {
                device_type = String::from("Drone");
                model = drone.model.clone();
                battery_capacity_mah = drone.battery_capacity_mah.to_string();
                flight_hours = drone.flight_hours.to_string();
            }
            record::DeviceType::Rover(rover) => {
                device_type = String::from("Rover");
                drive_type = rover.drive_type.clone();
                mileage_km = rover.mileage_km.to_string();
                operating_hours = rover.operating_hours.to_string();
            }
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

        let expected_output = String::from("id	type	name	manufacturer	serial_number	status	model	battery_capacity_mah	flight_hours	drive_type	mileage_km	operating_hours
dr-001	Drone	Northwind	FERROS Demo	D-1001	available	Surveyor	6000	42.5			
rv-001	Rover	Pebble	FERROS Demo	G-2001	maintenance				tracks	128	64");

        let mut buffer = Vec::new();
        assert_matches!(get_records_list_as_buffer(&test_vec, &mut buffer), Ok(()));
        assert_ne!(String::from_utf8(buffer).unwrap(), expected_output);
    }
}
