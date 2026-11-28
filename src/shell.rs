use std::io::{self, Write};

use crate::builtins::{self, Builtin};
use crate::executor;
use crate::parser;

pub struct Shell {
    last_status: i32,
}

impl Shell {
    pub fn new() -> Self {
        Self { last_status: 0 }
    }

    pub fn last_status(&self) -> i32 {
        self.last_status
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

            self.last_status = self.run_command(command, args);
        }
    }

    fn run_command(&self, command: &str, args: &[String]) -> i32 {
        if let Some(builtin) = Builtin::from_name(command) {
            return builtins::run_builtin(self, builtin, args);
        }

        if let Some(path) = executor::resolve_command(command) {
            return executor::run_external(&path, command, args).unwrap_or_else(|err| {
                eprintln!("shell: {command}: {err}");
                1
            });
        }

        eprintln!("{command} command not found");
        127
    }
}
