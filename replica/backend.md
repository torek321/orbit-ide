# Backend & Integrations Checklist (Local Rust Runtime)

> Partial application of `replica-backend`: covers local persistence, AI provider streaming, and MCP client (`stdio` + Streamable HTTP). SaaS user auth, Stripe payments, email, and remote databases are intentionally omitted for a local desktop IDE.

## Integrations
- **Gemini API (`v1beta` generateContent / streamGenerateContent)**: API key stored locally, supports `gemini-4-neon`, `gemini-4-carbon`, `gemini-helium`, `gemini-4-hydrogen`, `gemini-3.5-flash-lite`, `thinkingConfig.thinkingLevel`, multimodal `inlineData`, function calling, SSE streaming, and `usageMetadata` (including `cachedContentTokenCount`).
- **OpenAI-compatible & Ollama (`/chat/completions`)**: Bearer token (optional for local Ollama), SSE streaming deltas, tool calling, multimodal image URLs (`data:...;base64,...`), usage parsing.
- **Anthropic (`/messages`)**: `x-api-key`, `anthropic-version: 2023-06-01`, SSE streaming (`content_block_delta`), tool use, base64 image blocks, `cache_read_input_tokens`.
- **MCP Client (`mcp_config.json`)**:
  - `stdio`: spawns local process with `CREATE_NO_WINDOW` on Windows, newline-delimited JSON-RPC 2.0 (`initialize`, `notifications/initialized`, `tools/list`, `tools/call`, `resources/list`).
  - `Streamable HTTP`: HTTPS POST JSON-RPC 2.0 supporting both `application/json` and `text/event-stream` responses, `Mcp-Session-Id` tracking.

## Local Persistence
- `~/.orbit-ide/state.json`: projects, sessions, messages, settings, security policies, scheduled tasks, plugin toggles.
- `~/.orbit-ide/artifacts/<session_id>/`: persisted Markdown/plan/diff artifacts.
- `~/.orbit-ide/mcp_config.json` (plus `~/.gemini/config/mcp_config.json` discovery).

## Security Checklist
- [x] API keys stored locally only, never committed to repo or logged in tool audit output.
- [x] Sandbox restricts `cwd`, strips sensitive env vars (`*KEY*`, `*TOKEN*`, `*SECRET*`), enforces denylist & timeout.
- [x] Non-workspace file access policy (`allow` / `ask` / `deny`) checked on file tools.
- [x] Internet access policy (`allow` / `ask` / `deny`) checked before HTTP MCP or external requests.
- [x] Approval gates pause execution thread until explicit user decision (`Permitir` / `Rechazar` / `Permitir siempre en proyecto`).
