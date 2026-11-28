use std::env;
use std::io::{self, Write};

use crate::error::{self, STATUS_FAILURE, STATUS_USAGE};
use crate::executor;
use crate::shell::Shell;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    Cd,
    Echo,
    Exit,
    Pwd,
    Type,
}

const BUILTINS: [(&str, Builtin); 5] = [
    ("cd", Builtin::Cd),
    ("echo", Builtin::Echo),
    ("exit", Builtin::Exit),
    ("pwd", Builtin::Pwd),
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
        Builtin::Cd => Ok(cd(args)),
        Builtin::Echo => echo(args),
        Builtin::Exit => Ok(exit(shell, args)),
        Builtin::Pwd => pwd(),
        Builtin::Type => type_(args),
    }
}

fn cd(args: &[String]) -> i32 {
    let dir = match args {
        [dir] => dir,
        [] => {
            eprintln!("cd: missing directory");
            return STATUS_FAILURE;
        }
        _ => {
            eprintln!("cd: too many arguments");
            return STATUS_FAILURE;
        }
    };

    if let Err(err) = env::set_current_dir(dir) {
        eprintln!("cd: {dir}: {}", error::reason(&err));
        return STATUS_FAILURE;
    }

    0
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

fn pwd() -> io::Result<i32> {
    let dir = env::current_dir()?;
    writeln!(io::stdout(), "{}", dir.display())?;

    Ok(0)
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

#[cfg(test)]

mod tests {
    use super::*;

    #[test]
    fn from_name_finds_every_bultin() {
        for &(name, builtin) in &BUILTINS {
            assert_eq!(Builtin::from_name(name), Some(builtin));
        }
    }


    #[test]
    fn from_name_rejects_other_words() {
        assert_eq!(Builtin::from_name("ls"), None);
        assert_eq!(Builtin::from_name("ECHO"), None);
        assert_eq!(Builtin::from_name(""), None);
    }

    #[test]
    fn table_is_sorted() {
        assert!(BUILTINS.is_sorted_by_key(|&(name, _)| name));
    }
}
