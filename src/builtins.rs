use std::io::{self, Write};

use crate::error::{STATUS_FAILURE, STATUS_USAGE};
use crate::executor;
use crate::shell::Shell;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    Echo,
    Exit,
    Type,
}

const BUILTINS: [(&str, Builtin); 3] = [
    ("echo", Builtin::Echo),
    ("exit", Builtin::Exit),
    ("type", Builtin::Type),
];

impl Builtin {
    pub fn from_name(name: &str) -> Option<Self> {
        BUILTINS
            .iter()
            .find(|(builtin_name, _)| *builtin_name == name)
            .map(|&(_, builtin)| builtin)
    }
}

pub fn run_builtin(shell: &Shell, builtin: Builtin, args: &[String]) -> io::Result<i32> {
    match builtin {
        Builtin::Echo => echo(args),
        Builtin::Exit => Ok(exit(shell, args)),
        Builtin::Type => type_(args),
    }
}

fn echo(args: &[String]) -> io::Result<i32> {
    println!("{}", args.join(" "));
    Ok(0)
}

fn exit(shell: &Shell, args: &[String]) -> i32 {
    let code = match args {
        [] => shell.last_status(),
        [arg] => arg.parse::<i32>().unwrap_or_else(|_| {
            eprint!("exit: {arg}: numeric argument required");
            STATUS_USAGE
        }),
        _ => {
            eprint!("exit: too many arguments");
            return STATUS_FAILURE;
        }
    };

    std::process::exit(code);
}

fn type_(args: &[String]) -> io::Result<i32> {
    let mut stdout = io::stdout();
    let mut status = 0;

    for name in args {
        if Builtin::from_name(name).is_some() {
            writeln!(stdout, "{name} is a shell builtin")?;
        } else if let Some(path) = executor::find_in_path(name) {
            writeln!(stdout, "{name} is {}", path.display())?;
        } else {
            eprintln!("{name}: not found");
            status = STATUS_FAILURE;
        }
    }

    Ok(status)
}
