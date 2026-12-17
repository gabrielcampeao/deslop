use std::fmt::{self, Write as _};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use deslop::code::{self, Language};
use deslop::finding::Finding;
use deslop::humanize::humanize;
use deslop::image::{self, ImageError};
use deslop::{svg, text, ui};

const USAGE: &str = "deslop finds and removes AI slop markers

usage:
  deslop check <path>...           report findings, exit 1 when any are found
  deslop check --json <path>...    one JSON object per finding, for CI and agents
  deslop humanize [--write] <path> rewrite prose, print it or write it back
  deslop humanize -                read prose from stdin, print the result
  deslop strip <path>...           remove metadata from SVG, PNG and JPEG in place
  deslop help                      show this text
  deslop version                   show the version

check reads .md .markdown .txt .rst as prose, source files by extension,
.html .htm .vue .svelte plus the UI side of .css .jsx .tsx as interfaces,
.svg as vector images and .png .jpg .jpeg as raster images.
Directories are walked, skipping .git, target and node_modules.";

const SKIPPED_DIRECTORIES: &[&str] = &[".git", "target", "node_modules"];

#[derive(Debug)]
enum CliError {
    Usage(String),
    Io(PathBuf, io::Error),
    Image(PathBuf, ImageError),
}

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) => write!(formatter, "{message}\n\n{USAGE}"),
            Self::Io(path, error) => write!(formatter, "{}: {error}", path.display()),
            Self::Image(path, error) => write!(formatter, "{}: {error}", path.display()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Prose,
    Source(Language),
    Markup,
    Vector,
    Raster,
}

fn kind_of(path: &Path) -> Option<Kind> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        "md" | "markdown" | "txt" | "rst" => Some(Kind::Prose),
        "svg" => Some(Kind::Vector),
        "png" | "jpg" | "jpeg" => Some(Kind::Raster),
        "html" | "htm" | "vue" | "svelte" => Some(Kind::Markup),
        _ => Language::from_path(path).map(Kind::Source),
    }
}

fn is_interface(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "css" | "scss" | "less" | "jsx" | "tsx"
            )
        })
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match run(&arguments) {
        Ok(code) => code,
        Err(error) => {
            let _ = writeln!(io::stderr(), "deslop: {error}");
            ExitCode::from(2)
        }
    }
}

fn run(arguments: &[String]) -> Result<ExitCode, CliError> {
    let Some((command, rest)) = arguments.split_first() else {
        return Err(CliError::Usage(String::from("missing command")));
    };
    match command.as_str() {
        "check" => match rest.split_first() {
            Some((flag, paths)) if flag == "--json" => check(paths, true),
            _ => check(rest, false),
        },
        "humanize" => humanize_command(rest),
        "strip" => strip(rest),
        "help" | "--help" | "-h" => {
            print(USAGE);
            Ok(ExitCode::SUCCESS)
        }
        "version" | "--version" | "-V" => {
            print(&format!("deslop {}", env!("CARGO_PKG_VERSION")));
            Ok(ExitCode::SUCCESS)
        }
        other => Err(CliError::Usage(format!("unknown command \"{other}\""))),
    }
}

fn print(message: &str) {
    let _ = writeln!(io::stdout(), "{message}");
}

fn collect(paths: &[String]) -> Result<Vec<PathBuf>, CliError> {
    if paths.is_empty() {
        return Err(CliError::Usage(String::from("missing path")));
    }
    let mut files = Vec::new();
    for path in paths {
        walk(Path::new(path), &mut files)?;
    }
    files.sort();
    Ok(files)
}

fn walk(path: &Path, files: &mut Vec<PathBuf>) -> Result<(), CliError> {
    let metadata =
        fs::symlink_metadata(path).map_err(|error| CliError::Io(path.to_path_buf(), error))?;
    if metadata.file_type().is_symlink() {
        return Ok(());
    }
    if metadata.is_file() {
        files.push(path.to_path_buf());
        return Ok(());
    }
    let entries = fs::read_dir(path).map_err(|error| CliError::Io(path.to_path_buf(), error))?;
    for entry in entries {
        let entry = entry.map_err(|error| CliError::Io(path.to_path_buf(), error))?;
        let child = entry.path();
        let skipped = child
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| SKIPPED_DIRECTORIES.contains(&name));
        if skipped {
            continue;
        }
        let file_type = entry
            .file_type()
            .map_err(|error| CliError::Io(child.clone(), error))?;
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            walk(&child, files)?;
        } else if kind_of(&child).is_some() {
            files.push(child);
        }
    }
    Ok(())
}

fn read_text(path: &Path) -> Result<String, CliError> {
    fs::read_to_string(path).map_err(|error| CliError::Io(path.to_path_buf(), error))
}

fn findings_for(path: &Path) -> Result<Vec<Finding>, CliError> {
    match kind_of(path) {
        Some(Kind::Prose) => Ok(text::check(&read_text(path)?).findings),
        Some(Kind::Source(language)) => {
            let source = read_text(path)?;
            let mut findings = code::check(&source, language);
            if is_interface(path) {
                findings.extend(ui::check(&source));
                findings.sort_by_key(|finding| (finding.line, finding.column));
            }
            Ok(findings)
        }
        Some(Kind::Markup) => Ok(ui::check(&read_text(path)?)),
        Some(Kind::Vector) => Ok(svg::check(&read_text(path)?)),
        Some(Kind::Raster) => {
            let bytes = fs::read(path).map_err(|error| CliError::Io(path.to_path_buf(), error))?;
            let stripped =
                image::strip(&bytes).map_err(|error| CliError::Image(path.to_path_buf(), error))?;
            Ok(stripped
                .removed
                .into_iter()
                .map(|block| {
                    Finding::new(
                        deslop::finding::Category::Metadata,
                        1,
                        1,
                        block,
                        "run deslop strip",
                    )
                })
                .collect())
        }
        None => Err(CliError::Usage(format!(
            "unsupported file type: {}",
            path.display()
        ))),
    }
}

