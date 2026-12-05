use std::env;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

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

pub fn run_builtin(shell: &mut Shell, builtin: Builtin, args: &[String]) -> io::Result<i32> {
    match builtin {
        Builtin::Cd => cd(shell, args),
        Builtin::Echo => Ok(echo(args)),
        Builtin::Exit => Ok(exit(shell, args)),
        Builtin::Pwd => pwd(),
        Builtin::Type => type_(args),
    }
}

fn cd(shell: &mut Shell, args: &[String]) -> io::Result<i32> {
    let home = env::var_os("HOME").map(PathBuf::from);
    let go_back = args == ["-"];

    let target = match args {
        [] => home,
        [_] if go_back => shell.previous_dir().map(Path::to_path_buf),
        [dir] => expand_tilde(dir, home),
        _ => {
            eprintln!("cd: too many arguments");
            return Ok(STATUS_FAILURE);
        }
    };

    let Some(dir) = target else {
        let name = if go_back { "OLDPWD" } else { "HOME" };
        eprintln!("cd: {name} not set");
        return Ok(STATUS_FAILURE);
    };

    let current = env::current_dir().ok();

    if let Err(err) = env::set_current_dir(&dir) {
        eprintln!("cd: {}: {}", dir.display(), error::reason(&err));
        return Ok(STATUS_FAILURE);
    }

    shell.set_previous_dir(current);

    if go_back {
        writeln!(io::stdout(), "{}", dir.display())?;
    }

    Ok(0)
}

fn expand_tilde(word: &str, home: Option<PathBuf>) -> Option<PathBuf> {
    if word == "~" {
        return home;
    }

    match word.strip_prefix("~/") {
        Some(rest) => home.map(|home| home.join(rest.trim_start_matches('/'))),
        None => Some(PathBuf::from(word)),
    }
}

fn echo(args: &[String]) -> i32 {
    println!("{}", args.join(" "));
    0
}

fn exit(shell: &Shell, args: &[String]) -> i32 {
    let code = match args {
        [] => shell.last_status(),
        [arg] => arg.parse::<i32>().unwrap_or_else(|_| {
            eprintln!("exit: {arg}: numeric argument required");
            STATUS_USAGE
        }),
        _ => {
            eprintln!("exit: too many arguments");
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

    #[test]
    fn expand_tilde_replaces_a_leading_tilde() {
        let home = || Some(PathBuf::from("/home/me"));

        assert_eq!(expand_tilde("~", home()), home());
        assert_eq!(
            expand_tilde("~/src", home()),
            Some(PathBuf::from("/home/me/src"))
        );
        assert_eq!(
            expand_tilde("~//src", home()),
            Some(PathBuf::from("/home/me/src"))
        );
    }

    #[test]
    fn expand_tilde_leaves_other_words_alone() {
        for word in ["/tmp", "src", "a~", "a/~", "~user", ""] {
            assert_eq!(expand_tilde(word, None), Some(PathBuf::from(word)));
        }
    }

    #[test]
    fn expand_tilde_without_home_is_none() {
        assert_eq!(expand_tilde("~", None), None);
        assert_eq!(expand_tilde("~/src", None), None);
    }
}
