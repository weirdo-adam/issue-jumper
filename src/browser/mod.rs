use std::path::PathBuf;
use std::process::Command;

use crate::error::{IssueJumperError, Result};

mod platform;

pub fn open_url(url: &str) -> Result<()> {
    let mut runner = run_browser_command;
    open_url_with(url, &mut runner)
}

pub fn open_url_via_rex(url: &str, client: Option<&str>) -> Result<()> {
    let mut runner = run_browser_command;
    open_url_via_rex_with(url, client, &mut runner)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BrowserCommand {
    program: &'static str,
    args: Vec<String>,
}

fn open_url_with(
    url: &str,
    run: &mut dyn for<'a> FnMut(&'a BrowserCommand) -> std::io::Result<std::process::ExitStatus>,
) -> Result<()> {
    let command = BrowserCommand::new(url);
    run_open_command(url, &command, run)
}

fn open_url_via_rex_with(
    url: &str,
    client: Option<&str>,
    run: &mut dyn for<'a> FnMut(&'a BrowserCommand) -> std::io::Result<std::process::ExitStatus>,
) -> Result<()> {
    let command = BrowserCommand::for_rex(url, client);
    run_open_command(url, &command, run)
}

fn run_open_command(
    url: &str,
    command: &BrowserCommand,
    run: &mut dyn for<'a> FnMut(&'a BrowserCommand) -> std::io::Result<std::process::ExitStatus>,
) -> Result<()> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(IssueJumperError::BrowserOpenFailed(format!(
            "Refusing to open non-http URL: {url}"
        )));
    }

    match run(command) {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(IssueJumperError::BrowserOpenFailed(format!(
            "URL: {url}; opener exit status: {status}"
        ))),
        Err(err) => Err(IssueJumperError::BrowserOpenFailed(format!(
            "URL: {url}; {err}"
        ))),
    }
}

impl BrowserCommand {
    fn new(url: &str) -> Self {
        platform::command(url)
    }

    fn for_rex(url: &str, client: Option<&str>) -> Self {
        let mut args = Vec::new();
        if let Some(client) = client {
            args.push("-C".to_string());
            args.push(client.to_string());
        }
        args.push("open".to_string());
        args.push(url.to_string());
        Self {
            program: "rex",
            args,
        }
    }
}

fn run_browser_command(command: &BrowserCommand) -> std::io::Result<std::process::ExitStatus> {
    let mut cmd = Command::new(command.program);
    cmd.args(&command.args);
    if command.program == "rex" {
        if let Some(path) = path_with_rex() {
            cmd.env("PATH", path);
        }
    }
    cmd.status()
}

/// Directories that hold a `rex` executable the current `PATH` may miss. An
/// action in the Rex configuration file runs with the server's own `PATH`,
/// which holds neither the server's bin directory nor Homebrew.
fn rex_bin_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = std::env::var_os("REX_BIN_DIR") {
        dirs.push(PathBuf::from(dir));
    }
    if let Some(app) = std::env::var_os("REX_APP") {
        dirs.push(PathBuf::from(app).join("Contents/Helpers/Rex Server.rex/Contents/MacOS"));
    }
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(
            PathBuf::from(home).join(
                "Library/Application Support/com.superlogical.rex/RexServer/Versions/Current/Rex Server.app/Contents/MacOS",
            ),
        );
    }
    dirs.push(PathBuf::from(
        "/Applications/Rex.app/Contents/Helpers/Rex Server.rex/Contents/MacOS",
    ));
    dirs.push(PathBuf::from("/opt/homebrew/bin"));
    dirs.push(PathBuf::from("/usr/local/bin"));
    dirs
}

