mod common;

use common::run;

#[test]
fn prints_prompt_and_exits_on_eof() {
    let r = run("");
    assert_eq!(r.stdout, "$ \n");
    assert_eq!(r.status, 0);
}

#[test]
fn skips_empty_lines() {
    let r = run("\n   \n");
    assert_eq!(r.stdout, "$ $ $ \n");
    assert_eq!(r.stderr, "");
}

#[test]
fn unknown_command() {
    let r = run("nosuch\n");
    assert_eq!(r.stderr, "nosuch: command not found\n");
    assert_eq!(r.status, 127);
}
