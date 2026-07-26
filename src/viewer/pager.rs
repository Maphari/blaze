//! Paging support for the blaze file viewer.
//!
//! Spawns `less` (or a custom pager) and pipes output to it,
//! matching `bat`'s smart paging behavior.

use anyhow::Result;
use std::io::Write;
use std::process::{Child, Command, Stdio};

/// Manages a pager subprocess (e.g., `less` or a custom pager).
pub struct Pager {
    child: Child,
    stdin: std::process::ChildStdin,
}

impl Pager {
    /// Spawn a pager process. Uses `less` with bat-compatible flags by default,
    /// or a custom pager command if provided.
    pub fn spawn(custom_pager: Option<&str>) -> Result<Self> {
        if let Some(cmd_str) = custom_pager {
            let parts: Vec<&str> = cmd_str.split_whitespace().collect();
            if parts.is_empty() {
                anyhow::bail!("Empty pager command");
            }
            let mut cmd = Command::new(parts[0]);
            if parts.len() > 1 {
                cmd.args(&parts[1..]);
            }
            return Self::spawn_command(cmd);
        }

        let mut cmd = Command::new("less");
        cmd.args([
            "--RAW-CONTROL-CHARS",
            "--quit-if-one-screen",
            "--no-init",
            "--ignore-case",
        ]);
        Self::spawn_command(cmd)
    }

    fn spawn_command(mut cmd: Command) -> Result<Self> {
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit());

        let mut child = cmd.spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                anyhow::anyhow!("Pager not found. Use --paging=never to disable paging.")
            } else {
                anyhow::anyhow!("Failed to spawn pager: {e}")
            }
        })?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| anyhow::anyhow!("Failed to capture pager stdin"))?;

        Ok(Pager { child, stdin })
    }

    /// Write content to the pager's stdin.
    pub fn write(&self, data: &[u8]) -> Result<()> {
        let mut stdin = &self.stdin;
        stdin
            .write_all(data)
            .map_err(|e| anyhow::anyhow!("Failed to write to pager: {e}"))
    }

    /// Wait for the pager process to exit.
    pub fn wait(mut self) -> Result<()> {
        drop(self.stdin);
        self.child
            .wait()
            .map_err(|e| anyhow::anyhow!("Failed to wait for pager: {e}"))?;
        Ok(())
    }
}
