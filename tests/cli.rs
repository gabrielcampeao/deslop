use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_deslop"))
}

fn scratch(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("deslop_cli_{}_{name}", std::process::id()));
    fs::create_dir_all(&directory).unwrap_or_else(|error| unreachable!("{error}"));
    directory
}

#[test]
fn check_exits_one_on_slop_and_zero_when_clean() {
    let directory = scratch("check");
    let dirty = directory.join("dirty.md");
    let clean = directory.join("clean.md");
    fs::write(&dirty, "We delve deeper.\n").unwrap_or_else(|error| unreachable!("{error}"));
    fs::write(&clean, "We dig deeper.\n").unwrap_or_else(|error| unreachable!("{error}"));
    let dirty_run = binary()
        .arg("check")
        .arg(&dirty)
        .output()
        .unwrap_or_else(|error| unreachable!("{error}"));
    let clean_run = binary()
        .arg("check")
        .arg(&clean)
        .output()
        .unwrap_or_else(|error| unreachable!("{error}"));
    assert_eq!(dirty_run.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&dirty_run.stdout).contains("stock_phrase"));
    assert_eq!(clean_run.status.code(), Some(0));
}

#[test]
fn humanize_reads_stdin() {
    let mut child = binary()
        .args(["humanize", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| unreachable!("{error}"));
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(b"Moreover, it works.\n")
            .unwrap_or_else(|error| unreachable!("{error}"));
    }
    let output = child
        .wait_with_output()
        .unwrap_or_else(|error| unreachable!("{error}"));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "Also, it works.\n");
}

#[test]
fn humanize_write_updates_the_file() {
    let directory = scratch("write");
    let file = directory.join("note.txt");
    fs::write(&file, "A robust plan.\n").unwrap_or_else(|error| unreachable!("{error}"));
    let status = binary()
        .args(["humanize", "--write"])
        .arg(&file)
        .status()
        .unwrap_or_else(|error| unreachable!("{error}"));
    assert!(status.success());
    assert_eq!(
        fs::read_to_string(&file).unwrap_or_default(),
        "A solid plan.\n"
    );
}

#[test]
fn unknown_command_exits_two() {
    let output = binary()
        .arg("polish")
        .output()
        .unwrap_or_else(|error| unreachable!("{error}"));
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn version_prints_crate_version() {
    let output = binary()
        .arg("version")
        .output()
        .unwrap_or_else(|error| unreachable!("{error}"));
    assert!(String::from_utf8_lossy(&output.stdout).contains(env!("CARGO_PKG_VERSION")));
}
