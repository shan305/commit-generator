/// Builds the prompt sent to the model.
///
/// The prompt instructs the model to follow the Conventional Commits
/// specification and output only the commit message with no surrounding
/// explanation or markdown.
///
/// # Arguments
///
/// * `diff`  - The staged diff text returned by `git diff --cached`.
/// * `hint`  - An optional free-text hint from the user, such as "fix" or
///             "refactor auth", appended to the instruction section.
pub fn build(diff: &str, hint: Option<&str>) -> String {
    let hint_line = match hint {
        Some(h) => format!("\nAdditional context from the author: {}\n", h),
        None    => String::new(),
    };

    format!(
        r#"You are a senior software engineer reviewing a Git diff.
Your task is to write a concise, accurate Git commit message for the changes shown.

Rules:
- Follow the Conventional Commits specification (https://www.conventionalcommits.org).
- Format: <type>(<optional scope>): <short description>
- Allowed types: feat, fix, refactor, test, docs, chore, perf, ci, build, style.
- The short description must be in the imperative mood and under 72 characters.
- Do not include bullet points, markdown, or any explanation.
- Output only the commit message. Nothing else.
{hint_line}
Git diff:
{diff}"#
    )
}
