# Recon Map — Orbit IDE (Clean-Room Parity with Google Antigravity App 2.0)

> Clean-room specification derived solely from public documentation and installed reference skills (`antigravity-guide`, `agy-customizations`, `migrate-workflows`, `gemini-api-dev`). No proprietary source code, binaries, logos, or assets are copied.

## 1. Scope
- **Target**: Google Antigravity App 2.0 desktop experience (+ key agent, customization, and security capabilities).
- **Platform**: Native Desktop (Rust `eframe`/`egui`, Windows + Linux).
- **Slice**: Full local agentic workspace — unified sidebar, rich Markdown chat canvas, auxiliary pane, slash commands, `@` mentions, media attachments, customizations (`SKILL.md`, Rules, Hooks, Plugins, Custom Agents, MCP Servers, legacy workflow migration), concurrent subagents, background tasks, artifacts, streaming telemetry, cron/one-off scheduler, permissions, and command sandbox.
- **Excluded (by design)**: Proprietary Google Account OAuth/SSO, SaaS billing/Stripe, cloud-managed remote VMs, webview browser engine, Electron/Node/Python runtime.

## 2. Sources Table

| Source | What it provides |
| --- | --- |
| `antigravity-guide` (`references/app.md`) | Sidebar surfaces, Chat Canvas, Global & Project-level Settings, Permissions, Appearance |
| `antigravity-guide` (`references/ide.md`) | Editor overlays, visual diffs, workspace `.agents/` discovery |
| `antigravity-guide` (`references/cli.md`) | Slash commands, usage concepts, CLI config layout |
| `agy-customizations` (`docs/*.md`) | Exact schemas for `GEMINI.md`/`AGENTS.md`, `SKILL.md`, `plugin.json`, `hooks.json`, `mcp_config.json`, precedence rules |
| `migrate-workflows` (`SKILL.md`) | Legacy workflow discovery paths, idempotent conversion to `SKILL.md`, `.md.bak` archiving |
| `gemini-api-dev` (`SKILL.md`) | Current Gemini 4 models (`gemini-4-carbon`, `gemini-4-neon`, `gemini-helium`, `gemini-4-hydrogen`, `gemini-3.5-flash-lite`), `thinking_level`, streaming SSE, usage & cache tokens |
| Existing `orbit-ide` repo | Current baseline: `main.rs`, `types.rs`, `provider.rs`, `tools.rs`, `skills.rs`, `store.rs`, `icons.rs`, `ui.rs` |

## 3. Screen Inventory

| ID | Screen / Surface | How to reach | Purpose | Key components | States |
| --- | --- | --- | --- | --- | --- |
| S01 | Left Sidebar | Always visible (collapsible) | Navigation & history | New conversation, Projects, Scheduled Tasks, Plugins/Customizations, Settings, Search, Conversations list | empty, filled, search-filtered, renaming, delete confirm |
| S02 | Chat Canvas | Default main view | Direct agent interaction & rich output | Message feed, Markdown renderer, code blocks w/ copy, tables, alerts, links, live checklist, animated thinking dots, composer, slash menu, `@` mention menu, attachments strip, model pill, telemetry bar, permissions pill | empty/welcome, typing, autocompleting, streaming, busy, approval-pending, ask-question modal, error |
| S03 | Auxiliary Right Pane | Toggle `Panel` in top bar | Multi-tab inspector | `Editor / Diff`, `Terminal`, `Herramientas`, `Subagentes`, `Tareas`, `Artefactos`, `Modificados` | empty, filled, diff-view, editing, running, error |
| S04 | Projects View | Sidebar `Proyectos` | Manage multiple workspaces/repos | Project list, add/switch/remove project, per-project permission/sandbox/policy overrides | empty, active, editing overrides |
| S05 | Scheduled Tasks View | Sidebar `Tareas` | Manage `one_off` & `cron` tasks | Task list, status badges (`active`/`paused`/`completed`/`error`), create/edit form, run now, pause/resume, delete, run logs | empty, filled, editing, error |
| S06 | Plugins & Customizations View | Sidebar `Plugins` | Manage `Plugins`, `Skills & Rules`, `Custom Agents`, `MCP Servers` | Tabbed `Instalados`, enable/disable toggles, `mcp_config.json` editor, MCP connect/discover, legacy workflow migrator trigger, SKILL.md creator | empty, filled, discovering, connected, error |
| S07 | Settings Modal/View | Sidebar `Ajustes` | Global preferences | Appearance (4 themes + conversation width), AI Provider & API Key, Tool Execution Policy, Non-Workspace Access, Internet Policy, Command Allowlist/Denylist, Permission Grants, Sandbox toggle, Notifications | default, editing, saved, invalid |
| S08 | Model & Reasoning Popover | Bottom bar model pill | Fast model & `thinking_level` switch | Provider-grouped catalog, refresh live models, `Low`/`Medium`/`High`/`Extra` gradient slider, Orchestrator option, `Ver uso` | closed, open, fetching, error |
| S09 | Permissions Popover | Bottom bar permissions pill | Quick execution policy switch | `Solicitar revisión`, `Predeterminado`, `Proceed in Sandbox`, `Turbo`, badge `De los ajustes` | closed, open |
| S10 | Approval & Question Modals | Triggered by agent loop | Human-in-the-loop gate | Inline approval banner (`Permitir` / `Rechazar` / `Permitir siempre en proyecto`), `ask_question` interactive modal | hidden, pending |
| S11 | Usage & Telemetry Modal | `Ver uso` in model menu | Inspect speed, cache, context | `tok/s`, cache hit ratio, context ring, token breakdown, session counts | closed, open |

