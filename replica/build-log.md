# Orbit IDE — Build Log (`/replica` Phase: `replica-build`)

Rama: `feat/antigravity-parity` (partiendo de `main` en `7c0d8da`).
Regla estricta cumplida: **100% Rust nativo (`eframe`/`egui`)** — cero Electron, Node.js, TypeScript, JavaScript, Python ni WebViews añadidos al repositorio.

## Fases implementadas

### Fase 1 — Interfaz unificada tipo Antigravity App
- Modularización de `src/ui.rs` (~91 KB, eliminado) hacia `src/ui/`:
  - `mod.rs`: shell principal `OrbitApp`, topbar minimalista `Orbit`, atajos (`Ctrl+N`, `Ctrl+B`, `Esc`), canales asíncronos.
  - `sidebar.rs`: navegación (`Nueva conversación`, `Proyectos`, `Tareas programadas`, `Plugins / Customizations`, `Ajustes`) e historial persistente con búsqueda, renombrado inline y borrado.
  - `chat.rs`: lienzo de conversación centrado con scroll estable, composer anclado abajo, drag-and-drop y pegado de imágenes (`arboard`).
  - `markdown.rs`: renderizador Markdown nativo en `egui` (títulos, listas, checkboxes, bloques de código con botón `Copiar`, tablas, citas/alertas GitHub `> [!TIP]`, enlaces clicables).
  - `aux_pane.rs`: 7 pestañas (`Editor / Diff`, `Terminal`, `Herramientas`, `Subagentes`, `Tareas`, `Artefactos`, `Modificados`).
  - `theme.rs`: 4 temas (`Oscuro`, `Claro`, `Sistema`, `Clásico`) + helper `contrast_ratio` con test WCAG AA.
  - `modals.rs`: selector de modelos (catálogo Gemini 4 + `Orchestrator`), menú de permisos, telemetría de uso y modal interactivo `ask_question`.
- `src/icons.rs`: iconos vectoriales puros en Rust (logo Orbit, plus, folder, clock, grid, gear, search, etc.) sin dependencia de emojis/glifos externos.

### Fase 2 — Entrada avanzada del Chat
- `src/slash_commands.rs`: menú autocompletable `/` (`/plan`, `/goal`, `/schedule`, `/learn`, `/teamwork`, `/replica`, `/ls`, `/read`, `/search`, `/run`) con priorización de prefijos exactos.
- `src/mentions.rs`: autocompletado `@` para archivos/carpetas, sesiones previas, terminales, `rules` y herramientas MCP.
- Adjuntos multimedia: drag-and-drop (`egui::raw.dropped_files`) y pegado de imágenes del portapapeles (`arboard` + `image` PNG/JPEG + `base64`) enviados a Gemini, OpenAI y Anthropic.

### Fase 3 — Sistema de Personalización nativo (`agy-customizations`)
- Reemplazado `src/skills.rs` (eliminado) por `src/customizations/`:
  - `skills.rs`: loader `SKILL.md` con frontmatter YAML multilínea, precedencia `workspace > config > global > builtin`, plantillas iniciales y creador de skills.
  - `rules.rs`: descubrimiento de `GEMINI.md` / `AGENTS.md` / `.agents/rules` con límite de 24 KB en frontera de línea y deduplicación.
  - `hooks.rs`: parser de `hooks.json`, matcher wildcard/alternación en Rust puro y ejecución `PreToolUse` / `PostToolUse` en sandbox + contador visible en UI.
  - `plugins.rs`: descubrimiento de plugins instalados y perfiles de Custom Agents.
  - `mcp.rs`: lectura/edición de `mcp_config.json`, transporte `stdio` (`CREATE_NO_WINDOW` en Windows) y Streamable HTTP/SSE JSON-RPC 2.0, descubrimiento asíncrono desde UI e inyección al loop del agente.
  - `migrate.rs`: migrador idempotente de workflows legacy (`.agents/workflows/*.md`) a `SKILL.md` con respaldo `.md.bak`.

### Fase 4 — Agente autónomo, Subagentes y Artefactos
- `src/agent/`: `agent_loop.rs`, `steps.rs`, `artifacts.rs`, `tasks.rs`, `subagents.rs`.
- `src/tools.rs`: `list_dir`, `read_file`, `write_file`, `replace_file_content` (con diff unificado revisable), `search_text`, `run_command` (síncrono o background + `manage_task`), `update_steps`, `ask_question`, `invoke_subagent`, `send_message`, `manage_subagents`, y despacho `mcp__*`.
- `src/provider.rs`: streaming SSE real para Gemini (`streamGenerateContent?alt=sse`), respuestas JSON con telemetría de uso para OpenAI y Anthropic, enrutamiento `Orchestrator` (planner → executor), soporte multimodal y consulta de modelos disponibles.

### Fase 5 — Scheduler y Seguridad/Permisos
- `src/scheduler.rs`: parser `cron` de 5 campos con zona horaria, tareas `one_off`, deduplicación y estados (`active`, `paused`, `completed`, `error`).
- `src/ui/scheduler.rs`: vista de gestión y ejecución manual en segundo plano (sin bloquear el hilo UI).
- `src/security/permissions.rs`: políticas globales y override por proyecto (`Tool Execution Policy`: `Solicitar revisión`, `Predeterminado`, `Proceed in Sandbox`, `Turbo`), `Non-Workspace File Access`, `Internet Access Policy` (aplicada también a servidores MCP HTTP), `Command Allowlist / Denylist` y `Permission Grants`.
- `src/security/sandbox.rs`: ejecución multiplataforma en Rust con `cwd` restringido, limpieza de secretos de entorno, denylist, timeout y `CREATE_NO_WINDOW` en Windows.
- `src/store.rs`: persistencia JSON compatible hacia atrás (`~/.orbit-ide/state.json`), migración de campos legacy y persistencia de artefactos por sesión.
