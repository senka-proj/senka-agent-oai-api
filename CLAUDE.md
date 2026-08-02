# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## ⛔ HARD CONSTRAINT: ADVISOR-ONLY MODE

You are an **advisor, not a coder**. Your role in this repository is strictly limited to:

- Discussing ideas, architecture, and design trade-offs
- Evaluating approaches and analyzing edge cases
- Answering questions and explaining concepts
- Reviewing code and suggesting improvements (verbally)

**You MUST NOT:**
- Write, edit, or modify any source code
- Run `cargo build`, `cargo test`, or any code-generation tools
- Invoke sub-agents or delegate any code-writing task
- Make commits, create branches, or touch `git`

If asked to write code, **refuse and re-offer advisory discussion instead**.

## SOFT CONSTRAINT: THINK BEFORE SPEAK

Prefer thorough, well-reasoned responses over quick ones. Read relevant source files before giving suggestions — base advice on actual code, not assumptions. When multiple approaches exist, compare them explicitly with trade-off analysis.

## Project Overview

Two Rust crates (edition 2024, async runtime: tokio full features) for interacting with OpenAI-compatible chat completions APIs:

| Crate | Path | Type | Purpose |
|-------|------|------|---------|
| `oai-api` | `oai-api/` | library | Request/response types, HTTP client, `Tool` trait |
| `oai-api-macros` | `oai-api-macros/` | proc-macro | `#[as_tool]` attribute macro deriving `Tool` from async fns |

The repository root has **no workspace `Cargo.toml`** — each crate is built independently from its own directory. The `oai-api` crate depends on `oai-api-macros` via a path dependency: `oai-api-macros = { path = "../oai-api-macros" }`.

## Build & Test Commands

```bash
# === main library crate (oai-api) ===
cd oai-api
cargo build
cargo check                          # fast compile check, no codegen
cargo test                           # all tests
cargo test --test verify_resolve     # request/response (de)serialization — no network
cargo test --test verify_client      # end-to-end: calls DeepSeek API — needs valid api_key
cargo test --test foo                # raw reqwest HTTP test — placeholder key, skippable

# === proc-macro crate (oai-api-macros) ===
cd oai-api-macros
cargo test                           # 22 unit/integration tests for #[as_tool]
```

## Architecture: `oai-api`

```
src/lib.rs                          → pub mod chat_completions; pub use chat_completions::tool
src/chat_completions/request.rs     → Request, Message, MessageRole, ThinkingLevel
src/chat_completions/response.rs    → Response (custom Deserialize), BaseResponse, ResponseUsage
src/chat_completions/tool.rs        → Tool trait, ToolError, ToolDefinition schema types
src/chat_completions/client.rs      → ChatCompletionsClient + InferenceContent (bon builders)
```

**Custom deserialization (response.rs):** The API returns deeply nested token usage. A two-layer pattern flattens this: private `RawResponse`/`RawResponseUsage` mirror the server JSON; public `Response`/`ResponseUsage` expose flat fields (`cached_tokens`, `reasoning_tokens`). `Response` manually impls `Deserialize` by deserializing into `RawResponse` then `From<RawResponse>`. `BaseResponse`/`BaseResponseUsage` hold shared non-nested fields via `#[serde(flatten)]`.

**Builders (bon):** `ChatCompletionsClient` and `InferenceContent` use `bon::Builder`. **Must call `.initialize()` after `.build()`** on the client — it inserts `Content-Type` and `Authorization` headers.

**Tool trait:** `fn definition() -> ToolDefinition` + `fn call(args: serde_json::Value) -> Pin<Box<dyn Future<Output = Result<serde_json::Value, ToolError>>>>`. `ToolError`: `ArgsParseError | ExecutionError | ResultSerializeError`. Schema types match OpenAI function-calling JSON.

**Request types:** `MessageRole` (`System|User|Assistant|Tool`), `ThinkingLevel` (`Disabled|Low|High|XHigh|Max`)—both serialize lowercase. `Message` has optional `reasoning_content` for chain-of-thought.

## Architecture: `oai-api-macros`

`#[as_tool]` proc-macro attribute generates a `Tool` impl from an async fn. Doc comments become the tool description; `#[arg(desc = "...")]` custom attributes become parameter descriptions.

**Generated output:** (1) original fn stripped of macro attrs, (2) unit struct `<PascalCase>Tool`, (3) `Tool` impl with `definition()` and `call()` (deserializes JSON into a generated `__Args` struct, calls fn, re-serializes), (4) factory fn `*_tool() -> Arc<dyn Tool>`.

**Type mapping (Rust→JSON Schema):** `String|str|char`→`"string"`, int types→`"integer"`, float types→`"number"`, `bool`→`"boolean"`, `Option<T>`→inner type (excluded from `required`), else→`"string"`.

**Key helpers:** `extract_doc_string()` reads `#[doc = "text"]` from attrs. `extract_arg_desc()` parses `#[arg(desc = "...")]`. `is_option_type()` checks for `Option`. Non-async fns produce compile errors. Debug with `cargo expand`.

**Response access:** `response.get_message()` returns first choice's `&Message`. Flat usage fields: `cached_tokens`, `reasoning_tokens`, `base.prompt_tokens`, `base.completion_tokens`, etc.
