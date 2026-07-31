# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

A Rust library crate (`oai-api`) that provides types for interacting with OpenAI-compatible chat completions APIs. The crate lives in the `oai-api/` subdirectory; the repository root is a workspace placeholder.

**Rust edition:** 2024
**Async runtime:** tokio (full features)

## Build & Test Commands

All commands are run from the `oai-api/` directory (the crate root containing `Cargo.toml`).

```bash
# Build the library
cargo build

# Fast compile check (no codegen)
cargo check

# Run all tests
cargo test

# Run a specific integration test
cargo test --test foo

# Run a specific test function within an integration test
cargo test --test foo tests::foo
```

## Architecture

```
senka-agent-oai-api/          # repo root
└── oai-api/                   # crate root (Cargo.toml here)
    ├── src/
    │   ├── lib.rs             # crate root: `pub mod chat_completions`
    │   └── chat_completions/
    │       ├── mod.rs         # re-exports: `pub mod response`
    │       └── response.rs    # API response types
    └── tests/
        └── foo.rs             # integration test (live API call)
```

### Module: `chat_completions::response`

Core types for chat completion API interactions, all serializable via serde:

- **`Response`** — Top-level API response: `model`, `messages`, `thinking_setting` (ReasoningSetting), `stream` (bool)
- **`Message`** — Individual message with `role` (MessageRole), `content`, and `reasoning_content` (for chain-of-thought)
- **`MessageRole`** — Enum: `System`, `User`, `Assistant`, `Tool`
- **`ReasoningSetting`** — Enum controlling thinking effort: `Disabled`, `Low`, `High`, `XHigh`, `Max`

## Key Dependencies

- **`reqwest`** (0.13, with `json` feature) — HTTP client for API calls
- **`serde`** / **`serde_json`** — Serialization/deserialization of API types
- **`tokio`** (1.x, full features) — Async runtime

## Important Notes

- The crate is a **library** (not a binary). There is no `main.rs`.
- The integration test (`tests/foo.rs`) makes real HTTP calls to the DeepSeek API — it requires network access and valid credentials.
- This is early-stage development (v0.1.0, branch `dev_v0_1_0`, target branch for PRs: `main`).
