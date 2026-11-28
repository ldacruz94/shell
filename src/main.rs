mod builtins;
mod executor;
mod parser;
mod shell;
mod error;

use error::STATUS_FAILURE;
use shell::Shell;

fn main() {
    let mut shell = Shell::new();

    match shell.run() {
        Ok(status) => std::process::exit(status),
        Err(err) => {
            eprintln!("shell: {err}");
            std::process::exit(STATUS_FAILURE)
        }
    }
}
