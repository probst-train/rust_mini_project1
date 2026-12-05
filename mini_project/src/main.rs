// use std::io::ErrorKind;
use std::path::Path;
// use std::path::PathBuf; usefull for .join() paths

//crates
mod file_explorer;
mod parser;
mod tsv;
mod data_structure;

//import for use
use file_explorer::file_explorer::*;


fn main() -> Result<(), Box<dyn std::error::Error>> {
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

    /* ToDo - Markus
    - Read error list and return value in main function
    */

    /* ToDo -
    - Clean the main function by using libraries
    -
     */

    /* General ToDo - All
    - Create Unit Test
    - Files shorter than 500 lines
    - Write documentation
    */

    Ok(())
}
