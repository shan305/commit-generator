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
        Some(h) => format!("\nAuthor hint: {}\n", h),
        None    => String::new(),
    };

    format!(
        r#"You are a Git commit message generator.

Output a single Git commit message in this exact format:
<type>(<scope>): <description>

Where type is one of: feat, fix, refactor, test, docs, chore, perf, ci, build, style.
Scope is optional. Description is under 72 characters, imperative mood.

Do not write any explanation. Do not use bullet points. Do not use markdown.
Output the commit message only. One line. Nothing else.
{hint_line}
Diff:
{diff}"#
    )
}
