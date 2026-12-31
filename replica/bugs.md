# Orbit IDE — Bugs encontrados y corregidos

Registro de defectos detectados durante la compilación, pruebas (`cargo test`) y auditoría de código en `feat/antigravity-parity`.

| ID | Severidad | Archivo | Problema | Causa raíz | Solución aplicada | Estado |
|---|---|---|---|---|---|---|
| BUG-001 | Alta | `src/ui.rs`, `src/skills.rs` | Ambigüedad de módulos al modularizar | Los archivos monolíticos antiguos seguían presentes junto a `src/ui/mod.rs` y `src/customizations/skills.rs` | Eliminados `src/ui.rs` y `src/skills.rs` | Corregido |
| BUG-002 | Alta | `src/customizations/skills.rs:95` | Error `E0596` al compilar | Se pasaba `&mut out` a la llamada recursiva cuando `out` ya era `&mut Vec<SkillInfo>` | Reborrow directo pasando `out` | Corregido |
| BUG-003 | Media | `src/slash_commands.rs:84` | `filters_slash_commands_correctly` devolvía 3 coincidencias para `/pl` en lugar de 1 (`/plan`) | La búsqueda incluía coincidencias incidentales en `description` ("com**pl**etarla", "re**pl**ica") mezcladas con prefijos de trigger | Priorizar coincidencias por prefijo del trigger; usar búsqueda en descripción solo como fallback | Corregido |
| BUG-004 | Alta | `src/ui/mod.rs` (`fire_scheduled_task`) | Congelamiento de la UI al ejecutarse una tarea programada | `single_shot_text` se llamaba síncronamente en el hilo principal de `egui` | Ejecución movida a `thread::spawn` con canal `mpsc` (`scheduler_tx`/`scheduler_rx`), contador `scheduler_pending` y `request_repaint_after(15s)` | Corregido |
| BUG-005 | Alta | `src/ui/plugins.rs` (`discover_server`) | Congelamiento de la UI al descubrir servidores MCP | `discover_server` bloqueaba el hilo gráfico durante handshakes `stdio`/HTTP | Movido a `OrbitApp::trigger_mcp_discovery()` en hilo secundario con `mcp_discover_rx` y botón deshabilitado mientras descubre | Corregido |
| BUG-006 | Media | `src/agent/agent_loop.rs:71` | `internet_policy` no se evaluaba para llamadas MCP HTTP | Solo se llamaba a `evaluate_tool_policy("mcp_call")` sin consultar la URL del servidor MCP | Añadida verificación `evaluate_internet(url)` para servidores `mcp__*` con `url` configurada + test unitario | Corregido |
| BUG-007 | Baja | `src/ui/markdown.rs:1` | Warning `unused_imports` (`Color32`) | Importación sobrante tras refactor | Eliminado `Color32` de la línea `use` | Corregido |
| BUG-008 | Baja | `src/ui/plugins.rs:64` | Función `count_hook_handlers` sin usar | El contador de hooks no se mostraba en UI | Conectado al badge del tab `Skills & Rules (x/y) · Hooks (z)` | Corregido |
