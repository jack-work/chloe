use super::tools::{IdeCommand, TerminalCommand, VcsCommand};
use crate::types::{AgentProvider, DetectedProvider};
use std::path::PathBuf;
use std::process::Command;

#[must_use]
pub fn find_command(command: &str) -> Option<PathBuf> {
    #[cfg(unix)]
    let probe_command = "which";
    #[cfg(windows)]
    let probe_command = "where";

    let output = Command::new(probe_command).arg(command).output().ok()?;

    if !output.status.success() {
        return None;
    }

    let path_string = String::from_utf8_lossy(&output.stdout);
    let path = PathBuf::from(path_string.trim());
    path.exists().then_some(path)
}

fn command_is_available(command: &str) -> bool {
    Command::new(command)
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

#[must_use]
pub fn detect_shell() -> String {
    #[cfg(unix)]
    {
        std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string())
    }

    #[cfg(windows)]
    {
        // pwsh 7 is preferred: modern, cross-platform, better scripting support
        if command_is_available("pwsh") {
            return "pwsh".to_string();
        }

        "powershell".to_string()
    }
}

#[must_use]
pub fn detect_ide() -> IdeCommand {
    if command_is_available("cursor") {
        return IdeCommand::Cursor;
    }

    if command_is_available("code") {
        return IdeCommand::VSCode;
    }

    if command_is_available("webstorm") {
        return IdeCommand::WebStorm;
    }

    IdeCommand::Cursor
}

#[must_use]
pub fn detect_vcs() -> VcsCommand {
    if command_is_available("jj") {
        return VcsCommand::Jujutsu;
    }

    VcsCommand::Git
}

#[must_use]
pub fn detect_terminal() -> TerminalCommand {
    #[cfg(target_os = "macos")]
    {
        TerminalCommand::AppleTerminal
    }

    #[cfg(not(target_os = "macos"))]
    {
        TerminalCommand::Custom("explorer".to_string())
    }
}

#[must_use]
pub fn detect_providers() -> Vec<DetectedProvider> {
    AgentProvider::all()
        .iter()
        .filter_map(|provider| detect_provider(*provider))
        .collect()
}

fn detect_provider(provider: AgentProvider) -> Option<DetectedProvider> {
    let path = find_command(provider.command_name())?;
    Some(DetectedProvider { provider, path })
}
