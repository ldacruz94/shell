mod common;

use common::{TempDir, run};

#[test]
fn runs_program_and_returns_its_status() {
    let dir = TempDir::new("status");
    let prog = dir.script("three", "#!/bin/sh\necho from child\nexit 3\n", 0o755);

    let r = run(&format!("{}\n", prog.display()));
    assert_eq!(r.lines(), ["from child"]);
    assert_eq!(r.status, 3);
}

#[test]
fn argv0_is_what_the_user_typed() {
    let r = run("cat /proc/self/cmdline\n");
    assert!(r.stdout.contains("cat\0/proc/self/cmdline\0"));
}

#[test]
fn missing_file_is_127() {
    let r = run("./nosuch\n");
    assert_eq!(r.stderr, "./nosuch: No such file or directory\n");
    assert_eq!(r.status, 127);
}

#[test]
fn not_executable_is_126() {
    let dir = TempDir::new("noexec");
    let file = dir.script("noexec", "#!/bin/sh/\n", 0o644);

    let r = run(&format!("{}\n", file.display()));
    assert_eq!(r.stderr, format!("{}: Permission denied\n", file.display()));
    assert_eq!(r.status, 126);
}

#[test]
fn killed_by_signal_is_128_plus_signal() {
    let dir = TempDir::new("signal");
    let prog = dir.script("segv", "#!/bin/sh\nkill -SEGV $$\n", 0o755);

    let r = run(&format!("{}\n", prog.display()));
    assert!(r.stderr.starts_with("signal: 11 (SIGSEGV)"));
    assert_eq!(r.status, 139);
}
