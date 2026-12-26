//! Shell type detection

use std::env;

/// Supported shell types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellType {
    Bash,
    Zsh,
    PowerShell,
}

impl ShellType {
    /// Detect shell type from environment
    pub fn detect() -> Option<Self> {
        // Check $SHELL environment variable
        if let Ok(shell) = env::var("SHELL") {
            if shell.contains("zsh") {
                return Some(ShellType::Zsh);
            }
            if shell.contains("bash") {
                return Some(ShellType::Bash);
            }
            if shell.contains("pwsh") || shell.contains("powershell") {
                return Some(ShellType::PowerShell);
            }
        }

        // Check for PowerShell-specific environment variable
        if env::var("PSModulePath").is_ok() {
            return Some(ShellType::PowerShell);
        }

        // Check Windows default
        #[cfg(windows)]
        {
            if env::var("COMSPEC").is_ok() {
                // On Windows, check if PowerShell is available
                Some(ShellType::PowerShell)
            } else {
                None
            }
        }

        // Default to Bash on Unix-like systems
        #[cfg(unix)]
        {
            Some(ShellType::Bash)
        }

        #[cfg(not(any(unix, windows)))]
        None
    }

    /// Get shell name as string
    pub fn name(&self) -> &'static str {
        match self {
            ShellType::Bash => "bash",
            ShellType::Zsh => "zsh",
            ShellType::PowerShell => "pwsh",
        }
    }

    /// Key used in config.toml [files.<key>] sections.
    pub fn config_key(&self) -> &'static str {
        match self {
            ShellType::Bash => "bash",
            ShellType::Zsh => "zsh",
            ShellType::PowerShell => "powershell",
        }
    }
}

impl std::fmt::Display for ShellType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

impl std::str::FromStr for ShellType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "bash" => Ok(ShellType::Bash),
            "zsh" => Ok(ShellType::Zsh),
            "pwsh" | "powershell" => Ok(ShellType::PowerShell),
            _ => Err(format!("Unknown shell type: {}", s)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shell_type_name() {
        assert_eq!(ShellType::Bash.name(), "bash");
        assert_eq!(ShellType::Zsh.name(), "zsh");
        assert_eq!(ShellType::PowerShell.name(), "pwsh");
    }

    #[test]
    fn test_shell_type_from_str() {
        assert_eq!("bash".parse::<ShellType>().unwrap(), ShellType::Bash);
        assert_eq!("zsh".parse::<ShellType>().unwrap(), ShellType::Zsh);
        assert_eq!("pwsh".parse::<ShellType>().unwrap(), ShellType::PowerShell);
        assert_eq!(
            "powershell".parse::<ShellType>().unwrap(),
            ShellType::PowerShell
        );
    }
}
