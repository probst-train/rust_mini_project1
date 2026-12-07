//use regex::Regex; Allowed to use regex? It's not standard
#[derive(Debug, PartialEq)]
pub enum Status {
    Available = 1,
    Maintenance = 2,
    Retired = 3,
}

impl Status{
    fn new(input: &str) -> Option<Self> {
        println!("Status::new, printing: {input}");
        match input {
            input if input.contains("available") => Some(Status::Available),
            input if input.contains("maintenance") => Some(Status::Maintenance),
            input if input.contains("retired") => Some(Status::Retired),
            _ => None
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum DeviceType {
    Drone(Drone),
    Rover(Rover),
}

#[derive(Debug, PartialEq)]
pub struct Record {
    pub id: String,
    pub common: Common,
    pub device: DeviceType,
}

#[derive(Debug, PartialEq)]
pub struct Common { //Reihenfolge der Einträge relevant?
    name: Option<String>,
    manufacturer: Option<String>,
    serial_number: Option<String>,
    status: Option<Status>,
}

fn get_entry_data_int(line: &str) -> Option<u32> {
    println!("trying to parse line to number: {}", line);
    let it = line.split('=');
    let last = it.last()?; // throw error, no = found

    let number = last.trim().parse::<u32>();
    match number {
        Ok(v) => return Some(v),
        Err(e) => {
            eprint!("Received Error while parsing number: {e}");
            return None
        }
    }
}

fn get_entry_data_str(line: &str) -> Option<String> {
    let it = line.split('=');
    let last = it.last()?; // throw error, no = found

    //check for number

    //check for string
    let mut it_data= last.split('"');
    let first = it_data.next();
    let second = it_data.next();
    //remove extra whitespaces and "-Symbols
        //string cleanup funktion?
    match second {
        Some(d) => return Some(d.to_string()),
        None => None
    }
}

impl Common { 
    fn new() -> Self {
        Common {
            name: None,
            manufacturer: None,
            serial_number: None,
            status: None
        }
    }
    fn fill(&mut self, input: &str) {
        match input {
            input if input.contains("name") => self.name = get_entry_data_str(input), //cut start of
            input if input.contains("manufacturer") => self.manufacturer = get_entry_data_str(input),
            input if input.contains("serial_number") => self.serial_number = get_entry_data_str(input),
            input if input.contains("status") => self.status = Status::new(&get_entry_data_str(input).unwrap()),
            _ => (),
        }
    }
    // a check valid (all fields?)
}

#[derive(Debug, PartialEq)]
pub struct Drone {
    model: Option<String>,
    battery_capacity_mah: Option<u32>,
    flight_hours: Option<u32>, //There is a record with a wrong name flight_hour instead flight_hours
}

impl Drone { 
    fn new() -> Self {
        Drone {
            model: None,
            battery_capacity_mah: None,
            flight_hours: None,
        }
    }
    fn fill(&mut self, input: &str) {
        match input {
            input if input.contains("model") => self.model = get_entry_data_str(input), //cut start of
            input if input.contains("battery_capacity_mah") => self.battery_capacity_mah = get_entry_data_int(input),
            input if input.contains("flight_hours") => self.flight_hours = get_entry_data_int(input),
            _ => (),
        }
    }
    // a check valid (all fields?)
}

#[derive(Debug, PartialEq)]
pub struct Rover {
     drive_type: Option<String>,
     mileage_km: Option<u32>,
     operating_hours: Option<u32>,
 }

 impl Rover { 
    fn new() -> Self {
        Rover {
            drive_type: None,
            mileage_km: None,
            operating_hours: None,
        }
    }
    fn fill(&mut self, input: &str) {
        match input {
            input if input.contains("drive_type") => self.drive_type = get_entry_data_str(input),
            input if input.contains("mileage_km") => self.mileage_km = get_entry_data_int(input),
            input if input.contains("operating_hours") => self.operating_hours = get_entry_data_int(input),
            _ => (),
        }
    }
    // a check valid (all fields?)
}

pub fn extract_records(record: &str) -> Result<Record, String> {
    let mut common_flag: bool = false;
    let mut drone_flag: bool = false;
    let mut rover_flag: bool = false;

    let mut common: Common = Common::new();
    let mut drone: Drone = Drone::new();
    let mut rover: Rover = Rover::new();
    let mut device_id: String = "".to_string();

    for each in record.split("\n") {
        println!("line: {:#?}", each);   
        if each.contains("BEGIN DEVICE") { //DEVICE has to be opional?
            //Begin Flag? Kann bei End device gechekt werden, wolls schon true, alle Daten resetten und Fehler werfen
            // check for END flag as well? Split into records list? 
                // go over list for parsing
            device_id = each.to_string().split_off(12);
            device_id = get_entry_data_str(&device_id).unwrap();
            println!("device_id = {:#?}", device_id);
        } else if each.contains("COMMON") { //use regex match here, only allow for additional whitespaces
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
                println!("The splitted line is {:#?}",each);
                common.fill(each);
                //here call something like expected struct.fill
                //impl a fill for every struct
                //in fill, do a regex match do expected parameters
                //everything else, return error and abort the entire Record
            } 
            else if drone_flag {
                drone.fill(each);
            } 
            else if rover_flag {
                rover.fill(each);
            }
        }
    }
    println!("{:#?}", common);
    println!("{:#?}", rover);
    println!("{:#?}", drone);
    
    let device: DeviceType;

    if rover_flag {
        device = DeviceType::Rover(rover);
    } else if drone_flag {
        device = DeviceType::Drone(drone);
    } else {
        return Err("did not find Drone or Rover, abort parsing".to_string());
    }
    let record: Record = Record { id: device_id, common, device };
    println!("parsed record is: {:?}", record);
    return Ok(record);

}

#[test]
fn working_record_drone() {
    assert_eq!(extract_records(r#"BEGIN DEVICE "dr-001"
  COMMON
    name = "Northwind"
    manufacturer = "FERROS Demo"
    serial_number = "D-1001"
    status = "available"
  DRONE
    model = "Surveyor"
    battery_capacity_mah = 6000
    flight_hours = 42.5
END DEVICE"#).unwrap(),
        Record { 
            id: "dr-001".to_string(), 
            common: Common { 
                name: Some("Northwind".to_string()), 
                manufacturer: Some("FERROS Demo".to_string()), 
                serial_number: Some("D-1001".to_string()), 
                status: Some(Status::Available) },
            device: DeviceType::Drone(
                Drone { 
                    model: Some("Surveyor".to_string()), 
                    battery_capacity_mah: Some(6000), 
                    flight_hours: None }) 
        });
}

#[test]
fn working_record_rover() {
    assert_eq!(extract_records(r#"BEGIN DEVICE "rv-001"
  COMMON
    name = "Pebble"
    manufacturer = "FERROS Demo"
    serial_number = "G-2001"
    status = "maintenance"
  ROVER
    drive_type = "tracks"
    mileage_km = 128
    operating_hours = 64
END DEVICE"#).unwrap(),
    Record { 
        id: "rv-001".to_string(), 
        common: Common { 
            name: Some("Pebble".to_string()), 
            manufacturer: Some("FERROS Demo".to_string()), 
            serial_number: Some("G-2001".to_string()), 
            status: Some(Status::Maintenance) }, 
        device: DeviceType::Rover(
            Rover { 
                drive_type: Some("tracks".to_string()), 
                mileage_km: Some(128), 
                operating_hours: Some(64) }) }
);
}

