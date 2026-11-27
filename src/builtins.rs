use crate::shell::Shell;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    Echo,
    Exit,
}

const BUILTINS: [(&str, Builtin); 2] = [("echo", Builtin::Echo), ("exit", Builtin::Exit)];

impl Builtin {
    pub fn from_name(name: &str) -> Option<Self> {
        BUILTINS
            .iter()
            .find(|(builtin_name, _)| *builtin_name == name)
            .map(|&(_, builtin)| builtin)
    }
}

pub fn run_builtin(shell: &Shell, builtin: Builtin, args: &[String]) -> i32 {
    match builtin {
        Builtin::Echo => echo(args),
        Builtin::Exit => exit(shell, args),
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
            eprint!("exit: {arg}: numeric argument required");
            2
        }),
        _ => {
            eprint!("exit: too many arguments");
            return 1;
        }
    };

    std::process::exit(code);
}