fn check(paths: &[String], json: bool) -> Result<ExitCode, CliError> {
    let files = collect(paths)?;
    let mut total = 0;
    let mut stdout = io::stdout().lock();
    for file in &files {
        for finding in findings_for(file)? {
            total += 1;
            let line = if json {
                json_line(&file.display().to_string(), &finding)
            } else {
                printable(&format!("{}:{finding}", file.display()))
            };
            let _ = writeln!(stdout, "{line}");
        }
    }
    if !json {
        let noun = if files.len() == 1 { "file" } else { "files" };
        let _ = writeln!(stdout, "{total} findings in {} {noun}", files.len());
    }
    Ok(if total == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn json_line(path: &str, finding: &Finding) -> String {
    format!(
        "{{\"path\":{},\"line\":{},\"column\":{},\"category\":\"{}\",\"snippet\":{},\"advice\":{}}}",
        json_string(path),
        finding.line,
        finding.column,
        finding.category,
        json_string(&finding.snippet),
        json_string(&finding.advice)
    )
}

fn json_string(text: &str) -> String {
    let mut output = String::with_capacity(text.len() + 2);
    output.push('"');
    for character in text.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            control if is_unsafe_to_print(control) => {
                let _ = write!(output, "\\u{:04x}", u32::from(control));
            }
            other => output.push(other),
        }
    }
    output.push('"');
    output
}

fn humanize_command(arguments: &[String]) -> Result<ExitCode, CliError> {
    let (write, target) = match arguments {
        [flag, path] if flag == "--write" => (true, path),
        [path] => (false, path),
        _ => {
            return Err(CliError::Usage(String::from(
                "humanize takes one path, or --write and one path",
            )))
        }
    };
    if target == "-" {
        if write {
            return Err(CliError::Usage(String::from("--write needs a file path")));
        }
        let mut input = String::new();
        io::stdin()
            .read_to_string(&mut input)
            .map_err(|error| CliError::Io(PathBuf::from("stdin"), error))?;
        let _ = io::stdout().write_all(humanize(&input).as_bytes());
        return Ok(ExitCode::SUCCESS);
    }
    let path = Path::new(target);
    let output = humanize(&read_text(path)?);
    if write {
        replace_file(path, output.as_bytes())?;
    } else {
        let _ = io::stdout().write_all(output.as_bytes());
    }
    Ok(ExitCode::SUCCESS)
}

fn strip(paths: &[String]) -> Result<ExitCode, CliError> {
    let files = collect(paths)?;
    let mut stdout = io::stdout().lock();
    for file in &files {
        let summary = match kind_of(file) {
            Some(Kind::Vector) => {
                let before = read_text(file)?;
                let after = svg::strip(&before);
                let changed = before != after;
                replace_file(file, after.as_bytes())?;
                if changed {
                    String::from("metadata removed")
                } else {
                    String::from("already clean")
                }
            }
            Some(Kind::Raster) => {
                let bytes = fs::read(file).map_err(|error| CliError::Io(file.clone(), error))?;
                let stripped =
                    image::strip(&bytes).map_err(|error| CliError::Image(file.clone(), error))?;
                replace_file(file, &stripped.bytes)?;
                if stripped.removed.is_empty() {
                    String::from("already clean")
                } else {
                    format!("removed {}", stripped.removed.join(", "))
                }
            }
            _ => continue,
        };
        let line = format!("{}: {summary}", file.display());
        let _ = writeln!(stdout, "{}", printable(&line));
    }
    Ok(ExitCode::SUCCESS)
}

fn is_unsafe_to_print(character: char) -> bool {
    character.is_control() || matches!(character, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

fn printable(text: &str) -> String {
    text.chars()
        .flat_map(|character| {
            let escape = character != '\t' && is_unsafe_to_print(character);
            let shown: Vec<char> = if escape {
                character.escape_default().collect()
            } else {
                vec![character]
            };
            shown
        })
        .collect()
}

fn replace_file(path: &Path, contents: &[u8]) -> Result<(), CliError> {
    let io_error = |error| CliError::Io(path.to_path_buf(), error);
    let permissions = fs::metadata(path).map_err(io_error)?.permissions();
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let (temporary, mut handle) = create_temporary(path, &name)?;
    let written = handle
        .write_all(contents)
        .and_then(|()| handle.sync_all())
        .and_then(|()| fs::set_permissions(&temporary, permissions));
    drop(handle);
    let result = written.and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result.map_err(io_error)
}

fn create_temporary(path: &Path, name: &str) -> Result<(PathBuf, fs::File), CliError> {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    for attempt in 0..64_u32 {
        let candidate = path.with_file_name(format!(
            ".{name}.deslop.{}.{seed:x}.{attempt}",
            std::process::id()
        ));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(handle) => return Ok((candidate, handle)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(CliError::Io(candidate, error)),
        }
    }
    Err(CliError::Io(
        path.to_path_buf(),
        io::Error::new(io::ErrorKind::AlreadyExists, "no free temporary name"),
    ))
}
