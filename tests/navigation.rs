mod common;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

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

#[test]
fn cd_relative_paths() {
    let dir = TempDir::new("cd-relative");
    fs::create_dir_all(dir.path.join("a/b")).expect("failed to create dirs");
    let root = fs::canonicalize(&dir.path).expect("temp dir exists");

    let r = run_with(
        shell().current_dir(&dir.path),
        "cd a\npwd\ncd b\npwd\ncd ..\npwd\ncd ./b/../..\npwd\n",
    );
    let expected = shown(&[
        root.join("a"),
        root.join("a/b"),
        root.join("a"),
        root.clone(),
    ]);

    assert_eq!(r.lines(), expected);
    assert_eq!(r.stderr, "");
}

#[test]
fn cd_dot_dot_at_root_stays_at_root() {
    let r = run("cd /\ncd ..\ncd ../..\npwd");
    assert_eq!(r.lines(), ["/"]);
    assert_eq!(r.status, 0);
}

#[test]
fn cd_relative_error_shows_what_was_typed() {
    let dir = TempDir::new("cd-relative-error");

    let r = run_with(shell().current_dir(&dir.path), "cd nope\ncd ../nope\n");
    assert_eq!(
        r.stderr,
        "cd: nope: No such file or directory\n\
        cd: ../nope: No such file or directory\n"
    );
    assert_eq!(r.status, 1);
}

#[test]
fn cd_dot_dot_through_a_symlink_is_physical() {
    let dir = TempDir::new("cd-symlink");
    fs::create_dir_all(dir.path.join("real")).expect("failed to create real");
    fs::create_dir_all(dir.path.join("links")).expect("failed to create links");
    symlink(dir.path.join("real"), dir.path.join("links/to-real")).expect("failed to symlink");
    let root = fs::canonicalize(&dir.path).expect("temp dir exists");

    let r = run_with(
        shell().current_dir(&dir.path),
        "cd links/to-real\npwd\ncd ..\npwd\n",
    );

    assert_eq!(r.lines(), shown(&[root.join("real"), root]));
}

#[test]
fn cd_home_three_ways() {
    let dir = TempDir::new("cd-home");
    fs::create_dir_all(dir.path.join("src")).expect("failed to create src");
    let root = fs::canonicalize(&dir.path).expect("temp dir exists");

    let r = run_with(
        shell().env("HOME", &dir.path),
        "cd /\ncd\npwd\ncd /\ncd ~\npwd\ncd /\ncd ~/src\npwd\n",
    );

    assert_eq!(
        r.lines(),
        shown(&[root.clone(), root.clone(), root.join("src")])
    );
    assert_eq!(r.stderr, "");
}

#[test]
fn cd_without_home_is_an_error() {
    let r = run_with(shell().env_remove("HOME"), "cd /\ncd\npwd\n");
    assert_eq!(r.stderr, "cd: HOME not set\n");
    assert_eq!(r.lines(), ["/"]);

    let r = run_with(shell().env_remove("HOME"), "cd\n");
    assert_eq!(r.status, 1);
}

#[test]
fn cd_tilde_error_shows_the_expanded_path() {
    let r = run_with(shell().env("HOME", "/nope"), "cd\ncd ~/src\n");
    assert_eq!(
        r.stderr,
        "cd: /nope: No such file or directory\n\
        cd: /nope/src: No such file or directory\n"
    );
    assert_eq!(r.status, 1);
}

#[test]
fn cd_dash_swaps_and_prints() {
    let r = run("cd /usr\ncd /\ncd -\npwd\ncd -\npwd\n");
    assert_eq!(r.lines(), ["/usr", "/usr", "/", "/"]);
    assert_eq!(r.stderr, "");
}

#[test]
fn cd_dash_without_previous_dir_is_an_error() {
    let r = run("cd -\n");
    assert_eq!(r.stderr, "cd: OLDPWD not set\n");
    assert_eq!(r.status, 1);
}

#[test]
fn failed_cd_keeps_previous_dir() {
    let r = run("cd /usr\ncd /\ncd /nope\ncd -\n");
    assert_eq!(r.stderr, "cd: /nope: No such file or directory\n");
    assert_eq!(r.lines(), ["/usr"]);
}

fn shown(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .map(|path| path.display().to_string())
        .collect()
}
