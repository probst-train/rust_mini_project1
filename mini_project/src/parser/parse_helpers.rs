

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