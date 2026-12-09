#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Available = 1,
    Maintenance = 2,
    Retired = 3,
}

impl Status {
    pub fn as_string(&self) -> &'static str {
        match self {
            Status::Available => "available",
            Status::Maintenance => "maintenance",
            Status::Retired => "retired",
        }
    }

    pub fn from_string(input: &str) -> Option<Self> {
        match input {
            //Better checking, be more restrictive
            input if input.contains("available") => Some(Status::Available),
            input if input.contains("maintenance") => Some(Status::Maintenance),
            input if input.contains("retired") => Some(Status::Retired),
            _ => None,
        }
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
        assert_eq!("available", Status::as_string(&Status::Available));
    }

    #[test]
    fn available_fail_maintenance() {
        assert_ne!("maintenance", Status::as_string(&Status::Available));
    }

    #[test]
    fn available_fail_retired() {
        assert_ne!("retired", Status::as_string(&Status::Available));
    }

    #[test]
    fn maintenance_pass() {
        assert_eq!("maintenance", Status::as_string(&Status::Maintenance));
    }

    #[test]
    fn maintenance_fail_available() {
        assert_ne!("available", Status::as_string(&Status::Maintenance));
    }

    #[test]
    fn maintenance_fail_retired() {
        assert_ne!("retired", Status::as_string(&Status::Maintenance));
    }

    #[test]
    fn retired_pass() {
        assert_eq!("retired", Status::as_string(&Status::Retired));
    }

    #[test]
    fn retired_fail_maintenance() {
        assert_ne!("maintenance", Status::as_string(&Status::Retired));
    }

    #[test]
    fn retired_fail_available() {
        assert_ne!("available", Status::as_string(&Status::Retired));
    }

    #[test]
    fn available_pass_from_string() {
        assert_eq!(
            Status::Available,
            Status::from_string("status = \"available\"").unwrap()
        );
    }

    #[test]
    fn maintenance_pass_from_string() {
        assert_eq!(
            Status::Maintenance,
            Status::from_string("status = \"maintenance\"").unwrap()
        );
    }

    #[test]
    fn retired_pass_from_string() {
        assert_eq!(
            Status::Retired,
            Status::from_string("status = \"retired\"").unwrap()
        );
    }

    #[test]
    fn invalid_input_from_string() {
        assert_eq!(None, Status::from_string("status = "));
    }
}
