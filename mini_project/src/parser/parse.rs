use crate::data_structure::{common, device_status, drone, record, rover};

use crate::parser::parse_helpers;

pub fn extract_records(
    record: &str,
    errors: &mut Vec<Box<dyn std::error::Error>>,
) -> Result<record::Record, String> {
    let mut common_flag: bool = false;
    let mut drone_flag: bool = false;
    let mut rover_flag: bool = false;
    let mut current_section: &str = "";

    let mut common: common::Common = common::Common::new();
    let mut drone: drone::Drone = drone::Drone::new();
    let mut rover: rover::Rover = rover::Rover::new();
    let mut device_id: String = "".to_string();

    for each in record.split("\n") {
        //println!("line: {:#?}", each);
        if each.trim().starts_with(';') {
            //ignore comments
            continue;
        }

        if each.contains("BEGIN DEVICE") {
            device_id = each.to_string().split_off(12);
            device_id = parse_helpers::get_entry_data_str(&device_id).unwrap();
            //println!("device_id = {:#?}", device_id);
        } else if each.contains("COMMON") {
            //TODO  Section names cannot repeat within a record
            if common_flag {
                return Err("no repeating COMMON section allowed".to_string());
            }
            if drone_flag || rover_flag {
                return Err("COMMON flag has to come before Drone/Rover".to_string());
            }
            common_flag = true;
            current_section="COMMON";
        } else if each.contains("DRONE") {
            if drone_flag || rover_flag {
                return Err("no repeating DRONE/ROVER sections allowed".to_string());
            }
            drone_flag = true;
            current_section="DRONE";
        } else if each.contains("ROVER") {
            if drone_flag || rover_flag {
                return Err("no repeating DRONE/ROVER sections allowed".to_string());
            }
            rover_flag = true;
            current_section="ROVER";
        } else {
            match current_section {
                current_section if current_section.eq("COMMON") => {
                    common.fill(each);
                }

                current_section if current_section.eq("DRONE") => {
                    drone.fill(each, errors);
                }

                current_section if current_section.eq("ROVER") => {
                    rover.fill(each, errors);
                }
                &_ => continue //if something else, check for error
                
            }
            /*
            if common_flag {
                //println!("The splitted line is {:#?}",each);
                //make sure to only write in empty fields, do not override if multiple entries found
                //once fill returns Error, report it back, abort this record (return)
                common.fill(each);
            } else if drone_flag {
                drone.fill(each, errors);
            } else if rover_flag {
                rover.fill(each, errors);
            }*/
            //if something else, check for error
        }
    }
    /*
    println!("{:#?}", common);
    println!("{:#?}", rover);
    println!("{:#?}", drone);
    */

    let device: record::DeviceType;

    if rover_flag {
        device = record::DeviceType::Rover(rover);
    } else if drone_flag {
        device = record::DeviceType::Drone(drone);
    } else {
        return Err("did not find Drone or Rover, abort parsing".to_string());
    }
    let record: record::Record = record::Record {
        id: Some(device_id),
        common: Some(common),
        device: Some(device),
    };
    //println!("parsed record is: {:?}", record);
    return Ok(record);
}

//################
//### UNITTEST ###
//################
//cmd: cargo test parser::parse::tests -- --nocapture
#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_structure::{common, device_status, drone, rover};

    #[test]
    fn working_record_drone() {
        let mut errors = Vec::new();
        assert_eq!(
            extract_records(
                r#"BEGIN DEVICE "dr-001"
COMMON
    name = "Northwind"
    manufacturer = "FERROS Demo"
    serial_number = "D-1001"
    status = "available"
DRONE
    model = "Surveyor"
    battery_capacity_mah = 6000
    flight_hours = 42.5
END DEVICE"#,
                &mut errors
            )
            .unwrap(),
            record::Record {
                id: Some("dr-001".to_string()),
                common: Some(common::Common {
                    name: Some("Northwind".to_string()),
                    manufacturer: Some("FERROS Demo".to_string()),
                    serial_number: Some("D-1001".to_string()),
                    status: Some(device_status::Status::Available)
                }),
                device: Some(record::DeviceType::Drone(drone::Drone {
                    model: Some("Surveyor".to_string()),
                    battery_capacity_mah: Some(6000),
                    flight_hours: Some(42.5)
                }))
            }
        );
    }

    #[test]
    fn working_record_rover() {
        let mut errors = Vec::new();
        assert_eq!(
            extract_records(
                r#"BEGIN DEVICE "rv-001"
COMMON
    name = "Pebble"
    manufacturer = "FERROS Demo"
    serial_number = "G-2001"
    status = "maintenance"
ROVER
    drive_type = "tracks"
    mileage_km = 128
    operating_hours = 64
END DEVICE"#,
                &mut errors
            )
            .unwrap(),
            record::Record {
                id: Some("rv-001".to_string()),
                common: Some(common::Common {
                    name: Some("Pebble".to_string()),
                    manufacturer: Some("FERROS Demo".to_string()),
                    serial_number: Some("G-2001".to_string()),
                    status: Some(device_status::Status::Maintenance)
                }),
                device: Some(record::DeviceType::Rover(rover::Rover {
                    drive_type: Some("tracks".to_string()),
                    mileage_km: Some(128),
                    operating_hours: Some(64)
                }))
            }
        );
    }

    #[test]
    fn working_record_comment() {
        let mut errors = Vec::new();
        assert_eq!(
            extract_records(
                r#"BEGIN DEVICE "rv-001"
COMMON
    name = "Pebble"
    manufacturer = "FERROS Demo"
    ;manufacturer = "this is a comment"
    thisIsSomeOtherNonsense = "this is a comment"
    serial_number = "G-2001"
    status = "maintenance"
ROVER
    drive_type = "tracks"
    mileage_km = 128
    operating_hours = 64
END DEVICE"#,
                &mut errors
            )
            .unwrap(),
            record::Record {
                id: Some("rv-001".to_string()),
                common: Some(common::Common {
                    name: Some("Pebble".to_string()),
                    manufacturer: Some("FERROS Demo".to_string()),
                    serial_number: Some("G-2001".to_string()),
                    status: Some(device_status::Status::Maintenance)
                }),
                device: Some(record::DeviceType::Rover(rover::Rover {
                    drive_type: Some("tracks".to_string()),
                    mileage_km: Some(128),
                    operating_hours: Some(64)
                }))
            }
        );
    }

    #[test]
    fn broken_record_multiple_common_sections() {
        let mut errors = Vec::new();
        assert_eq!(
            extract_records(
                r#"BEGIN DEVICE "rv-001"
COMMON
    name = "Pebble"
    manufacturer = "FERROS "Demo""
    thisIsSomeOtherNonsense = "this is a comment"
    serial_number = "G-2001"
    status = "maintenance"
ROVER
    drive_type = "tracks"
    mileage_km = 128
    operating_hours = 64
COMMON
END DEVICE"#,
                &mut errors
            ), Err("no repeating COMMON section allowed".to_string())
        );
    }


}


