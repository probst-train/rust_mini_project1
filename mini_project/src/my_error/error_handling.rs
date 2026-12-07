//##############
//### IMPORT ###
//##############
use std::error::Error;
use std::io::{self, Write};

//######################
//### IMPLEMENTATION ###
//######################
pub fn output_errors_to_std_err(
    errors: &Vec<Box<dyn Error>>,
    std_err_writer: &mut impl Write,
) -> io::Result<()> {
    for error in errors {
        writeln!(std_err_writer, "{error}")?;
    }

    Ok(())
}

//################
//### UNITTEST ###
//################
//cmd: cargo test my_error::error_handling::tests -- --nocapture
#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;
    use std::io;
    use std::io::Write;

    #[test]
    fn error_vector_pass() {
        let errors: Vec<Box<dyn Error>> = vec![
            Box::new(io::Error::other(format!("Special Error Nr. {}", 1))),
            Box::new(io::Error::from(io::ErrorKind::NotFound)),
            Box::new(io::Error::other(format!(
                "Something went wrong and I have no idea why Nr. {}",
                2
            ))),
            Box::new(io::Error::from(io::ErrorKind::PermissionDenied)),
            Box::new(io::Error::from(io::ErrorKind::AlreadyExists)),
            Box::new(io::Error::from(io::ErrorKind::UnexpectedEof)),
        ];

        let expected_output = String::from(
            "Special Error Nr. 1\nentity not found\nSomething went wrong and I have no idea why Nr. 2\npermission denied\nentity already exists\nunexpected end of file\n",
        );

        let mut buffer = Vec::new();
        assert!(output_errors_to_std_err(&errors, &mut buffer).is_ok());
        assert_eq!(String::from_utf8(buffer).unwrap(), expected_output);
    }

    struct FailingWriter;

    impl Write for FailingWriter {
        fn write(&mut self, _buffer: &[u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::BrokenPipe, "write failed"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn returns_error_when_writer_fails() {
        let errors: Vec<Box<dyn Error>> = vec![Box::new(io::Error::other("test error"))];
        let mut writer = FailingWriter;

        let result = output_errors_to_std_err(&errors, &mut writer);

        assert_matches!(
            result,
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe
        );
    }
}
