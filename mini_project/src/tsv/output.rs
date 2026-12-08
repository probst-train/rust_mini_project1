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
        let id = &record.id.clone().unwrap_or(String::from(""));
        let mut device_type = String::from("");
        let name = match &record.common {
            Some(x) => x.name.clone().unwrap_or(String::from("")),
            None => String::from(""),
        };
        let manufactorer = match &record.common {
            Some(x) => x.manufacturer.clone().unwrap_or(String::from("")),
            None => String::from(""),
        };
        let serial_number = match &record.common {
            Some(x) => x.serial_number.clone().unwrap_or(String::from("")),
            None => String::from(""),
        };
        let status = match &record.common {
            Some(x) => match x.status.clone() {
                Some(stat) => device_status::Status::as_string(&stat),
                None => String::from(""),
            },
            None => String::from(""),
        };
        let mut model = String::from("");
        let mut battery_capacity_mah = String::from("");
        let mut flight_hours = String::from("");
        let mut drive_type = String::from("");
        let mut mileage_km = String::from("");
        let mut operating_hours = String::from("");

        match &record.device {
            Some(record::DeviceType::Drone(drone)) => {
                device_type = String::from("Drone");
                model = match drone.model.clone() {
                    Some(x) => x,
                    None => String::from(""),
                };
                battery_capacity_mah = match drone.battery_capacity_mah {
                    Some(x) => x.to_string(),
                    None => String::from(""),
                };
                flight_hours = match drone.flight_hours {
                    Some(x) => x.to_string(),
                    None => String::from(""),
                };
            }
            Some(record::DeviceType::Rover(rover)) => {
                device_type = String::from("Rover");
                drive_type = match rover.drive_type.clone() {
                    Some(x) => x,
                    None => String::from(""),
                };
                mileage_km = match rover.mileage_km {
                    Some(x) => x.to_string(),
                    None => String::from(""),
                };
                operating_hours = match rover.operating_hours {
                    Some(x) => x.to_string(),
                    None => String::from(""),
                };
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
}
