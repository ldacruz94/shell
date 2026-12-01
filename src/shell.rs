use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::builtins::{self, Builtin};
use crate::error::{STATUS_FAILURE, STATUS_NOT_FOUND};
use crate::executor;
use crate::parser;

pub struct Shell {
    last_status: i32,
    previous_dir: Option<PathBuf>,
}

impl Shell {
    pub fn new() -> Self {
        Self {
            last_status: 0,
            previous_dir: None,
        }
    }

    pub fn last_status(&self) -> i32 {
        self.last_status
    }

    pub fn previous_dir(&self) -> Option<&Path> {
        self.previous_dir.as_deref()
    }

    pub fn set_previous_dir(&mut self, dir: Option<PathBuf>) {
        self.previous_dir = dir;
    }

    pub fn run(&mut self) -> io::Result<i32> {
        let stdin = io::stdin();
        let mut line = String::new();

        loop {
            print!("$ ");
            io::stdout().flush()?;

            line.clear();
            if stdin.read_line(&mut line)? == 0 {
                println!();
                return Ok(self.last_status);
            }

            let words = parser::split_whitespace(&line);
            let [command, args @ ..] = words.as_slice() else {
                continue;
            };

            self.last_status = match self.run_command(command, args) {
                Ok(status) => status,
                Err(err) => {
                    eprintln!("shell: {command}: {err}");
                    STATUS_FAILURE
                }
            }
        }
    }

    fn run_command(&mut self, command: &str, args: &[String]) -> io::Result<i32> {
        if let Some(builtin) = Builtin::from_name(command) {
            return builtins::run_builtin(self, builtin, args);
        }

        if let Some(path) = executor::resolve_command(command) {
            return executor::run_external(&path, command, args);
        }

        eprintln!("{command}: command not found");
        Ok(STATUS_NOT_FOUND)
    }
}
