mod common;

use common::{TempDir, run, run_with, shell};

#[test]
fn echo_joins_words_with_one_space() {
    let r = run("echo hello   world\n");
    assert_eq!(r.lines(), ["hello world"]);
}

#[test]
fn echo_without_arguments_prints_empty_line() {
    let r = run("echo\n");
    assert_eq!(r.stdout, "$ \n$ \n");
}

#[test]
fn exit_with_code() {
    assert_eq!(run("exit 42\n").status, 42);
}

#[test]
fn exit_without_argument_uses_last_status() {
    assert_eq!(run("nosuch\nexit\n").status, 127);
}

#[test]
fn exit_with_bad_number() {
    let r = run("exit abc\necho never\n");
    assert_eq!(r.stderr, "exit: abc: numeric argument required\n");
    assert_eq!(r.status, 2);
    assert!(!r.stdout.contains("never"));
}

#[test]
fn exit_with_too_many_arguments_keeps_running() {
    let r = run("exit 1 2\necho still here\n");
    assert_eq!(r.stderr, "exit: too many arguments\n");
    assert_eq!(r.lines(), ["still here"]);
}

#[test]
fn type_builtins() {
    let r = run("type cd echo exit pwd type\n");
    assert_eq!(
        r.lines(),
        [
            "cd is a shell builtin",
            "echo is a shell builtin",
            "exit is a shell builtin",
            "pwd is a shell builtin",
            "type is a shell builtin",
        ]
    );

    assert_eq!(r.status, 0);
}

#[test]
fn type_searches_path() {
    let dir = TempDir::new("type-path");
    let prog = dir.script("myprog", "#!/bin/sh\n", 0o755);
    dir.script("noexec", "#!/bin/sh\n", 0o644);

    let r = run_with(shell().env("PATH", &dir.path), "type myprog\ntype noexec\n");
    assert_eq!(r.lines(), [format!("myprog is {}", prog.display())]);
    assert_eq!(r.stderr, "noexec: not found\n");
    assert_eq!(r.status, 1);
}

#[test]
fn type_empty_path_entry_means_current_dir() {
    let dir = TempDir::new("type-empty");
    dir.script("myprog", "#!/bin/sh\n", 0o755);

    let r = run_with(
        shell().env("PATH", ":/nonexistent").current_dir(&dir.path),
        "type myprog\n",
    );
    assert_eq!(r.lines(), ["myprog is ./myprog"]);
}
