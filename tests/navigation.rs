mod common;

use std::fs;

use common::{TempDir, run, run_with, shell};

#[test]
fn pwd_prints_current_dir() {
    let dir = TempDir::new("pwd");
    let real = fs::canonicalize(&dir.path).expect("temp dir exists");

    let r = run_with(shell().current_dir(&dir.path), "pwd\npwd extra\n");
    let expected = real.display().to_string();
    assert_eq!(r.lines(), [expected.as_str(), expected.as_str()]);
}

#[test]
fn cd_absolute_then_pwd() {
    let r = run("cd /\npwd\n");
    assert_eq!(r.lines(), ["/"]);
    assert_eq!(r.status, 0);
}

#[test]
fn cd_errors_match_bash() {
    let r = run("cd /nope\ncd /etc/passwd\ncd a b\n");
    assert_eq!(
        r.stderr,
        "cd: /nope: No such file or directory\n\
         cd: /etc/passwd: Not a directory\n\
         cd: too many arguments\n"
    );
    assert_eq!(r.status, 1);
}

#[test]
fn failed_cd_stays_put() {
    let r = run("cd /\ncd /nope\npwd\n");
    assert_eq!(r.lines(), ["/"]);
}

#[test]
fn cd_in_a_child_does_not_move_the_shell() {
    let dir = TempDir::new("cdchild");
    let prog = dir.script("cdchild", "#!/bin/sh\ncd /tmp\npwd\n", 0o755);

    let r = run(&format!("cd /\n{}\npwd", prog.display()));
    assert_eq!(r.lines(), ["/tmp", "/"]);
}
