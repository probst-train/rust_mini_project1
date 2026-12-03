// pub enum status {
//     Available = 1,
//     Maintenance = 2,
//     Retired = 3,
// }

// pub struct Record {
//     id: String,
//     common: Common,
//     rover: Rover,
//     drone: Drone,
// }

// pub struct Common {
//     name: String,
//     manufacturer: String,
//     serial_number: String,
//     status: status,
// }

// pub struct Drone {
//     model: String,
//     battery_capacity_mah: u32,
//     flight_hours: u32, //There is a record with a wrong name flight_hour instead flight_hours
// }

// pub struct Rover {
//     drive_type: String,
//     mileage_km: u32,
//     operating_hours: u32,
// }

pub fn extract_records(record: &str) {
    let mut common_flag: bool = false;
    let mut drone_flag: bool = false;
    let mut rover_flag: bool = false;
    //let mut record_device: Record;

    for each in record.split("\n") {
        //cleaprintln!("line: {:#?}", each);
        if each.contains("BEGIN DEVICE") {
            let _device_id = each.to_string().split_off(12);
            //println!("device_id = {:#?}", device_id);
        } else if each.contains("COMMON") {
            common_flag = true;
        } else if each.contains("DRONE") {
            drone_flag = true;
        } else if each.contains("ROVER") {
            rover_flag = true;
        } else {
            if common_flag {
                //println!("The splitted line is {:#?}",each.split("="));
            } else if drone_flag {
            } else if rover_flag {
            }
        }
    }

    // println!("the record is contained here with the following data: {:#?}",record.split("\n"));
}
