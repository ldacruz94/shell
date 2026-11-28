use std::env;
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::{STATUS_CANNOT_RUN, STATUS_FAILURE, STATUS_NOT_FOUND, STATUS_SIGNAL_BASE};

pub fn find_in_path(name: &str) -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;

    env::split_paths(&path_var)
        .map(|dir| {
            if dir.as_os_str().is_empty() {
                PathBuf::from(".")
            } else {
                dir
            }
        })
        .map(|dir| dir.join(name))
        .find(|candidate| is_executable(candidate))
}

fn is_executable(path: &Path) -> bool {
    let execute_bits = 0o111; // (owner, group, other)

    fs::metadata(path)
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & execute_bits != 0)
}

pub fn resolve_command(name: &str) -> Option<PathBuf> {
    if name.contains('/') {
        return Some(PathBuf::from(name));
    }

    find_in_path(name)
}

pub fn run_external(path: &Path, command: &str, args: &[String]) -> io::Result<i32> {
    let result = Command::new(path).arg0(command).args(args).status();

    let status = match result {
        Ok(status) => status,
        Err(err) => {
            let (code, reason) = match err.kind() {
                io::ErrorKind::NotFound => (STATUS_NOT_FOUND, "No such file or directory"),
                io::ErrorKind::PermissionDenied => (STATUS_CANNOT_RUN, "Permission denied"),
                _ => return Err(err),
            };

            eprintln!("{command}: {reason}");
            return Ok(code);
        }
    };

    if let Some(code) = status.code() {
        return Ok(code);
    }

    if let Some(signal) = status.signal() {
        eprintln!("{status}");
        return Ok(STATUS_SIGNAL_BASE + signal);
    }

    Ok(STATUS_FAILURE)
}
