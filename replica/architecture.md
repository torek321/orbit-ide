# Architecture — Orbit IDE (100% Native Rust)

> Adapted from `replica-architect` strictly to **100% native Rust (`eframe`/`egui`)** — zero web runtime, zero Electron/Node/Python/SQL server. Local JSON persistence replaces remote Postgres.

## 1. Stack Selection
| Layer | Choice | Rationale |
| --- | --- | --- |
| GUI Framework | `eframe` / `egui` `0.29` | Cross-platform native desktop binary (Windows + Linux), immediate-mode UI, zero WebView |
| HTTP & Streaming | `reqwest` `0.12` (`blocking`, `json`, `rustls-tls`) | Pure-Rust TLS, line-by-line SSE streaming on worker threads without Tokio overhead |
| Concurrency | `std::thread` + `std::sync::mpsc` + `Arc<Mutex<_>>` | Simple, deterministic, lock-light communication between UI and agent/subagent/task/scheduler workers |
| Persistence | `serde` + `serde_json` (`~/.orbit-ide/state.json`) | Backward-compatible local JSON with `#[serde(default)]` |
| Diff Engine | `similar` `2` | Clean unified diffs for `write_file` / `replace_file_content` / editor saves |
| Clipboard / Media | `arboard` `3` + `image` `0.25` + `base64` `0.22` | Already in `Cargo.lock`; native clipboard image paste & PNG encoding for multimodal APIs |
| Time & IDs | `chrono` `0.4` + `uuid` `1` | Timestamps, cron evaluation, stable entity IDs |

## 2. Module Layout
```text
src/
├── main.rs                  # Native entry point & module declarations
├── types.rs                 # Shared serializable models & UI/Agent events
├── store.rs                 # Backward-compatible state.json + artifact persistence
├── icons.rs                 # Pure-Rust vector icon painter (zero Unicode box glitches)
├── provider.rs              # Gemini / OpenAI / Anthropic / Ollama SSE streaming + multimodal + model fetch
├── tools.rs                 # Tool schema registry & unified dispatcher (native + MCP + subagents + tasks)
├── terminal.rs              # Persistent integrated terminal state & history
├── scheduler.rs             # Pure-Rust 5-field cron parser, timezone offsets & background ticker
├── mentions.rs              # @ mention index & fuzzy autocomplete engine
├── slash_commands.rs        # / command catalog, autocomplete & expansion
├── security/
│   ├── mod.rs
│   ├── permissions.rs       # Global + project override resolver, allowlist/denylist, grants
│   └── sandbox.rs           # Multiplatform command sandbox (cwd, clean env, deny rules, timeout)
├── customizations/
│   ├── mod.rs
│   ├── skills.rs            # SKILL.md YAML parser, precedence loader & built-in templates
│   ├── rules.rs             # GEMINI.md / AGENTS.md / .agents/rules loader (24KB cap, dedup)
│   ├── hooks.rs             # hooks.json parser, matcher & lifecycle executor
│   ├── plugins.rs           # plugin.json discovery, enable/disable & custom agents
│   ├── mcp.rs               # mcp_config.json editor + stdio & Streamable HTTP JSON-RPC client
│   └── migrate.rs           # Legacy workflow -> SKILL.md idempotent migrator (.md.bak)
├── agent/
│   ├── mod.rs
│   ├── loop.rs              # Agent turn loop (hooks, permissions, streaming, tools, MCP, retries)
│   ├── subagents.rs         # Concurrent subagent manager (invoke, send_message, list/kill)
│   ├── tasks.rs             # Async background command manager (spawn, log stream, send_input, kill)
│   ├── artifacts.rs         # Artifact store (.md, plans, reports, diffs)
│   └── steps.rs             # Live checklist state helpers
└── ui/
    ├── mod.rs               # OrbitApp shell, state polling, layout orchestration & shortcuts
    ├── theme.rs             # Design tokens for Dark, Light, System, Classic + WCAG helpers
    ├── markdown.rs          # Native egui Markdown renderer (headings, lists, checkboxes, code w/ copy, tables, alerts, links)
    ├── sidebar.rs           # Left sidebar (New, Projects, Tasks, Plugins, Settings, search/rename/delete history)
    ├── chat.rs              # Centered chat canvas, composer, slash/@ popovers, attachments, bottom telemetry bar
    ├── aux_pane.rs          # Right pane (Editor/Diff, Terminal, Herramientas, Subagentes, Tareas, Artefactos, Modificados)
    ├── settings.rs          # Global & per-project settings/security/appearance/provider
    ├── plugins.rs           # Plugins/Customizations view (Plugins, Skills & Rules, Custom Agents, MCP Servers, Migrator)
    ├── scheduler.rs         # Scheduled tasks UI (create/edit/pause/run/logs)
    └── modals.rs            # Model popover, permissions popover, usage modal, ask_question modal, approval banner
```

## 3. Concurrency & Safety
- UI thread **never blocks** on HTTP, MCP, subprocesses, or scheduler work.
- `AgentEvent` channel feeds UI updates incrementally (`StreamDelta`, `MessageAdded`, `ToolExecuted`, `StepUpdate`, `MetricsUpdate`, `ApprovalRequired`, `QuestionRequired`, `SubagentUpdate`, `TaskUpdate`, `ArtifactCreated`, `ModifiedFile`, `Finished`).
- Approval & `ask_question` gates pause only the worker thread on a oneshot `mpsc::channel` reply from the UI.
- Windows builds preserve `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` and `CREATE_NO_WINDOW` on all child processes (`powershell.exe`, `reg`, MCP `stdio`, hooks).

## 4. Build Order
1. Modularize current code & write `replica/` design artifacts.
2. Phase 1: `theme.rs`, `markdown.rs`, `sidebar.rs`, `chat.rs`, `aux_pane.rs` (all 7 tabs), keyboard shortcuts.
3. Phase 2: `slash_commands.rs`, `mentions.rs`, drag-drop & clipboard image attachments.
4. Phase 3: `customizations/` (`skills`, `rules`, `hooks`, `plugins`, `mcp`, `migrate`) + `ui/plugins.rs`.
5. Phase 4: `agent/` (`loop`, `subagents`, `tasks`, `artifacts`, `steps`) + real SSE streaming.
6. Phase 5: `security/` (`permissions`, `sandbox`) + `scheduler.rs` + `ui/settings.rs` + `ui/scheduler.rs`.
7. Comprehensive Rust unit tests, `cargo build --release`, `replica/test-plan.md`, `replica/bugs.md`, `replica/parity.md`, and push branch.
