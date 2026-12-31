# Orbit (Rust / egui)

Clean-room native desktop agentic coding workspace built in Rust (`eframe`/`egui`).

## Features
- **Clean Antigravity-style UI:** Crisp vector icons, centered chat canvas, optional right panel (`Editor / Diff`, `Terminal`, `Herramientas`), and bottom bar anchored below the prompt box.
- **Inline Model Selector & Reasoning Slider:** Click the model pill to pick `Gemini Neon`, `Gemini Carbon`, `Gemini Helium`, `Gemini Hydrogen`, `Claude`, or `GPT-4o`, adjust `thinking_level` (`Low` / `Medium` / `High` / `Extra`), and refresh live models from your API.
- **Live Telemetry:** Real `tok/s`, `Caché %`, and context ring `%` measured from API responses.
- **Permission Modes:** `Solicitar revisión`, `Predeterminado`, and `Turbo`, with inline `Permitir` / `Rechazar` confirmation banners.
- **Themes:** `Oscuro`, `Claro`, `Sistema`, and `Clásico` in `Ajustes`.
- **Native `SKILL.md` Loader & Tool Calling:** `list_dir`, `read_file`, `write_file` (with unified diffs), `search_text`, `run_command`, `update_steps`.

## Windows: Doble clic + Auto-actualización (`.exe`)
Cada `git push` a `main` compila automáticamente **`orbit-ide.exe`** en GitHub Actions y lo publica en la release `latest`.

Ejecuta esto **una sola vez** en PowerShell para crear `Orbit.bat` en tu Escritorio:
```powershell
New-Item -ItemType Directory -Force -Path "$env:LOCALAPPDATA\OrbitIDE" | Out-Null
Invoke-WebRequest -Uri "https://raw.githubusercontent.com/torek321/orbit-ide/main/launcher/Orbit-Launcher.ps1" -OutFile "$env:LOCALAPPDATA\OrbitIDE\Orbit-Launcher.ps1" -UseBasicParsing
Invoke-WebRequest -Uri "https://raw.githubusercontent.com/torek321/orbit-ide/main/Orbit.bat" -OutFile "$HOME\Desktop\Orbit.bat" -UseBasicParsing
```
A partir de ahí, **solo haz doble clic en `Orbit.bat`** en tu Escritorio:
- Revisa en <1s si hay una versión nueva en GitHub.
- Si la hay, descarga el nuevo `orbit-ide.exe` automáticamente (sin recompilar en tu PC).
- Abre Orbit directo.

## Manual Build & Run
```bash
cargo build --release
./target/release/orbit-ide
```

## Tests
```bash
cargo test
```
