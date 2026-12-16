use std::env;
use std::fs;
use std::io;
use std::io::ErrorKind;
use std::path::Path;

use crate::Error;
use crate::data_structure::record::Record;
use crate::parser::parse::*;

/// Function gets the folder path from the first cli argument.
///
/// Usage: cargo run -- /folder/path/"
///
/// Assumption: The /example folder needs to exist inside this project root folder
pub fn get_folder_from_parameter() -> Result<String, std::io::Error> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            format!("expected exactly one folder, got {}. Usage: cargo run -- <folder>/", args.len() - 1),
        ));
    }

    match args.get(1) {
        Some(folder) => {
            let exe_path = env::current_dir()?;
            let full_path = exe_path.join(folder);
            let metadata = fs::metadata(&full_path)
            .map_err(|e| io::Error::new(e.kind(), format!("cannot access {:?}: {}", full_path, e)))?;
            if !metadata.is_dir() {
                Err(io::Error::new(
                    ErrorKind::InvalidInput,
                    format!("{:?} is not a directory", full_path),
                ))
            }
            else {Ok(full_path.display().to_string())}

            
        }
        None => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Usage: cargo run -- <folder>/",
        )),
    }
}

/// Recursive function to explore all the .crab files inside the desired folder and subfolders
///
/// Result is a vec with the path of each identified file.
///
/// Errors: it returns an error if the path can't be read or if file contaisn an invalid character
///
pub fn visit_folder(
    dir: &Path,
    container: &mut Vec<String>,
    errors: &mut Vec<Box<dyn Error>>,
) -> io::Result<Vec<String>> {
    // let entries = fs::read_dir(dir)?
    for entry in fs::read_dir(dir)
        .map_err(|e| io::Error::new(e.kind(), format!("cannot read {:?}: {}", dir, e)))?
    {
        let path = entry?.path();
        let test_dir = path.is_dir();
        if test_dir {
            //This is a folder case
            if let Err(err) = visit_folder(&path, container, errors) {
                eprintln!("Skipping folder {:?}: {}", path, err);
                errors.push(Box::new(err));
            }
        //This is a file case
        } else {
            let found_file = match path.into_os_string().into_string() {
                Ok(file) => file,
                Err(os) => {
                    errors.push(Box::new(io::Error::new(
                        ErrorKind::InvalidData,
                        format!("non-UTF-8 path: {:?}", os),
                    )));
                    continue;
                }
            };
            if found_file.ends_with(".crab") {
                container.push(found_file);
            } else {
                errors.push(Box::new(io::Error::new(
                    ErrorKind::InvalidFilename,
                    format!("non-CRAB file: {:?}", found_file),
                )));
            }
        }
    }
    Ok(container
        .clone()
        .into_iter()
        .filter(|x| x.ends_with(".crab"))
        .collect())
}

/// Checks that the desired file contains a valid CRAB 1 and END EXPORT instructions
/// Errors: Returns InvalidData if the validity words are not correct
pub fn check_files(
    filepath: &String,
    errors: &mut Vec<Box<dyn Error>>,
) -> Result<Vec<Record>, io::Error> {
    let lines = fs::read_to_string(Path::new(filepath));
    match lines {
        Ok(value) => {
            if value.contains("CRAB 1") && value.contains("END EXPORT") {
                // println!("The validity is correct");
                parse_string_content(value, errors)
            } else {
                //eprintln!("The file does not contain a valid CRAB 1 file validity");
                Err(io::Error::new(
                    ErrorKind::InvalidData,
                    format!(
                        "The file does not contain a valid CRAB 1 file validity: {:?}",
                        filepath
                    ),
                ))
            }
        }
        Err(err) => Err(io::Error::new(
            err.kind(),
            format!("cannot read {:?}", filepath),
        )),
    }
}

/// Splits all the records inside the .crab file extracting only the String that needs to be read
///
/// Records are found by pairing the BEGIN DEVICE and END DEVICE words inside the file, if a record does not start properly that input is ignored
pub fn parse_string_content(
    content: String,
    errors: &mut Vec<Box<dyn Error>>,
) -> Result<Vec<Record>, io::Error> {
    let start_index = 0;
    let occurrences_begin: Vec<usize> = content
        .match_indices("BEGIN DEVICE")
        .filter_map(|(i, _)| (i >= start_index).then_some(i))
        .collect();
    let occurrences_end: Vec<usize> = content
        .match_indices("END DEVICE")
        .filter_map(|(i, _)| (i >= start_index).then_some(i))
        .collect();

    // println!(
    //     "incidences are: {:?},{:?}",
    //     occurrences_begin, occurrences_end
    // );

    let mut records: Vec<Record> = Vec::new();
    if occurrences_begin.len() == occurrences_end.len() {
        //println!("The vectors have the same size, Possible the sections can be extracted safely");
        // for (i,val) in  occurrences_begin.into_iter().enumerate() {
        //     extract_records(content[&occurrences_begin[i]..occurrences_end[i]]);
        // }
        for (begin, end) in occurrences_begin.iter().zip(occurrences_end.iter()) {
            match extract_records(&content[*begin..*end], errors) {
                Ok(r) => records.push(r),
                Err(e) => errors.push(Box::new(io::Error::new(
                    ErrorKind::InvalidData,e
                    ))),
            }
        }
        return Ok(records);
    } else if occurrences_begin.len() > occurrences_end.len() {
        //println!("The begin vector contains more ocurrences"); //We need to check if the extra BEGIN is at the begginign or at the end
        //return Err("The begin vector contains more ocurrences".to_string());
        Err(io::Error::new(
            ErrorKind::InvalidData,
            "The begin vector contains more ocurrences",
        ))
    } else {
        println!("The end vector contains more ocurrences"); //We need to check if the extra END is at the begginign or at the end
        //return Err("The end vector contains more ocurrences".to_string());
        Err(io::Error::new(
            ErrorKind::InvalidData,
            "The end vector contains more ocurrences",
        ))
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_recursive_folder() {
        let my_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("export/recovered");
        let mut paths: Vec<String> = Vec::new();
        let mut errors: Vec<Box<dyn Error>> = Vec::new();

        let mut files = visit_folder(&my_path, &mut paths, &mut errors)
            .expect("This expect allows me to bypass the Result format");

        let mut expected: Vec<String> = ["batch-03.crab", "session.crab", "batch-04.crab"]
            .iter()
            .map(|file| my_path.join(file).display().to_string())
            .collect();

        files.sort();
        expected.sort();
        assert_eq!(files, expected);
    }

    #[test]
    fn test_check_validity_invalid() {
        let invalid_file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("export/recovered/session.crab")
            .display()
            .to_string();
        let mut errors = Vec::new();
        let validation = check_files(&invalid_file, &mut errors);
        assert!(!validation.is_ok());
    }

    #[test]
    fn test_check_validity_valid() {
        let valid_file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/inventory.crab")
            .display()
            .to_string();
        let mut errors = Vec::new();
        let validation = check_files(&valid_file, &mut errors);
        assert!(validation.is_ok());
    }
}
