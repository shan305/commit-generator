mod cli;
mod diff;
mod ollama;
mod prompt;

use anyhow::Result;
use cli::Args;
use clap::Parser;

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let diff = diff::staged(&args.diff_context_lines)?;

    if diff.trim().is_empty() {
        eprintln!("No staged changes found. Stage your changes with `git add` first.");
        std::process::exit(1);
    }

    if args.show_diff {
        println!("--- Staged diff ---\n{}\n---\n", diff);
    }

    let prompt = prompt::build(&diff, args.hint.as_deref());

    println!(
        "Generating commit message using model `{}`...\n",
        args.model
    );

    let message = ollama::generate(&args.ollama_url, &args.model, &prompt, args.stream).await?;

    println!("{}", message.trim());

    Ok(())
}
