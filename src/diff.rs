use anyhow::{Context, Result};
use std::process::Command;

/// Returns the unified diff of all staged changes in the current repository.
///
/// Runs `git diff --cached --unified=<context_lines>` and captures stdout.
/// Returns an error if:
/// - The current directory is not inside a Git repository.
/// - There is no `git` binary available on PATH.
/// - The Git process exits with a non-zero status.
///
/// # Arguments
///
/// * `context_lines` - Number of unified diff context lines to include.
///   Passed directly to the `-U` flag. Higher values give the model more
///   surrounding context at the cost of a larger prompt.
pub fn staged(context_lines: &u8) -> Result<String> {
    let output = Command::new("git")
        .args([
            "diff",
            "--cached",
            &format!("--unified={}", context_lines),
        ])
        .output()
        .context("Failed to run `git diff`. Is git installed and are you inside a repository?")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("git diff exited with error: {}", stderr.trim());
    }

    let diff = String::from_utf8(output.stdout)
        .context("git diff output contained invalid UTF-8")?;

    Ok(diff)
}