## 4. Core User Flows

- **F01 Core Agent Turn**: `S02` prompt -> optional `/` or `@` or attachment -> streaming response + tool calls -> optional `S10` approval -> `S03` diff/artifact update -> telemetry bar updated.
- **F02 Switch Project & Override Policies**: `S01` -> `S04` -> add/select project -> override sandbox/auto-execution/file/internet policy -> `S02` inherits project overrides.
- **F03 Manage Customizations & MCP**: `S01` -> `S06` -> inspect/toggle Skills & Rules, run workflow migration, edit `mcp_config.json`, test/connect `stdio` or HTTP MCP server -> tools injected into `F01`.
- **F04 Concurrent Subagents & Background Tasks**: `F01` invokes `invoke_subagent` or background `run_command` -> `S03` `Subagentes` / `Tareas` updates live -> user can inspect output or kill tasks.
- **F05 Scheduled Automation**: `S01` -> `S05` -> create `cron` (5-field) or `one_off` task with timezone -> scheduler thread fires task -> runs agent turn and logs result.
- **F06 Customize Theme & Accessibility**: `S07` -> switch `Oscuro` / `Claro` / `Sistema` / `Clásico` + width -> WCAG AA contrast verified.

## 5. Inferred Data Model (Local JSON Store)

- `AppStateData`: `provider`, `projects`, `active_project_id`, `sessions`, `active_session_id`, `theme`, `conversation_width`, `global_security`, `scheduled_tasks`, `plugin_overrides`, `skill_roots`, `notifications_enabled`.
- `Project`: `id`, `name`, `path`, `overrides` (`Option<SecurityOverrides>`), `created_at`.
- `Session`: `id`, `project_id`, `title`, `messages`, `tool_log`, `steps`, `artifacts`, `modified_files`, `subagents`, `metrics`, `created_at`, `updated_at`.
- `ChatMessage`: `id`, `role`, `content`, `tool_name`, `attachments`, `timestamp`, `streaming`.
- `ScheduledTask`: `id`, `name`, `prompt`, `project_id`, `schedule_kind` (`OneOff` / `Cron`), `cron_expr`, `fire_at`, `timezone`, `state`, `last_run`, `last_result`, `run_count`.
- `SecurityPolicy`: `tool_policy`, `non_workspace_access`, `internet_policy`, `sandbox_enabled`, `command_allowlist`, `command_denylist`, `permission_grants`.
- `Customizations`: `SkillInfo`, `RuleInfo`, `HookConfig`, `PluginInfo`, `CustomAgentDef`, `McpServerConfig`.
