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

use crate::{data_structure::record, my_error::error_handling};

fn main() -> ExitCode {
    // For collecting errors at runtime. Errors only known at runtime, not compile time -> dyn AND errors can be of different type and size -> Box
    let mut errors: Vec<Box<dyn Error>> = Vec::new();

    /*ToDo - Eduardo - Completed
    - Read path from cli arguments
    - Handle Error Cases
    - In case of failure with the folder we push the error in errors vector.
    */
    let folder = match get_folder_from_parameter() {
        Ok(folder) => folder,
        Err(err) => {
            //eprintln!("{err}");
            errors.push(Box::new(err));
            return ExitCode::FAILURE;
        } // We can not return Success
    };

    /* ToDo - Eduardo
    - Read folder directory recursively
    - Handle Error Cases
    - Check for Correct files .crab files)
    - In case of file issues, error is pushed in errors vector.
    */
    let mut paths: Vec<String> = Vec::new(); // This is a tmp vector used to go through all the subfolders
    let res = visit_folder(Path::new(&folder), &mut paths, &mut errors);

    // println!("Files are: {:#?}", res);

    let mut records: Vec<record::Record> = Vec::new();

    /* ToDo - Eduardo
    - Read .crab files
    - Handle Error Cases
    - Check for Validiy (Starts with CRAB 1 and end with END EXPORT))
    - Check for non-utf8 chars (Makes file invalid)
    - In case of validity issues error is pushed in errors vector.
    */
    match res {
        Ok(value) => {
            for file in value {
                match check_files(&file, &mut errors) {
                    Ok(r) => records.extend(r),
                    Err(err) => errors.push(Box::new(err)),
                }
                /*if let Err(err) = check_files(&file) {
                    eprintln!("Skipping {file}: {err}");
                }*/
            }
        }
        Err(e) => {
            //eprintln!("There was an issue with the folder {folder} , {}", e);
            errors.push(Box::new(e));
        }
    }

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
    // let mut dummy_records = vec![
    //     data_structure::record::Record {
    //         id: Some(String::from("dr-001")),
    //         common: Some(data_structure::common::Common {
    //             name: Some(String::from("Northwind")),
    //             manufacturer: Some(String::from("FERROS Demo")),
    //             serial_number: Some(String::from("D-1001")),
    //             status: Some(data_structure::device_status::Status::Available),
    //         }),
    //         device: Some(data_structure::record::DeviceType::Drone(
    //             data_structure::drone::Drone {
    //                 model: Some(String::from("Surveyor")),
    //                 battery_capacity_mah: Some(6000),
    //                 flight_hours: Some(42.5),
    //             },
    //         )),
    //     },
    //     data_structure::record::Record {
    //         id: Some(String::from("rv-001")),
    //         common: Some(data_structure::common::Common {
    //             name: Some(String::from("Pebble")),
    //             manufacturer: Some(String::from("FERROS Demo")),
    //             serial_number: Some(String::from("G-2001")),
    //             status: Some(crate::data_structure::device_status::Status::Maintenance),
    //         }),
    //         device: Some(data_structure::record::DeviceType::Rover(
    //             data_structure::rover::Rover {
    //                 drive_type: Some(String::from("tracks")),
    //                 mileage_km: Some(128),
    //                 operating_hours: Some(64),
    //             },
    //         )),
    //     },
    //     data_structure::record::Record {
    //         id: Some(String::from("dr-001")),
    //         common: Some(data_structure::common::Common {
    //             name: None,//Some(String::from("Northwind")),
    //             manufacturer: Some(String::from("FERROS Demo")),
    //             serial_number: Some(String::from("D-1001")),
    //             status: Some(crate::data_structure::device_status::Status::Available),
    //         }),
    //         device: Some(data_structure::record::DeviceType::Drone(
    //             data_structure::drone::Drone {
    //                 model: Some(String::from("Surveyor")),
    //                 battery_capacity_mah: Some(6000),
    //                 flight_hours: Some(42.5),
    //             },
    //         )),
    //     },
    // ];

    //toDo remove invalidRecord before testing no duplicates
    tsv::validate::remove_invalid_record_by_none_value(&mut records, &mut errors);
    tsv::validate::remove_duplicates_by_id(&mut records, &mut errors);

    let mut tsv_output_buffer: Vec<u8> = Vec::new();
    match tsv::output::get_records_list_as_buffer(&records, &mut tsv_output_buffer) {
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
    // errors.push(Box::new(std::io::Error::from(
    //     std::io::ErrorKind::AlreadyExists,
    // )));
    // errors.push(Box::new(std::io::Error::from(std::io::ErrorKind::NotFound)));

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

    /* General ToDo - All
    - Create Unit Test
    - Files shorter than 500 lines
    - Write documentation
    */

    ExitCode::SUCCESS
}
