mod detection;
pub mod shell;
pub mod tools;

use crate::types::DetectedProvider;

pub use tools::{IdeCommand, TerminalCommand, VcsCommand};

pub struct Environment {
    pub shell: String,
    pub ide: IdeCommand,
    pub vcs: VcsCommand,
    pub terminal: TerminalCommand,
    pub providers: Vec<DetectedProvider>,
}

impl Environment {
    #[must_use]
    pub fn detect() -> Self {
        Self {
            shell: detection::detect_shell(),
            ide: detection::detect_ide(),
            vcs: detection::detect_vcs(),
            terminal: detection::detect_terminal(),
            providers: detection::detect_providers(),
        }
    }
}
