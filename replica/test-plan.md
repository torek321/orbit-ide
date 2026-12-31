# Orbit IDE — Test Plan (`/replica` Phase: `replica-test`, adaptado a Rust `cargo test`)

No se utiliza Playwright ni TypeScript; todas las pruebas automatizadas están escritas en Rust nativo (`#[cfg(test)]`) y ejecutadas con `cargo test`.

## Matriz de pruebas por flujo

| Flujo | Caso | Tipo | Test en Rust / Verificación | Estado |
|---|---|---|---|---|
| F01 — Shell y temas | Contraste WCAG AA en Oscuro, Claro, Sistema y Clásico | Unit | `ui::theme::tests::all_themes_pass_wcag_aa_contrast` | OK |
| F02 — Slash commands (`/`) | Filtrado por prefijo, descripción, vacío y prompts con espacios | Unit | `slash_commands::tests::filters_slash_commands_correctly` | OK |
| F02 — Slash commands (`/`) | Expansión de `/plan`, `/goal`, `/teamwork`, `/learn`, `/replica` | Unit | `slash_commands::tests::expands_high_level_slash_prompts` | OK |
| F02 — `@` Mentions | Extracción y aplicación de menciones `@` en composer | Unit | `mentions::tests::extracts_and_applies_at_mentions` | OK |
| F03 — Skills | Frontmatter YAML de línea simple y multilínea | Unit | `customizations::skills::tests::parses_single_and_multiline_yaml_frontmatter` | OK |
| F03 — Rules | Extracción de descripción y truncado en límite de 24 KB en frontera de línea | Unit | `customizations::rules::tests::extracts_description_and_caps_on_line_boundary` | OK |
| F03 — Hooks | Matcher con wildcards (`*`) y alternaciones (`|`) | Unit | `customizations::hooks::tests::matcher_handles_wildcards_and_alternations` | OK |
| F03 — Migrador legacy | Conversión idempotente de workflow `.md` a `SKILL.md` con respaldo `.md.bak` | Unit | `customizations::migrate::tests::converts_and_migrates_idempotently` | OK |
| F03 — MCP | Parseo de `mcp_config.json` incluyendo alias `serverUrl` | Unit | `customizations::mcp::tests::parses_mcp_config_with_server_url_alias` | OK |
| F03 — MCP | Parseo de payloads JSON y SSE (`text/event-stream`) de MCP | Unit | `customizations::mcp::tests::parses_json_and_sse_mcp_payloads` | OK |
| F04 — Herramientas / Diffs | Reemplazo dirigido seguro, error ante ambigüedad, `allow_multiple` y diff unificado | Unit | `tools::tests::applies_targeted_diff_replacement_safely` | OK |
| F05 — Scheduler | Parseo cron de 5 campos y evaluación con offset de zona horaria | Unit | `scheduler::tests::parses_5_field_cron_and_matches_timezone` | OK |
| F05 — Scheduler | Rechazo de expresiones cron inválidas | Unit | `scheduler::tests::rejects_invalid_cron_expressions` | OK |
| F05 — Scheduler | Deduplicación `one_off` y `cron` en la misma ventana | Unit | `scheduler::tests::one_off_and_cron_dedup_work` | OK |
| F05 — Seguridad | Prioridad de overrides de proyecto sobre política global y denylist | Unit | `security::permissions::tests::resolves_project_overrides_over_global` | OK |
| F05 — Seguridad | `ProceedInSandbox` permite con sandbox activo y pregunta si está desactivado | Unit | `security::permissions::tests::sandbox_policy_allows_when_enabled` | OK |
| F05 — Seguridad | Bloqueo de acceso fuera del workspace (`Non-Workspace File Access`) | Unit | `security::permissions::tests::non_workspace_path_is_enforced` | OK |
| F05 — Seguridad | Bloqueo y grants por dominio en `Internet Access Policy` | Unit | `security::permissions::tests::internet_policy_is_enforced` | OK |

## Verificaciones manuales pendientes en escritorio Windows
1. Abrir `orbit-ide.exe` compilado por `.github/workflows/windows-release.yml` tras mergear a `main` (o ejecutar `workflow_dispatch`).
2. Confirmar que no aparece ventana CMD al iniciar ni al invocar servidores MCP `stdio` en Windows (`CREATE_NO_WINDOW`).
3. Probar drag-and-drop de imagen y pegado desde portapapeles (`arboard`) hacia Gemini con una API key real.
4. Probar aprobación inline (`Permitir` / `Rechazar` / `Permitir siempre en proyecto`) y modal interactivo `ask_question` durante una sesión real.
