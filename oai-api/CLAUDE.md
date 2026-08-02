# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build & Test

```bash
cargo build
cargo test                          # all tests
cargo test --test verify_resolve    # single integration test file
cargo test --test verify_client     # end-to-end test (requires valid API key)
```

This crate uses Rust edition 2024.

## Architecture

An OpenAI-compatible chat completions client library. The public API lives under `chat_completions`.

### Module Layout

```
src/lib.rs                          → pub mod chat_completions; re-exports tool
src/chat_completions/mod.rs         → submodules + convenience re-imports
src/chat_completions/request.rs     → Request, Message, MessageRole, ThinkingLevel
src/chat_completions/response.rs    → Response with custom deserialization
src/chat_completions/tool.rs        → ToolDefinition, Tool trait (function calling)
src/chat_completions/client.rs      → ChatCompletionsClient + InferenceContent (bon builders)
```

### Key Design Decisions

**Custom deserialization in `response.rs`:** The `Response` struct implements `Deserialize` by first deserializing into a private `RawResponse` (which maps the server's nesting one-to-one), then converting via `From`. This flattens nested `prompt_tokens_details` / `completion_tokens_details` into top-level `cached_tokens` and `reasoning_tokens`. Adding a new response field that needs flattening requires both a `RawResponse` member and a `From` conversion.

**Builder pattern via `bon`:** Both `ChatCompletionsClient` and `InferenceContent` use the `bon::Builder` derive macro. Call `.build()` at the end of the chain. For `ChatCompletionsClient`, **`.initialize()` must be called after `.build()`** — it inserts the `Content-Type` and `Authorization: Bearer` headers.

**Tool trait:** Tools implement `Tool`, supplying a `definition()` and an async `call()` that returns `Pin<Box<dyn Future<Output = Result<serde_json::Value, ToolError>>>>`. The `Tool` trait is re-exported at the crate root.

### Sibling Crate

A companion proc-macro crate `oai-api-macros` exists at `../oai-api-macros/`. It is currently a skeleton (untracked on this branch) and is intended to provide derive macros for the oai-api types.
