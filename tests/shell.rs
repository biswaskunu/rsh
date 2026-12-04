use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run_shell(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rsh"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to start rsh");

    child
        .stdin
        .take()
        .expect("Failed to open stdin")
        .write_all(input.as_bytes())
        .expect("Failed to write input");

    child.wait_with_output().expect("Failed to wait for rsh")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

// 1. Shell lifecycle and input handling

#[test]
fn exits_with_exit_command() {
    let output = run_shell("exit\n");

    assert!(output.status.success());
}

#[test]
fn exits_gracefully_on_eof() {
    let output = run_shell("");

    assert!(output.status.success());
}

#[test]
fn ignores_blank_input() {
    let output = run_shell("\n   \n\t\nexit\n");

    assert!(output.status.success());
    assert!(stderr(&output).is_empty());
}

#[test]
fn continues_after_blank_input() {
    let output = run_shell("\nexit\n");

    assert!(output.status.success());
    assert!(stdout(&output).contains("rsh-> "));
}

// 2. Built-in commands

#[test]
fn pwd_prints_current_directory() {
    let expected = std::env::current_dir().unwrap();

    let output = run_shell("pwd\nexit\n");

    assert!(stdout(&output).contains(&expected.display().to_string()));
}

#[test]
fn cd_changes_to_root_directory() {
    let output = run_shell("cd /\npwd\nexit\n");

    assert!(stdout(&output).contains("/"));
}

#[test]
fn cd_changes_to_parent_directory() {
    let expected = std::env::current_dir()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();

    let output = run_shell("cd ..\npwd\nexit\n");

    assert!(stdout(&output).contains(&expected.display().to_string()));
}

#[test]
fn cd_without_arguments_uses_home() {
    let home = std::env::temp_dir();

    let mut child = Command::new(env!("CARGO_BIN_EXE_rsh"))
        .env("HOME", &home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"cd\npwd\nexit\n")
        .unwrap();

    let output = child.wait_with_output().unwrap();

    assert!(
        stdout(&output).contains(&home.display().to_string()),
        "cd did not change to HOME"
    );
}

#[test]
fn cd_invalid_directory_reports_error() {
    let output = run_shell(
        "cd /this/directory/should/not/exist/rsh_test\nexit\n"
    );

    assert!(!stderr(&output).is_empty());
}

// 3. External command execution

#[test]
fn executes_external_command() {
    let output = run_shell("echo hello\nexit\n");

    assert!(stdout(&output).contains("hello"));
}

#[test]
fn executes_command_with_arguments() {
    let output = run_shell("echo hello world\nexit\n");

    assert!(stdout(&output).contains("hello world"));
}

#[test]
fn handles_invalid_command() {
    let output = run_shell(
        "rsh_nonexistent_command_12345\nexit\n"
    );

    assert!(
        stderr(&output).contains("command not found")
    );
}

#[test]
fn continues_after_invalid_command() {
    let output = run_shell(
        "rsh_nonexistent_command_12345\necho recovered\nexit\n"
    );

    assert!(stdout(&output).contains("recovered"));
}

// 4. Pipeline parsing and validation

#[test]
fn rejects_leading_pipe() {
    let output = run_shell("| ls\nexit\n");

    assert!(
        stderr(&output).contains("Empty command in pipeline")
    );
}

#[test]
fn rejects_trailing_pipe() {
    let output = run_shell("ls |\nexit\n");

    assert!(
        stderr(&output).contains("Empty command in pipeline")
    );
}

#[test]
fn rejects_consecutive_pipes() {
    let output = run_shell("ls || wc\nexit\n");

    assert!(
        stderr(&output).contains("Empty command in pipeline")
    );
}

// 5. Pipeline execution

#[test]
fn executes_two_command_pipeline() {
    let output = run_shell("printf hello | wc -c\nexit\n");

    assert!(stdout(&output).contains("5"));
}

#[test]
fn executes_three_command_pipeline() {
    let output = run_shell(
        "seq 5 | grep 3 | wc -l\nexit\n"
    );

    assert!(stdout(&output).contains("1"));
}

#[test]
fn executes_pipeline_with_large_output() {
    let output = run_shell(
        "seq 1000000 | wc -l\nexit\n"
    );

    assert!(
        stdout(&output).contains("1000000"),
        "Large pipeline produced incorrect output: {}",
        stdout(&output)
    );
}

#[test]
fn executes_multiple_pipelines_in_one_session() {
    let output = run_shell(
        "printf hello | wc -c\nseq 5 | wc -l\nexit\n"
    );

    let result = stdout(&output);

    assert!(result.contains("5"));
    assert!(result.contains("5"));
}

// 6. Error recovery

#[test]
fn shell_survives_malformed_pipeline() {
    let output = run_shell(
        "ls || wc\necho still_running\nexit\n"
    );

    assert!(stdout(&output).contains("still_running"));
}

#[test]
fn shell_survives_invalid_directory_and_continues() {
    let output = run_shell(
        "cd /invalid/rsh/path\n echo still_running\nexit\n"
    );

    assert!(stdout(&output).contains("still_running"));
}
