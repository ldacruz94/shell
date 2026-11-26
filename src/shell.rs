use std::io::{self, Write};

use crate::parser;

pub struct Shell {
    last_status: i32,
}

impl Shell {
    pub fn new() -> Self {
        Self { last_status: 0 }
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
            let [command, ..] = words.as_slice() else {
                continue;
            };

            eprintln!("{command}: command not found");
            self.last_status = 127;
        }
    }
}
