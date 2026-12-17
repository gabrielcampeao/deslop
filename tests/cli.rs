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

#[test]
fn control_characters_in_output_are_escaped() {
    let directory = scratch("escape");
    let file = directory.join("a.rs");
    fs::write(&file, "fn a() {}\n// \u{1b}[31mred\n")
        .unwrap_or_else(|error| unreachable!("{error}"));
    let output = binary()
        .arg("check")
        .arg(&file)
        .output()
        .unwrap_or_else(|error| unreachable!("{error}"));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains('\u{1b}'));
    assert!(stdout.contains("\\u{1b}"));
}

#[cfg(unix)]
#[test]
fn symlinks_are_not_followed() {
    let directory = scratch("link");
    let outside = scratch("outside").join("x.md");
    fs::write(&outside, "We delve.\n").unwrap_or_else(|error| unreachable!("{error}"));
    std::os::unix::fs::symlink(&outside, directory.join("x.md"))
        .unwrap_or_else(|error| unreachable!("{error}"));
    let output = binary()
        .arg("check")
        .arg(&directory)
        .output()
        .unwrap_or_else(|error| unreachable!("{error}"));
    assert_eq!(output.status.code(), Some(0));
}

#[test]
fn check_json_prints_one_object_per_finding() {
    let directory = scratch("json");
    let dirty = directory.join("dirty.md");
    fs::write(&dirty, "We delve deeper.\nCertainly! Fine.\n")
        .unwrap_or_else(|error| unreachable!("{error}"));
    let run = binary()
        .args(["check", "--json"])
        .arg(&dirty)
        .output()
        .unwrap_or_else(|error| unreachable!("{error}"));
    assert_eq!(run.status.code(), Some(1));
    let text = String::from_utf8_lossy(&run.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("{\"path\":\""));
    assert!(lines[0].contains("dirty.md\","));
    let raw = dirty.display().to_string();
    let escaped = raw.replace('\\', "\\\\");
    assert!(lines[0].contains(&format!("{{\"path\":\"{escaped}\",")));
    assert!(lines[0].contains("\"line\":1,\"column\":4,\"category\":\"stock_phrase\""));
    assert!(lines[1].contains("\"category\":\"sycophancy\""));
    assert!(lines.iter().all(|line| line.ends_with('}')));
}

#[test]
fn check_json_prints_nothing_when_clean() {
    let directory = scratch("json_clean");
    let clean = directory.join("clean.md");
    fs::write(&clean, "We dig deeper.\n").unwrap_or_else(|error| unreachable!("{error}"));
    let run = binary()
        .args(["check", "--json"])
        .arg(&clean)
        .output()
        .unwrap_or_else(|error| unreachable!("{error}"));
    assert_eq!(run.status.code(), Some(0));
    assert_eq!(run.stdout, Vec::<u8>::new());
}

#[test]
fn check_json_escapes_c1_and_bidi_controls() {
    let directory = scratch("json_controls");
    let dirty = directory.join("a\u{9b}b\u{202e}c.md");
    fs::write(&dirty, "We delve deeper.\n").unwrap_or_else(|error| unreachable!("{error}"));
    let run = binary()
        .args(["check", "--json"])
        .arg(&dirty)
        .output()
        .unwrap_or_else(|error| unreachable!("{error}"));
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(!text.contains('\u{9b}'));
    assert!(!text.contains('\u{202e}'));
    assert!(text.contains("a\\u009bb\\u202ec.md"));
}

#[test]
fn check_text_escapes_bidi_overrides_in_paths() {
    let directory = scratch("text_bidi");
    let dirty = directory.join("a\u{202e}c.md");
    fs::write(&dirty, "We delve deeper.\n").unwrap_or_else(|error| unreachable!("{error}"));
    let run = binary()
        .arg("check")
        .arg(&dirty)
        .output()
        .unwrap_or_else(|error| unreachable!("{error}"));
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(!text.contains('\u{202e}'));
    assert!(text.contains("a\\u{202e}c.md"));
}
