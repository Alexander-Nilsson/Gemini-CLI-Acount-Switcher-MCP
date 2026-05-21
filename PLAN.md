# Implementation Plan: Gemini Account Switcher (Rust)

A high-performance Rust implementation of the Gemini account switching utility.

## 1. Architecture Overview
The project will be a single binary with two main operational modes (subcommands):
- `mcp`: Acts as the MCP server for Gemini CLI slash commands.
- `watch`: Runs the background quota monitor and auto-switcher.

## 2. Core Modules
- `account_manager`: Handles file operations (copying `oauth_creds.json`, etc.), account listing, and directory management.
- `usage_tracker`: Manages `_usage_tracker.json` to track daily requests and exhaustion status.
- `mcp_server`: Implements the Stdio-based MCP server and registers tools.
- `watcher`: Implements the log monitoring loop, quota detection, and notification logic.

## 3. Tech Stack
- **Language**: Rust
- **Runtime**: `tokio` (for async MCP and watching)
- **MCP SDK**: `mcp-sdk-rs`
- **CLI**: `clap` (v4)
- **Serialization**: `serde`, `serde_json`
- **Paths**: `dirs` (to find `~/.gemini`)
- **Notifications**: `notify-rust` (cross-platform support)
- **File Watcher**: `notify` (to react to log changes) or a polling loop similar to the JS version.

## 4. Implementation Steps

### Phase 1: Project Setup & Core Logic
1. Update `Cargo.toml` with dependencies.
2. Implement `account_manager`:
    - Define path constants (`~/.gemini`, `~/.gemini-accounts`).
    - Functions: `list()`, `save(name)`, `switch(name)`, `delete(name)`.
3. Implement `usage_tracker`:
    - JSON schema for tracker.
    - Increment logic and exhaustion marking.

### Phase 2: MCP Server
1. Setup `mcp_server` module.
2. Register tools mapping to `account_manager` functions:
    - `list_accounts`
    - `save_account`
    - `switch_account`
    - `delete_account`
3. Configure `gemini-extension.json` to point to the Rust binary.

### Phase 3: Watcher
1. Implement log scanning:
    - Monitor `~/.gemini/tmp/*/logs.json`.
    - Regex matching for `RESOURCE_EXHAUSTED` etc.
2. Implement notification system using `notify-rust`.
3. Implement auto-switch logic:
    - Score accounts based on usage.
    - Interactive confirmation (if possible in the watch terminal).

### Phase 4: CLI & Integration
1. Use `clap` to tie everything together.
2. Create `gemini-extension.json`.
3. Test with Gemini CLI.

## 5. Key Improvements over JS version
- **Static Typing**: Type-safe account management.
- **Performance**: Faster log scanning and file operations.
- **Single Binary**: Easier deployment, no Node.js dependency.
- **Native Notifications**: Better integration with Linux/Windows/macOS.
