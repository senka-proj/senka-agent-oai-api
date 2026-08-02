# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build & Test

Run from `oai-api/` (the crate root containing `Cargo.toml`):

```bash
cargo build
cargo check                        # fast compile check, no codegen

cargo test                         # all tests in this crate
cargo test --test verify_resolve   # request/response (de)serialization tests — no network
cargo test --test verify_client    # end-to-end: calls DeepSeek API — needs valid `api_key` in source
cargo test --test foo              # raw reqwest HTTP test — skippable, placeholder key
```

Rust edition **2024**, async runtime **tokio** (full features).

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

**Custom deserialization (flattening) in `response.rs`:**

The API returns deeply nested token usage details. To present a flatter public API, a two-layer deserialization is used:

1. `RawResponse` / `RawResponseUsage` (private) mirror the server JSON exactly.
2. `Response` / `ResponseUsage` (public) expose flattened fields like `cached_tokens` and `reasoning_tokens`.
3. `Response` manually implements `Deserialize` — it deserializes into `RawResponse` first, then converts with `From<RawResponse>`.

To add a new nested field that should be flattened: add the raw variant in the private structs, then map it in the `From` impl.

**Builder pattern via `bon`:**

Both `ChatCompletionsClient` and `InferenceContent` use `bon::Builder`. Chain calls then finish with `.build()`.
For `ChatCompletionsClient`, call **`.initialize()` after `.build()`** — it inserts `Content-Type: application/json` and `Authorization: Bearer <api_key>` headers. Without it, requests will fail.

`send()` currently prints response status and body to stdout (debug aid).

**Tool trait:**

Tools implement `Tool`, supplying `fn definition()` and `fn call() -> Pin<Box<dyn Future<Output = Result<serde_json::Value, ToolError>>>>`. Re-exported at the crate root via `pub use chat_completions::tool;`.

### Sibling Crate: `oai-api-macros`

Located at `../oai-api-macros/`. A **proc-macro** crate providing `#[as_tool]`, which derives a `Tool` impl from an annotated async function:

```rust
#[as_tool]
/// tool description (doc comment becomes the tool's description)
async fn my_tool(
    #[arg(desc = "parameter description")]
    param: u32,
    #[arg(desc = "optional param")]
    opt: Option<String>,
) -> String { ... }
```

The macro generates:
- A unit struct `MyToolTool` implementing `Tool`
- A factory fn `my_tool_tool() -> Arc<dyn Tool>`
- The original function unchanged (minus macro-only attributes)

Parameter types are auto-mapped to JSON Schema: `String`→`"string"`, integer types→`"integer"`, float types→`"number"`, `bool`→`"boolean"`. `Option<T>` parameters are excluded from the `required` list.

Run macro integration tests with `cargo test -p oai-api-macros`.
