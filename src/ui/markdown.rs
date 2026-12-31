use eframe::egui::{self, FontId, RichText, Rounding, Stroke};

use crate::ui::theme::Palette;

/// Rich native egui Markdown renderer supporting:
/// headings (# / ## / ###), bullet & numbered lists, task checkboxes ([ ] / [x]),
/// fenced code blocks with Copy button, tables, blockquotes & GitHub alerts (> [!TIP]),
/// bold/italic/inline code, and clickable links.
pub fn render_markdown(ui: &mut egui::Ui, text: &str, p: &Palette, id_prefix: &str) {
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0usize;

    while i < lines.len() {
        let line = lines[i];

        // 1. Fenced code block
        if let Some(fence_rest) = line.trim_start().strip_prefix("```") {
            let lang = fence_rest.trim();
            i += 1;
            let mut code_lines = Vec::new();
            while i < lines.len() && !lines[i].trim_start().starts_with("```") {
                code_lines.push(lines[i]);
                i += 1;
            }
            if i < lines.len() {
                i += 1;
            }
            let code_text = code_lines.join("\n");
            let copy_id = ui.id().with(format!("{id_prefix}_copied_{i}"));
            let copied_until: f64 = ui.ctx().data(|d| d.get_temp(copy_id).unwrap_or(0.0));
            let now = ui.ctx().input(|inp| inp.time);
            let is_copied = now < copied_until;

            egui::Frame::none()
                .fill(p.bg_sidebar)
                .stroke(Stroke::new(1.0_f32, p.border))
                .rounding(Rounding::same(8.0))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(if lang.is_empty() { "code" } else { lang })
                                .size(10.5)
                                .monospace()
                                .color(p.text_muted),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let label = if is_copied { "Copiado" } else { "Copiar" };
                            if ui
                                .small_button(
                                    RichText::new(label)
                                        .size(10.5)
                                        .color(if is_copied { p.green } else { p.text_muted }),
                                )
                                .clicked()
                            {
                                ui.ctx().copy_text(code_text.clone());
                                ui.ctx().data_mut(|d| d.insert_temp(copy_id, now + 1.5));
                            }
                        });
                    });
                    ui.add_space(4.0);
                    egui::ScrollArea::horizontal()
                        .id_salt(format!("{id_prefix}_code_{i}"))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(&code_text)
                                    .font(FontId::monospace(12.0))
                                    .color(p.text_primary),
                            );
                        });
                });
            ui.add_space(6.0);
            continue;
        }

        // 2. Markdown table (| a | b |)
        if line.trim().starts_with('|')
            && i + 1 < lines.len()
            && lines[i + 1].trim().starts_with('|')
            && lines[i + 1].contains("---")
        {
            let header = split_table_row(line);
            i += 2;
            let mut rows = Vec::new();
            while i < lines.len() && lines[i].trim().starts_with('|') {
                rows.push(split_table_row(lines[i]));
                i += 1;
            }
            egui::Frame::none()
                .fill(p.bg_surface)
                .stroke(Stroke::new(1.0_f32, p.border))
                .rounding(Rounding::same(6.0))
                .inner_margin(6.0)
                .show(ui, |ui| {
                    egui::Grid::new(format!("{id_prefix}_tbl_{i}"))
                        .striped(true)
                        .spacing([14.0, 4.0])
                        .show(ui, |ui| {
                            for h in &header {
                                ui.label(RichText::new(h).strong().size(12.0).color(p.text_primary));
                            }
                            ui.end_row();
                            for r in &rows {
                                for cell in r {
                                    ui.label(RichText::new(cell).size(12.0).color(p.text_primary));
                                }
                                ui.end_row();
                            }
                        });
                });
            ui.add_space(6.0);
            continue;
        }

        // 3. Blockquote / GitHub Alert
        if line.trim_start().starts_with('>') {
            let mut quote_lines = Vec::new();
            while i < lines.len() && lines[i].trim_start().starts_with('>') {
                let q = lines[i].trim_start().trim_start_matches('>').trim_start();
                quote_lines.push(q);
                i += 1;
            }
            let (badge, bar_color) = if let Some(first) = quote_lines.first() {
                if first.starts_with("[!NOTE]") {
                    (Some("NOTE"), p.accent)
                } else if first.starts_with("[!TIP]") {
                    (Some("TIP"), p.green)
                } else if first.starts_with("[!IMPORTANT]") {
                    (Some("IMPORTANT"), p.purple)
                } else if first.starts_with("[!WARNING]") {
                    (Some("WARNING"), p.amber)
                } else if first.starts_with("[!CAUTION]") {
                    (Some("CAUTION"), p.red)
                } else {
                    (None, p.border_active)
                }
            } else {
                (None, p.border_active)
            };

            let resp = egui::Frame::none()
                .fill(p.bg_surface)
                .rounding(Rounding::same(6.0))
                .inner_margin(egui::Margin {
                    left: 12.0,
                    right: 10.0,
                    top: 6.0,
                    bottom: 6.0,
                })
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if let Some(b) = badge {
                        ui.label(RichText::new(b).strong().size(11.0).color(bar_color));
                    }
                    for (idx, ql) in quote_lines.iter().enumerate() {
                        let cleaned = if idx == 0 && badge.is_some() {
                            ql.split_once(']')
                                .map(|(_, rest)| rest.trim())
                                .unwrap_or(ql)
                        } else {
                            ql
                        };
                        if !cleaned.is_empty() {
                            render_inline_spans(ui, cleaned, p, 12.5);
                        }
                    }
                })
                .response;

            let bar = egui::Rect::from_min_max(
                resp.rect.left_top(),
                egui::pos2(resp.rect.left() + 3.0, resp.rect.bottom()),
            );
            ui.painter().rect_filled(bar, 2.0, bar_color);
            ui.add_space(6.0);
            continue;
        }

        // 4. Headings
        let trimmed = line.trim_start();
        if let Some(h) = trimmed.strip_prefix("### ") {
            ui.add_space(4.0);
            ui.label(RichText::new(h).strong().size(14.5).color(p.text_primary));
            i += 1;
            continue;
        }
        if let Some(h) = trimmed.strip_prefix("## ") {
            ui.add_space(6.0);
            ui.label(RichText::new(h).strong().size(16.5).color(p.text_primary));
            i += 1;
            continue;
        }
        if let Some(h) = trimmed.strip_prefix("# ") {
            ui.add_space(6.0);
            ui.label(RichText::new(h).strong().size(19.0).color(p.text_primary));
            i += 1;
            continue;
        }

        // 5. Horizontal rule
        if trimmed == "---" || trimmed == "***" {
            ui.separator();
            i += 1;
            continue;
        }

        // 6. Task checkboxes
        if let Some(rest) = trimmed
            .strip_prefix("- [x] ")
            .or_else(|| trimmed.strip_prefix("- [X] "))
        {
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                ui.label(RichText::new("[x]").monospace().strong().size(12.0).color(p.green));
                render_inline_spans(ui, rest, p, 13.0);
            });
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                ui.label(
                    RichText::new("[ ]")
                        .monospace()
                        .size(12.0)
                        .color(p.text_muted),
                );
                render_inline_spans(ui, rest, p, 13.0);
            });
            i += 1;
            continue;
        }

        // 7. Bullet list
        if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| trimmed.strip_prefix("• "))
        {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(10.0);
                ui.label(RichText::new("•").strong().color(p.accent));
                render_inline_spans(ui, rest, p, 13.2);
            });
            i += 1;
            continue;
        }

        // 8. Empty line
        if trimmed.is_empty() {
            ui.add_space(5.0);
            i += 1;
            continue;
        }

        // 9. Regular paragraph with inline bold, code, and links
        render_inline_spans(ui, line, p, 13.3);
        i += 1;
    }
}

