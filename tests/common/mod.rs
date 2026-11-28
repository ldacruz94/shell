#![allow(dead_code)]

use std::env;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub struct Run {
    pub stdout: String,
    pub stderr: String,
    pub status: i32,
}

impl Run {
    pub fn lines(&self) -> Vec<&str> {
        self.stdout
            .lines()
            .map(|line| line.trim_start_matches("$ "))
            .filter(|line| !line.is_empty())
            .collect()
    }
}

pub fn run(input: &str) -> Run {
    run_with(&mut shell(), input)
}

pub fn shell() -> Command {
    Command::new(env!("CARGO_BIN_EXE_shell"))
}

pub fn run_with(command: &mut Command, input: &str) -> Run {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to start the shell");

    child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(input.as_bytes())
        .expect("failed to write to the shell");

    let output = child
        .wait_with_output()
        .expect("failed to wait for the shell");

    Run {
        stdout: String::from_utf8(output.stdout).expect("stdout is UTF-8"),
        stderr: String::from_utf8(output.stderr).expect("stderr is UTF-8"),
        status: output.status.code().expect("the shell exited normally"),
    }
}

pub struct TempDir {
    pub path: PathBuf,
}

impl TempDir {
    pub fn new(name: &str) -> Self {
        let path = env::temp_dir().join(format!("shell-test-{}-{name}", std::process::id()));
        fs::create_dir_all(&path).expect("failed to create temp dir");
        Self { path }
    }

    pub fn script(&self, name: &str, body: &str, mode: u32) -> PathBuf {
        let path = self.path.join(name);
        fs::write(&path, body).expect("failed to write script");
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).expect("failed to chmod");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

