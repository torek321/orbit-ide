# Orbit IDE — Parity Report (`/replica` Phase: `replica-diff`)

Evaluación calculada directamente a partir de [`replica/features.csv`](features.csv) (sin scripts Python en el repositorio).

## Resumen de puntuación ponderada
Pesos: `must = 3`, `should = 2`, `could = 1`; `yes = 100%`, `partial = 50%`, `no = 0%`; filas `skip` excluidas del denominador.

| Métrica | Valor |
|---|---|
| Funcionalidades activas evaluadas | **42** (`must`: 35, `should`: 7, `could`: 0) |
| Funcionalidades fuera de alcance (`skip`) | **3** (OAuth/SSO/billing propietario, WebView/Chromium embebido, VMs Linux en la nube) |
| Implementadas (`yes`) | **42** |
| Parciales (`partial`) | **0** |
| Pendientes (`no`) | **0** |
| Puntuación ponderada | **119 / 119 = 100.00%** |

## Brechas cerradas en esta iteración
1. **Real streaming SSE responses (Gemini/OpenAI/Anthropic)** (`must`): Se añadieron `OpenAiSseAccumulator` y `AnthropicSseAccumulator` en [`src/provider.rs`](../src/provider.rs) con streaming incremental de texto, ensamblado de fragmentos `tool_calls`/`tool_use`, telemetría `usage` y fallback automático a JSON unario.
2. **Hooks engine (`hooks.json` lifecycle events & matcher)** (`should`): Se añadió `LifecycleHookEvent` (`SessionStart`, `PreInvocation`, `PostInvocation`, `Stop`) con `run_lifecycle_hooks` y `spawn_lifecycle_hooks` en [`src/customizations/hooks.rs`](../src/customizations/hooks.rs), conectados sin bloquear la UI en `src/provider.rs` y `src/ui/mod.rs`.
3. **Keyboard navigation shortcuts (`Ctrl+K`)** (`should`): Se añadió la paleta rápida modal [`render_command_palette`](../src/ui/modals.rs) con búsqueda difusa/por prefijo, navegación por teclado (`↑`/`↓` + `Enter`) y cierre con `Esc`.
4. **Plugins & MCP / Marketplace** (`app.md`): Se añadió **Copy Config File Path**, botón **`+ Custom`** (servidor MCP remoto HTTPS), pestaña **Marketplace** offline y filtrado por `InterfaceLayout::Knowledge` en [`src/ui/plugins.rs`](../src/ui/plugins.rs).

## Verificación del entorno de ejecución y restricciones
- **100% Rust nativo**: Todo el código de aplicación añadido/modificado son archivos `.rs` sobre `eframe`/`egui`. Cero Electron, Node.js, TypeScript, JavaScript, Python ni WebViews.
- **CI Windows**: `.github/workflows/windows-release.yml` intacto.
- **Marca propia**: Se conserva `Orbit` / `Orbit IDE` sin copiar logos, marcas ni endpoints propietarios.

## Veredicto
**100% DE PARIDAD FUNCIONAL** dentro del alcance de escritorio local (`42/42` en `yes`, `0` parciales, `0` pendientes).
