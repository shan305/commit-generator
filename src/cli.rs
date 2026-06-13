use clap::Parser;

/// Generate a Git commit message from staged changes using a local Ollama model.
///
/// Requires Ollama to be running locally and a model to be pulled.
/// Default model: llama3.2
///
/// Examples:
///   git-ai-commit
///   git-ai-commit --model mistral
///   git-ai-commit --hint "fix auth bug"
///   git-ai-commit --stream
#[derive(Parser, Debug)]
#[command(
    name        = "git-ai-commit",
    version     = "0.1.0",
    author      = "Zeeshan Ali",
    about       = "Generate Git commit messages from staged diffs using a local Ollama model",
    long_about  = None
)]
pub struct Args {
    /// Ollama model to use for generation.
    ///
    /// The model must already be pulled via `ollama pull <model>`.
    #[arg(
        short = 'm',
        long  = "model",
        default_value = "qwen2.5-coder:7b",
        env   = "GIT_AI_COMMIT_MODEL"
    )]
    pub model: String,

    /// Base URL of the Ollama HTTP API.
    ///
    /// Override if Ollama is running on a non-default port or remote host.
    #[arg(
        short = 'u',
        long  = "ollama-url",
        default_value = "http://localhost:11434",
        env   = "OLLAMA_URL"
    )]
    pub ollama_url: String,

    /// Optional hint included in the prompt to guide tone or scope.
    ///
    /// Example: "fix", "refactor auth", "breaking change"
    #[arg(short = 'H', long = "hint")]
    pub hint: Option<String>,

    /// Number of context lines included in the diff output.
    ///
    /// Increasing this gives the model more context at the cost of a larger prompt.
    #[arg(
        short = 'c',
        long  = "context-lines",
        default_value_t = 5
    )]
    pub diff_context_lines: u8,

    /// Print the staged diff before sending it to the model.
    #[arg(long = "show-diff")]
    pub show_diff: bool,

    /// Stream the model response token by token as it is generated.
    ///
    /// Without this flag the tool waits for the full response before printing.
    #[arg(short = 's', long = "stream")]
    pub stream: bool,
}
