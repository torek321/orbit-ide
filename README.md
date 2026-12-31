# Orbit IDE (Rust / egui)

Clean-room native desktop agentic coding IDE built in Rust (`eframe`/`egui`), inspired by modern agentic workspaces.

## Features
- **Real Agent Tool-Calling Loop:** `list_dir`, `read_file`, `write_file` (with unified diff artifacts), `search_text`, `run_command`, `update_steps`.
- **Multi-Provider AI Support:** OpenAI-compatible APIs, Anthropic (Claude), Google Gemini, and local Ollama (`http://localhost:11434/v1`).
- **Built-in Local Slash Commands (no API key needed):** `/ls .`, `/read Cargo.toml`, `/search fn main`, `/run cargo --version`.
- **Native `SKILL.md` Loader:** Scans your workspace and `/home/antigravity/app-cloning-tools` automatically; toggle skills directly into the agent system prompt.
- **IDE Panels:** Sessions, File Explorer, Skills Explorer, Editor & Unified Diff viewer, Integrated Bash Terminal, Live Checklist, and Tool Audit Log.
- **Persistence:** Saves sessions, active workspace, and provider settings to `~/.orbit-ide/state.json`.

## Build & Run
```bash
cargo build --release
./target/release/orbit-ide
```

## Tests
```bash
cargo test
```
