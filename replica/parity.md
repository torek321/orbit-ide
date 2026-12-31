# Orbit IDE — Parity Report (`/replica` Phase: `replica-diff`)

Evaluación calculada directamente a partir de [`replica/features.csv`](features.csv) (sin scripts Python en el repositorio).

## Resumen de puntuación ponderada
Pesos: `must = 3`, `should = 2`, `could = 1`; `yes = 100%`, `partial = 50%`, `no = 0%`; filas `skip` excluidas del denominador.

| Métrica | Valor |
|---|---|
| Funcionalidades activas evaluadas | **42** (`must`: 35, `should`: 7, `could`: 0) |
| Funcionalidades fuera de alcance (`skip`) | **3** (OAuth/SSO/billing propietario, WebView/Chromium embebido, VMs Linux en la nube) |
| Implementadas (`yes`) | **39** |
| Parciales (`partial`) | **3** |
| Pendientes (`no`) | **0** |
| Puntuación ponderada | **115.5 / 119 = 97.06%** |

## Brechas honestas (`partial`)
1. **Real streaming SSE responses (Gemini/OpenAI/Anthropic)** (`must`): Gemini utiliza streaming SSE real (`:streamGenerateContent?alt=sse`); OpenAI y Anthropic usan actualmente peticiones JSON unarias con telemetría `usage`. *Próximo paso*: añadir parsers SSE incrementales para OpenAI (`chat/completions` con `stream: true`) y Anthropic (`content_block_delta`).
2. **Hooks engine (`hooks.json` lifecycle events & matcher)** (`should`): `PreToolUse` y `PostToolUse` se ejecutan en vivo desde `dispatch_tool_safely`; `SessionStart`, `PreInvocation`, `PostInvocation` y `Stop` se parsean y contabilizan en UI, pero aún no se disparan en el ciclo del turno. *Próximo paso*: conectar los 4 eventos restantes en `src/ui/mod.rs` / `src/provider.rs`.
3. **Keyboard navigation shortcuts (`Ctrl+K`)** (`should`): `Ctrl+N`, `Ctrl+B`, `Ctrl+Enter` y `Esc` están activos; falta una paleta rápida modal invocada con `Ctrl+K`.

## Verificación del entorno de ejecución y restricciones
- **100% Rust nativo**: Todo el código de aplicación añadido/modificado son archivos `.rs` sobre `eframe`/`egui` (`Cargo.toml` actualizado a `0.2.0`). Cero Electron, Node.js, TypeScript, JavaScript, Python ni WebViews.
- **CI Windows**: `.github/workflows/windows-release.yml` intacto (compila `main` o vía `workflow_dispatch`).
- **Marca propia**: Se conserva `Orbit` / `Orbit IDE` sin copiar logos, marcas ni endpoints propietarios.

## Veredicto
**APTO PARA REVISIÓN Y PR** en rama `feat/antigravity-parity`, con compilación limpia (`cargo build --release`), **18/18 tests Rust** pasando y paridad funcional honesta del **97.06%** frente al alcance local de escritorio.