fn split_table_row(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|s| s.trim().to_string())
        .collect()
}

fn render_inline_spans(ui: &mut egui::Ui, line: &str, p: &Palette, size: f32) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let chars: Vec<char> = line.chars().collect();
        let mut idx = 0usize;
        let mut buf = String::new();

        let flush = |ui: &mut egui::Ui, b: &mut String| {
            if !b.is_empty() {
                ui.label(RichText::new(b.as_str()).size(size).color(p.text_primary));
                b.clear();
            }
        };

        while idx < chars.len() {
            // Inline bold **text**
            if idx + 1 < chars.len() && chars[idx] == '*' && chars[idx + 1] == '*' {
                if let Some(end) = find_seq(&chars, idx + 2, &['*', '*']) {
                    flush(ui, &mut buf);
                    let bold: String = chars[idx + 2..end].iter().collect();
                    ui.label(RichText::new(bold).strong().size(size).color(p.text_primary));
                    idx = end + 2;
                    continue;
                }
            }
            // Inline code `code`
            if chars[idx] == '`' {
                if let Some(end) = find_seq(&chars, idx + 1, &['`']) {
                    flush(ui, &mut buf);
                    let code: String = chars[idx + 1..end].iter().collect();
                    ui.label(
                        RichText::new(format!(" {code} "))
                            .font(FontId::monospace(size - 1.0))
                            .background_color(p.bg_elevated)
                            .color(p.accent),
                    );
                    idx = end + 1;
                    continue;
                }
            }
            // Markdown link [label](url)
            if chars[idx] == '[' {
                if let Some(mid) = find_seq(&chars, idx + 1, &[']', '(']) {
                    if let Some(end) = find_seq(&chars, mid + 2, &[')']) {
                        flush(ui, &mut buf);
                        let label: String = chars[idx + 1..mid].iter().collect();
                        let url: String = chars[mid + 2..end].iter().collect();
                        if url.starts_with("http://") || url.starts_with("https://") {
                            ui.hyperlink_to(
                                RichText::new(label).size(size).color(p.accent),
                                url,
                            );
                        } else {
                            ui.label(RichText::new(label).size(size).color(p.accent));
                        }
                        idx = end + 1;
                        continue;
                    }
                }
            }
            // Bare https:// URL
            if chars[idx] == 'h' {
                let slice: String = chars[idx..].iter().collect();
                if slice.starts_with("https://") || slice.starts_with("http://") {
                    let url: String = slice
                        .chars()
                        .take_while(|c| !c.is_whitespace() && *c != ')' && *c != ']')
                        .collect();
                    let url_len = url.chars().count();
                    flush(ui, &mut buf);
                    ui.hyperlink_to(RichText::new(&url).size(size).color(p.accent), &url);
                    idx += url_len;
                    continue;
                }
            }
            buf.push(chars[idx]);
            idx += 1;
        }
        flush(ui, &mut buf);
    });
}

fn find_seq(chars: &[char], start: usize, seq: &[char]) -> Option<usize> {
    if start + seq.len() > chars.len() {
        return None;
    }
    for i in start..=(chars.len() - seq.len()) {
        if &chars[i..i + seq.len()] == seq {
            return Some(i);
        }
    }
    None
}
