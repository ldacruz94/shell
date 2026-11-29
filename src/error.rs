use std::io::{self, ErrorKind};

pub const STATUS_FAILURE: i32 = 1;
pub const STATUS_USAGE: i32 = 2;
pub const STATUS_CANNOT_RUN: i32 = 126;
pub const STATUS_NOT_FOUND: i32 = 127;
pub const STATUS_SIGNAL_BASE: i32 = 128;

pub fn reason(err: &io::Error) -> String {
    let text = match err.kind() {
        ErrorKind::NotFound => "No such file or directory",
        ErrorKind::PermissionDenied => "Permission denied",
        ErrorKind::NotADirectory => "Not a directory",
        _ => return err.to_string(),
    };

    text.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reason_uses_bash_wording() {
        let err = io::Error::from(ErrorKind::NotFound);
        assert_eq!(reason(&err), "No such file or directory");

        let err = io::Error::from(ErrorKind::PermissionDenied);
        assert_eq!(reason(&err), "Permission denied");

        let err = io::Error::from(ErrorKind::NotADirectory);
        assert_eq!(reason(&err), "Not a directory");
    }

    #[test]
    fn reason_falls_back_to_the_error_text() {
        let err = io::Error::other("something odd");
        assert_eq!(reason(&err), "something odd");
    }
}