/// The inherited `PATH` with every directory that holds a `rex` executable
/// added, or `None` when `PATH` already finds one.
fn path_with_rex() -> Option<std::ffi::OsString> {
    let current = std::env::var_os("PATH").unwrap_or_default();
    let existing: Vec<PathBuf> = std::env::split_paths(&current).collect();
    if existing.iter().any(|dir| dir.join("rex").is_file()) {
        return None;
    }
    let mut parts = existing;
    let mut added = false;
    for dir in rex_bin_dirs() {
        if dir.join("rex").is_file() && !parts.contains(&dir) {
            parts.push(dir);
            added = true;
        }
    }
    if !added {
        return None;
    }
    std::env::join_paths(parts).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    #[cfg(unix)]
    fn exit_status(code: i32) -> std::process::ExitStatus {
        use std::os::unix::process::ExitStatusExt;
        std::process::ExitStatus::from_raw(code << 8)
    }

    #[cfg(windows)]
    fn exit_status(code: u32) -> std::process::ExitStatus {
        use std::os::windows::process::ExitStatusExt;
        std::process::ExitStatus::from_raw(code)
    }

    fn successful_opener(_: &BrowserCommand) -> io::Result<std::process::ExitStatus> {
        Ok(exit_status(0))
    }

    fn failing_opener(_: &BrowserCommand) -> io::Result<std::process::ExitStatus> {
        Ok(exit_status(1))
    }

    fn missing_opener(_: &BrowserCommand) -> io::Result<std::process::ExitStatus> {
        Err(io::Error::new(io::ErrorKind::NotFound, "missing opener"))
    }

    #[test]
    fn rejects_non_http_urls() {
        let err = open_url("file:///tmp/x").unwrap_err();
        assert!(
            matches!(err, IssueJumperError::BrowserOpenFailed(message) if message.contains("non-http"))
        );
    }

    #[test]
    fn builds_platform_command_and_handles_success() {
        let mut seen = None;
        let mut runner = |command: &BrowserCommand| {
            seen = Some(command.clone());
            Ok(exit_status(0))
        };
        open_url_with("https://example.com/issue/1", &mut runner).unwrap();

        let command = seen.unwrap();
        assert_eq!(command.program, EXPECTED_PROGRAM);
        assert!(
            command
                .args
                .iter()
                .any(|arg| arg == "https://example.com/issue/1")
        );
    }

    #[test]
    fn builds_rex_open_command_without_client() {
        let mut seen = None;
        let mut runner = |command: &BrowserCommand| {
            seen = Some(command.clone());
            Ok(exit_status(0))
        };
        open_url_via_rex_with("https://example.com/issue/1", None, &mut runner).unwrap();

        let command = seen.unwrap();
        assert_eq!(command.program, "rex");
        assert_eq!(
            command.args,
            vec![
                "open".to_string(),
                "https://example.com/issue/1".to_string()
            ]
        );
    }

    #[test]
    fn passes_client_to_rex_open_command() {
        let mut seen = None;
        let mut runner = |command: &BrowserCommand| {
            seen = Some(command.clone());
            Ok(exit_status(0))
        };
        open_url_via_rex_with("https://example.com/issue/1", Some("macbook"), &mut runner).unwrap();

        let command = seen.unwrap();
        assert_eq!(command.program, "rex");
        assert_eq!(
            command.args,
            vec![
                "-C".to_string(),
                "macbook".to_string(),
                "open".to_string(),
                "https://example.com/issue/1".to_string(),
            ]
        );
    }

    #[test]
    fn rex_opener_rejects_non_http_urls() {
        let err = open_url_via_rex("file:///tmp/x", None).unwrap_err();
        assert!(
            matches!(err, IssueJumperError::BrowserOpenFailed(message) if message.contains("non-http"))
        );
    }

    #[test]
    fn accepts_http_urls() {
        let mut runner = successful_opener;
        open_url_with("http://example.com/issue/1", &mut runner).unwrap();
    }

    #[test]
    fn reports_non_zero_opener_status() {
        let mut runner = failing_opener;
        let err = open_url_with("https://example.com", &mut runner).unwrap_err();
        assert!(
            matches!(err, IssueJumperError::BrowserOpenFailed(message) if message.contains("exit status"))
        );
    }

    #[test]
    fn reports_opener_io_error() {
        let mut runner = missing_opener;
        let err = open_url_with("https://example.com", &mut runner).unwrap_err();
        assert!(
            matches!(err, IssueJumperError::BrowserOpenFailed(message) if message.contains("missing opener"))
        );
    }

    #[test]
    fn runs_browser_command() {
        #[cfg(target_os = "windows")]
        let command = BrowserCommand {
            program: "cmd",
            args: vec![
                "/C".to_string(),
                "exit".to_string(),
                "/B".to_string(),
                "0".to_string(),
            ],
        };

        #[cfg(not(target_os = "windows"))]
        let command = BrowserCommand {
            program: "true",
            args: Vec::new(),
        };

        assert!(run_browser_command(&command).unwrap().success());
    }

    #[test]
    fn keeps_rex_program_for_commands() {
        let command = BrowserCommand::for_rex("https://example.com/issue/1", None);
        assert_eq!(command.program, "rex");
    }

    #[cfg(target_os = "macos")]
    const EXPECTED_PROGRAM: &str = "open";

    #[cfg(target_os = "windows")]
    const EXPECTED_PROGRAM: &str = "cmd";

    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    const EXPECTED_PROGRAM: &str = "xdg-open";
}
