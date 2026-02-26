use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IdeCommand {
    Cursor,
    VSCode,
    WebStorm,
    Custom(String),
}

impl IdeCommand {
    #[must_use]
    pub fn command_name(&self) -> &str {
        match self {
            Self::Cursor => "cursor",
            Self::VSCode => "code",
            Self::WebStorm => "webstorm",
            Self::Custom(command) => command,
        }
    }

    #[must_use]
    pub fn display_name(&self) -> &str {
        match self {
            Self::Cursor => "Cursor",
            Self::VSCode => "VS Code",
            Self::WebStorm => "WebStorm",
            Self::Custom(command) => command,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TerminalCommand {
    AppleTerminal,
    ITerm2,
    Custom(String),
}

impl TerminalCommand {
    pub fn open_at_path(&self, path: &std::path::Path) -> std::io::Result<()> {
        match self {
            Self::AppleTerminal => {
                let script = format!(
                    "tell application \"Terminal\"\n    \
                     do script \"cd '{}'\"\n    \
                     activate\n\
                     end tell",
                    path.display()
                );
                std::process::Command::new("osascript")
                    .arg("-e")
                    .arg(script)
                    .spawn()?;
            }
            Self::ITerm2 => {
                let script = format!(
                    "tell application \"iTerm\"\n    \
                     create window with default profile\n    \
                     tell current session of current window\n        \
                     write text \"cd '{}'\"\n    \
                     end tell\n    \
                     activate\n\
                     end tell",
                    path.display()
                );
                std::process::Command::new("osascript")
                    .arg("-e")
                    .arg(script)
                    .spawn()?;
            }
            Self::Custom(command) => {
                std::process::Command::new(command).arg(path).spawn()?;
            }
        }
        Ok(())
    }

    #[must_use]
    pub fn display_name(&self) -> &str {
        match self {
            Self::AppleTerminal => "Apple Terminal",
            Self::ITerm2 => "iTerm2",
            Self::Custom(command) => command,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub enum VcsCommand {
    #[default]
    Git,
    Jujutsu,
}

impl VcsCommand {
    #[must_use]
    pub const fn command_name(&self) -> &str {
        match self {
            Self::Git => "git",
            Self::Jujutsu => "jj",
        }
    }

    #[must_use]
    pub const fn display_name(&self) -> &str {
        match self {
            Self::Git => "Git",
            Self::Jujutsu => "Jujutsu (jj)",
        }
    }

    #[must_use]
    pub const fn workspace_term(&self) -> &str {
        match self {
            Self::Git => "Worktree",
            Self::Jujutsu => "Workspace",
        }
    }

    #[must_use]
    pub const fn workspace_term_plural(&self) -> &str {
        match self {
            Self::Git => "Worktrees",
            Self::Jujutsu => "Workspaces",
        }
    }

    #[must_use]
    pub const fn full_title(&self) -> &str {
        match self {
            Self::Git => "Git Worktrees",
            Self::Jujutsu => "Jujutsu Workspaces",
        }
    }

    #[must_use]
    pub const fn description(&self) -> &str {
        match self {
            Self::Git => "Isolated working directories for parallel development",
            Self::Jujutsu => "Isolated workspaces for parallel development",
        }
    }
}
