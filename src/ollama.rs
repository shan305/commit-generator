use anyhow::{Context, Result};
use futures_util::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};

/// Request body for the Ollama `/api/generate` endpoint.
#[derive(Debug, Serialize)]
struct GenerateRequest<'a> {
    /// Model identifier, e.g. "llama3.2" or "mistral".
    model:  &'a str,
    /// The full prompt text.
    prompt: &'a str,
    /// Whether the response should be streamed as newline-delimited JSON.
    stream: bool,
}

/// A single chunk returned by the Ollama streaming API.
///
/// When `done` is true this is the final chunk. The `response` field in the
/// final chunk is empty; all text has been delivered in earlier chunks.
#[derive(Debug, Deserialize)]
struct StreamChunk {
    response: String,
    done:     bool,
}

/// A complete non-streaming response from the Ollama API.
#[derive(Debug, Deserialize)]
struct CompleteResponse {
    response: String,
}

/// Sends a generation request to the Ollama HTTP API and returns the full
/// generated text.
///
/// When `stream` is true the response is printed to stdout token by token
/// as each chunk arrives. The accumulated text is returned regardless.
///
/// When `stream` is false the function blocks until the complete response
/// is available and returns it without printing.
///
/// # Arguments
///
/// * `base_url` - Base URL of the Ollama server, e.g. "http://localhost:11434".
/// * `model`    - Model name as registered in Ollama.
/// * `prompt`   - The fully assembled prompt string.
/// * `stream`   - Whether to use streaming mode.
///
/// # Errors
///
/// Returns an error if:
/// - The Ollama server is not reachable at `base_url`.
/// - The HTTP response has a non-2xx status code.
/// - A streaming chunk cannot be deserialized.
/// - The response body contains invalid UTF-8.
pub async fn generate(
    base_url: &str,
    model:    &str,
    prompt:   &str,
    stream:   bool,
) -> Result<String> {
    let url    = format!("{}/api/generate", base_url.trim_end_matches('/'));
    let client = Client::new();

    let body = GenerateRequest { model, prompt, stream };

    let response = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .with_context(|| {
            format!(
                "Could not reach Ollama at {}. \
                 Ensure Ollama is running (`ollama serve`) and the URL is correct.",
                base_url
            )
        })?;

    if !response.status().is_success() {
        let status = response.status();
        let body   = response.text().await.unwrap_or_default();
        anyhow::bail!(
            "Ollama returned HTTP {}: {}",
            status,
            body.trim()
        );
    }

    if stream {
        collect_stream(response).await
    } else {
        collect_complete(response).await
    }
}

/// Reads a non-streaming Ollama response and returns the `response` field.
async fn collect_complete(response: reqwest::Response) -> Result<String> {
    let parsed: CompleteResponse = response
        .json()
        .await
        .context("Failed to deserialize Ollama response")?;

    Ok(parsed.response)
}

/// Reads a streaming Ollama response, prints each token to stdout as it
/// arrives, and returns the fully accumulated message.
///
/// Ollama streams newline-delimited JSON objects. Each object contains a
/// `response` field holding one or more tokens and a `done` boolean.
async fn collect_stream(response: reqwest::Response) -> Result<String> {
    use std::io::Write;

    let mut stream  = response.bytes_stream();
    let mut buffer  = String::new();
    let mut output  = String::new();
    let stdout      = std::io::stdout();
    let mut handle  = stdout.lock();

    while let Some(chunk) = stream.next().await {
        let bytes = chunk.context("Error reading stream chunk from Ollama")?;
        buffer.push_str(
            std::str::from_utf8(&bytes).context("Ollama stream chunk was not valid UTF-8")?
        );

        // Process all complete newline-delimited JSON objects in the buffer.
        while let Some(newline_pos) = buffer.find('\n') {
            let line: String = buffer.drain(..=newline_pos).collect();
            let line = line.trim();

            if line.is_empty() {
                continue;
            }

            let chunk: StreamChunk = serde_json::from_str(line)
                .with_context(|| format!("Failed to parse stream chunk: {}", line))?;

            if !chunk.response.is_empty() {
                write!(handle, "{}", chunk.response)
                    .context("Failed to write to stdout")?;
                handle.flush().context("Failed to flush stdout")?;
                output.push_str(&chunk.response);
            }

            if chunk.done {
                writeln!(handle).context("Failed to write newline to stdout")?;
                return Ok(output);
            }
        }
    }

    Ok(output)
}
