use std::fs;
use std::io;
use std::env;
use std::io::Error;
use std::io::ErrorKind;
use std::path::Path;

use super::parse::*;

pub fn get_folder_from_parameter() -> Result<String,std::io::Error> {
    // let exe_path = env::current_dir()?;
    // let full_path = exe_path.join(folder);
    // println!("The current exec path is {:#?}", full_path); 
    let args: Vec<String> = env::args().collect();

    //let args.get(1); //.expect("This file should be used as in the following example cargo run -- /folder/path/")
    
    match args.get(1) {
        Some(folder) => Ok(folder.clone()),
        None => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Usage: cargo run -- <folder>",)),
    }
    
}

pub fn visit_folder(dir: &Path, container: &mut Vec<String>) -> io::Result<Vec<String>> {
    // let entries = fs::read_dir(dir)?
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let test_dir = path.is_dir();
        if test_dir {
            let _ = visit_folder(&path, container); //I have an unused result that needs to be 
            println!("I found a folder {:?}", path);
        } else {
            let found_file = path
                .into_os_string()
                .into_string()
                .map_err(|_os| Error::from(ErrorKind::UnexpectedEof))?;
            println!("This is a file {:?}", found_file);

            container.push(found_file);
        }
    }
    Ok(container
        .clone()
        .into_iter()
        .filter(|x| x.contains(".crab"))
        .collect()) //Here I can't iterate through a mut vector so I clone the result to filter the vector
}

pub fn check_files(filepath: &String) {
    let lines = fs::read_to_string(Path::new(filepath));
    //println!("File {} contains {:#?}", filepath, lines);
    match lines {
        Ok(value) => {
            if value.contains("CRAB 1") && value.contains("END EXPORT") {
                println!("The validity is correct");
                parse_string_content(value);
            } else {
                eprintln!("The file does not contain a valid CRAB 1 file validity")
            }
        }
        Err(_err) => {}
    }
}

pub fn parse_string_content(content: String) {
    let start_index = 0;
    let occurrences_begin: Vec<usize> = content
        .match_indices("BEGIN DEVICE")
        .filter_map(|(i, _)| (i >= start_index).then_some(i))
        .collect();
    let occurrences_end: Vec<usize> = content
        .match_indices("END DEVICE")
        .filter_map(|(i, _)| (i >= start_index).then_some(i))
        .collect();

    println!(
        "incidences are: {:?},{:?}",
        occurrences_begin, occurrences_end
    );

    if occurrences_begin.len() == occurrences_end.len() {
        //println!("The vectors have the same size, Possible the sections can be extracted safely");
        // for (i,val) in  occurrences_begin.into_iter().enumerate() {
        //     extract_records(content[&occurrences_begin[i]..occurrences_end[i]]);
        // }
        for (begin, end) in occurrences_begin.iter().zip(occurrences_end.iter()) {
            extract_records(&content[*begin..*end]);
        }
    } else if occurrences_begin.len() > occurrences_end.len() {
        println!("The begin vector contains more ocurrences"); //We need to check if the extra BEGIN is at the begginign or at the end
    } else {
        println!("The end vector contains more ocurrences"); //We need to check if the extra END is at the begginign or at the end
    }
}
