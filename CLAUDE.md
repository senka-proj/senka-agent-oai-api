# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Two Rust crates for interacting with OpenAI-compatible chat completions APIs:

| Crate | Path | Type | Purpose |
|-------|------|------|---------|
| `oai-api` | `oai-api/` | library | Request/response types, HTTP client, `Tool` trait |
| `oai-api-macros` | `oai-api-macros/` | proc-macro | `#[as_tool]` macro deriving `Tool` from async fns |

**Rust edition:** 2024 | **Async runtime:** tokio (full features)

The repository root has no workspace `Cargo.toml` — each crate is built independently from its own directory.

## Build & Test Commands

```bash
# main library crate
cd oai-api && cargo build
cd oai-api && cargo check       # fast compile check
cd oai-api && cargo test        # all tests
cd oai-api && cargo test --test verify_resolve    # (de)serialization tests

# proc-macro crate
cd oai-api-macros && cargo test
```

See `oai-api/CLAUDE.md` and `oai-api-macros/src/lib.rs` for detailed module-level architecture.
