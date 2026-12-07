//crates
mod data_structure;
mod file_explorer;
mod my_error;
mod parser;
mod tsv;

//import for use
use std::{
    error::Error,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};
// use std::path::PathBuf; usefull for .join() paths
use file_explorer::file_explorer::*;

use crate::my_error::error_handling;

fn main() -> ExitCode {
    // For collecting errors at runtime. Errors only known at runtime, not compile time -> dyn AND errors can be of different type and size -> Box
    let mut errors: Vec<Box<dyn Error>> = Vec::new();

    let folder = match get_folder_from_parameter() {
        Ok(folder) => folder,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };

    let mut paths: Vec<String> = Vec::new();
    let res = visit_folder(Path::new(&folder), &mut paths);

    println!("Files are: {:#?}", res);

    match res {
        Ok(value) => {
            for file in value {
                if let Err(err) = check_files(&file) {
                    eprintln!("Skipping {file}: {err}");
                }
            }
        }
        Err(e) => {
            eprintln!("There was an issue with the folder {folder} , {}", e)
        }
    }

    /*ToDo - Eduardo - Completed
    - Read path from cli arguments
    - Handle Error Cases
    */

    /* ToDo - Eduardo
    - Read folder directory recursively
    - Handle Error Cases
    - Check for Correct files .crab files)
    */

    /* ToDo - Eduardo
    - Read .crab files
    - Handle Error Cases
    - Check for Validiy (Starts with CRAB 1 and end with END EXPORT))
    - Check for non-utf8 chars (Makes file invalid)
    */

    /* ToDo - Hendrik
    - Extract a valid file
    - Parse its values
    - Return a list of records(devices)
    */

    /* ToDo - Markus
    - Create a TSV file from list of records
    - Save TSV file to system
    */
    // dummy Record can be deleted after full implementation
    let mut dummy_records = vec![
        data_structure::record::Record {
            id: String::from("dr-001"),
            common: data_structure::common::Common {
                name: String::from("Northwind"),
                manufacturer: String::from("FERROS Demo"),
                serial_number: String::from("D-1001"),
                status: data_structure::device_status::Status::Available,
            },
            device: data_structure::record::DeviceType::Drone(data_structure::drone::Drone {
                model: String::from("Surveyor"),
                battery_capacity_mah: 6000,
                flight_hours: 42.5,
            }),
        },
        data_structure::record::Record {
            id: String::from("rv-001"),
            common: data_structure::common::Common {
                name: String::from("Pebble"),
                manufacturer: String::from("FERROS Demo"),
                serial_number: String::from("G-2001"),
                status: crate::data_structure::device_status::Status::Maintenance,
            },
            device: data_structure::record::DeviceType::Rover(data_structure::rover::Rover {
                drive_type: String::from("tracks"),
                mileage_km: 128,
                operating_hours: 64,
            }),
        },
        data_structure::record::Record {
            id: String::from("dr-001"),
            common: data_structure::common::Common {
                name: String::from("Northwind"),
                manufacturer: String::from("FERROS Demo"),
                serial_number: String::from("D-1001"),
                status: crate::data_structure::device_status::Status::Available,
            },
            device: data_structure::record::DeviceType::Drone(data_structure::drone::Drone {
                model: String::from("Surveyor"),
                battery_capacity_mah: 6000,
                flight_hours: 42.5,
            }),
        },
    ];

    //keep functions for std:out
    tsv::validate::remove_duplicates_by_id(&mut dummy_records);

    let mut tsv_output_buffer: Vec<u8> = Vec::new();
    match tsv::output::get_records_list_as_buffer(&dummy_records, &mut tsv_output_buffer) {
        Ok(_) => {
            println!("=== TSV RECORDS OUTPUT ===");
            match io::stdout().write_all(&tsv_output_buffer) {
                Ok(_) => {}
                Err(e) => {
                    errors.push(Box::new(e));
                }
            }
        }
        Err(e) => errors.push(Box::new(e)),
    }

    /* ToDo - Markus
    - Read error list and return value in main function
    */
    // dummy erros can be deleted after full implementation
    errors.push(Box::new(std::io::Error::from(
        std::io::ErrorKind::AlreadyExists,
    )));
    errors.push(Box::new(std::io::Error::from(std::io::ErrorKind::NotFound)));

    if !errors.is_empty() {
        let mut err_output_buffer: Vec<u8> = Vec::new();
        match error_handling::output_errors_to_std_err(&errors, &mut err_output_buffer) {
            Ok(_) => {
                eprintln!("=== Errors OUTPUT ===");
                match io::stderr().write_all(&err_output_buffer) {
                    Ok(_) => {}
                    Err(e) => {
                        eprintln!("Printing error list failed.\n{e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            Err(e) => {
                eprintln!("Printing error list failed.\n{e}");
                return ExitCode::FAILURE;
            }
        }
    }

    /* ToDo -
    - Clean the main function by using libraries
    -
     */

    /* General ToDo - All
    - Create Unit Test
    - Files shorter than 500 lines
    - Write documentation
    */

    ExitCode::SUCCESS
}
