#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Available = 1,
    Maintenance = 2,
    Retired = 3,
}

pub fn as_string(status: &Status) -> String {
    match status {
        Status::Available => String::from("available"),
        Status::Maintenance => String::from("maintenance"),
        Status::Retired => String::from("retired"),
    }
}

//################
//### UNITTEST ###
//################
//cmd: cargo test data_structure::device_status::tests -- --nocapture
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn available_pass() {
        assert_eq!("available", as_string(&Status::Available));
    }

    #[test]
    fn available_fail_maintenance() {
        assert_ne!("maintenance", as_string(&Status::Available));
    }

    #[test]
    fn available_fail_retired() {
        assert_ne!("retired", as_string(&Status::Available));
    }

    #[test]
    fn maintenance_pass() {
        assert_eq!("maintenance", as_string(&Status::Maintenance));
    }

    #[test]
    fn maintenance_fail_available() {
        assert_ne!("available", as_string(&Status::Maintenance));
    }

    #[test]
    fn maintenance_fail_retired() {
        assert_ne!("retired", as_string(&Status::Maintenance));
    }

    #[test]
    fn retired_pass() {
        assert_eq!("retired", as_string(&Status::Retired));
    }

    #[test]
    fn retired_fail_maintenance() {
        assert_ne!("maintenance", as_string(&Status::Retired));
    }

    #[test]
    fn retired_fail_available() {
        assert_ne!("available", as_string(&Status::Retired));
    }
}
