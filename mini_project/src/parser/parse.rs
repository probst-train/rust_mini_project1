use std::ops::Add;

use crate::data_structure::{common, device_status, drone, record, rover};

//move to something like data_structure helpers? -> but the actual parsing is done here, so parsing helpers?
//lots of parsing special cases need to be handled here
//get_entry_data could be rafactored to share more code
pub fn get_entry_data_int(line: &str) -> Option<u32> {
    //println!("trying to parse line to number: {}", line);
    let it = line.split('=');
    let last = it.last()?; // throw error, no = found

    let number = last.trim().parse::<u32>();
    match number {
        Ok(v) => return Some(v),
        Err(e) => {
            eprint!("Received Error while parsing number: {e}");
            return None;
        }
    }
}

pub fn get_entry_data_float(line: &str) -> Option<f64> {
    //println!("trying to parse line to number: {}", line);
    let it = line.split('=');
    let last = it.last()?; // throw error, no = found

    let number = last.trim().parse::<f64>();
    match number {
        Ok(v) => return Some(v),
        Err(e) => {
            eprint!("Received Error while parsing number: {e}");
            return None;
        }
    }
}

pub fn get_entry_data_str(line: &str) -> Option<String> {
    let it = line.split('=');
    let last = it.last()?; // throw error, no = found

    //check for string
    //TODO check for number of " it should be 2
    let mut parts: Vec<&str> = last.split('"').collect();
    println!("parts is {:#?}", parts);
    //Expect at least 3 parts for two "
    if parts.len() < 3 {
        return None;
    }

    //Remove the first and the last part
    parts.pop();
    parts.remove(0);
    let mut value: String = "".to_string();

    //add the missing " back in
    for (i, part) in parts.iter().enumerate() {
        value.push_str(part);
        //stop one early
        if i == parts.len() - 1 {
            break;
        }
        value.push('"');
    }

    return Some(value);
}

pub fn get_field_name(line: &str) -> String {
    /* TODO
    Field names start with a-z and contain only a-z, 0-9, or underscores.
    Spaces and tabs around the equals sign are optional. Each field has
    exactly one value. */
    let mut it = line.split('=');
    let first = it.next();
    match first {
        Some(s) => return s.trim().to_string(),
        None => return "".to_string(),
    }
}

pub fn extract_records(record: &str) -> Result<record::Record, String> {
    let mut common_flag: bool = false;
    let mut drone_flag: bool = false;
    let mut rover_flag: bool = false;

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
            device_id = get_entry_data_str(&device_id).unwrap();
            //println!("device_id = {:#?}", device_id);
        } else if each.contains("COMMON") {
            //TODO  Section names cannot repeat within a record
            common_flag = true;
            drone_flag = false;
            rover_flag = false;
        } else if each.contains("DRONE") {
            drone_flag = true;
            common_flag = false;
            rover_flag = false;
        } else if each.contains("ROVER") {
            rover_flag = true;
            common_flag = false;
            drone_flag = false;
        } else {
            if common_flag {
                //println!("The splitted line is {:#?}",each);
                //make sure to only write in empty fields, do not override if multiple entries found
                //once fill returns Error, report it back, abort this record (return)
                common.fill(each);
            } else if drone_flag {
                drone.fill(each);
            } else if rover_flag {
                rover.fill(each);
            }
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
END DEVICE"#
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
END DEVICE"#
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
END DEVICE"#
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
    fn working_record_with_quote() {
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
END DEVICE"#
            )
            .unwrap(),
            record::Record {
                id: Some("rv-001".to_string()),
                common: Some(common::Common {
                    name: Some("Pebble".to_string()),
                    manufacturer: Some(r#"FERROS "Demo""#.to_string()),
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
}
