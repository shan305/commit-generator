# git-ai-commit

A CLI tool that reads your staged Git diff and generates a commit message
using a local Ollama model. No API keys. No internet. No per-token cost.

## Requirements

- Rust 1.75+
- [Ollama](https://ollama.ai) installed and running
- At least one model pulled, e.g. `ollama pull llama3.2`

## Installation

```bash
git clone https://github.com/zeeshanali/git-ai-commit
cd git-ai-commit
cargo install --path .
```

## Usage

Stage your changes, then run:

```bash
git add .
git-ai-commit
```

### Options

```
  -m, --model <MODEL>          Ollama model to use [default: llama3.2]
  -u, --ollama-url <URL>       Ollama server URL [default: http://localhost:11434]
  -H, --hint <HINT>            Optional hint to guide the model
  -c, --context-lines <N>      Diff context lines [default: 5]
      --show-diff              Print the diff before generating
  -s, --stream                 Stream output token by token
  -h, --help                   Print help
  -V, --version                Print version
```

### Environment Variables

| Variable                | Default                    | Description              |
|-------------------------|----------------------------|--------------------------|
| `GIT_AI_COMMIT_MODEL`   | `llama3.2`                 | Default model            |
| `OLLAMA_URL`            | `http://localhost:11434`   | Ollama server base URL   |

### Examples

```bash
# Default: llama3.2 with no hint
git-ai-commit

# Use a different model
git-ai-commit --model mistral

# Give the model a hint
git-ai-commit --hint "fix JWT expiry bug"

# Stream tokens as they arrive
git-ai-commit --stream

# Inspect the diff being sent
git-ai-commit --show-diff
```

### Example output

```
feat(auth): add token expiry validation to JWT middleware
```

## How it works

1. Runs `git diff --cached` to capture staged changes.
2. Builds a prompt instructing the model to follow the
   [Conventional Commits](https://www.conventionalcommits.org) specification.
3. Sends the prompt to Ollama's `/api/generate` endpoint over HTTP.
4. Prints the generated commit message.

The entire pipeline is async using Tokio. Streaming mode uses
`reqwest`'s byte stream and prints each token as it arrives.

## Project structure

```
src/
  main.rs     Entry point: wires CLI args, diff, prompt, and Ollama together
  cli.rs      Clap argument definitions
  diff.rs     Runs git diff --cached and returns the output
  prompt.rs   Builds the prompt string sent to the model
  ollama.rs   Async HTTP client for the Ollama generate API
```
