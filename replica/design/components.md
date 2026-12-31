# Design System Components — Orbit IDE (egui)

All components render using tokens from `src/ui/theme.rs` (zero hardcoded theme hex values in screens) and pure-Rust vector icons from `src/icons.rs`.

## Primitives
- **SidebarNavItem**: height 30px, radius 6px, states: default / hover / active (`bg_elevated` + left accent bar), icon + label + optional badge count.
- **ChatBubble**: User (right-aligned indented card, `bg_user_msg`, radius 12px), Assistant (clean full-width flow with Orbit dot + timestamp + Markdown body), Tool (collapsible monospace card with status color).
- **MarkdownCodeBlock**: `bg_sidebar` container, border, language badge, `Copiar` button (copies to clipboard with confirmation feedback), monospace selectable text.
- **MarkdownAlert**: Left 3px colored bar (`NOTE` accent, `TIP` green, `IMPORTANT` purple/accent, `WARNING` amber, `CAUTION` red) with tinted background.
- **ComposerCard**: Rounded 12px surface card anchored at bottom (`TopBottomPanel::bottom`), attachment chips strip, floating `/` or `@` autocomplete popover right above, multiline input, `Enviar` / `Detener` button.
- **TelemetryBar**: Below composer — left: Model + thinking_level pill; right: `tok/s`, `Caché %`, circular context ring `%`, Permissions pill.
- **ApprovalBanner**: Amber border card with shield icon, tool name, arguments preview, `Permitir`, `Permitir siempre en proyecto`, `Rechazar`.
- **AskQuestionModal**: Clean centered modal with question text, radio/checkbox options, custom write-in input, `Enviar` / `Omitir`.
- **StatusBadge**: Compact pill (`active` green, `paused` amber, `completed` accent, `error` red, `running` amber, `killed` muted).

## Accessibility (WCAG AA)
- Minimum contrast >= 4.5:1 verified by Rust unit tests in `src/ui/theme.rs` for all 4 theme palettes (`Oscuro`, `Claro`, `Sistema`, `Clásico`).
- Keyboard shortcuts: `Ctrl+Enter` send, `Ctrl+N` new conversation, `Ctrl+B` toggle sidebar/aux, `Esc` dismiss popovers/modals, `Tab`/`Up`/`Down`/`Enter` navigate `/` and `@` autocomplete menus.
- Focus rings via `border_active` on hovered/active interactive pills.
