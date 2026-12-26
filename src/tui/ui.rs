//! TUI rendering

use crate::model::profile::ListItem as ProfileListItem;
use crate::model::EntryType;
use crate::tui::app::TuiApp;
use crate::tui::state::AppMode;
use ratatui::prelude::*;
use ratatui::widgets::*;
use unicode_width::UnicodeWidthStr;

/// True when the NO_COLOR convention (https://no-color.org) is in effect.
fn no_color() -> bool {
    static FLAG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FLAG.get_or_init(|| std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()))
}

/// Degrade the rendered frame to monochrome under NO_COLOR. Colored
/// backgrounds carry focus/selection/status semantics, so they map to
/// REVERSED — the focus cursor must stay findable without color.
fn strip_colors(buf: &mut Buffer) {
    for cell in &mut buf.content {
        if cell.bg != Color::Reset {
            // Toggle, not insert: a caret that is already REVERSED on a colored
            // bar must stay distinguishable when the bar itself becomes reversed.
            cell.modifier.toggle(Modifier::REVERSED);
        }
        cell.fg = Color::Reset;
        cell.bg = Color::Reset;
    }
}

/// Map entry type to its display color (replicating pre-redesign scheme)
fn type_color(et: &EntryType) -> Color {
    match et {
        EntryType::Alias => Color::Green,
        EntryType::Function => Color::LightBlue,
        EntryType::EnvVar => Color::Yellow,
        EntryType::Source => Color::Magenta,
        EntryType::Code => Color::Cyan,
        EntryType::Comment => Color::White,
        EntryType::ScriptBlock => Color::LightMagenta,
    }
}

/// Format line number display
fn format_line_info(entry: &crate::model::Entry) -> String {
    match (entry.line_number, entry.end_line) {
        (Some(start), Some(end)) if end > start => format!("{}-{}", start, end),
        (Some(line), _) => format!("{}", line),
        (None, _) => "-".to_string(),
    }
}

/// Sanitise a string for single-line terminal display.
///
/// Escapes line breaks (`\r\n`, `\r`, `\n`) to a literal `\n` marker and drops
/// any remaining control characters. Without this, a stray carriage return from
/// a CRLF (Windows) config file moves the cursor to column 0 mid-row and corrupts
/// the rendered list ("screen tearing").
fn sanitize_inline(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push_str("\\n");
            }
            '\n' => out.push_str("\\n"),
            c if c.is_control() => {} // drop other control chars (e.g. \t, \0)
            c => out.push(c),
        }
    }
    out
}

/// Truncate and sanitise value for single-line display
fn format_value_display(value: &str) -> String {
    let v = sanitize_inline(value);
    if v.chars().count() > 100 {
        format!("{}...", v.chars().take(97).collect::<String>())
    } else {
        v
    }
}

/// Column offset (in cells) from the start of an entry row to the VALUE column:
/// prefix `"  "` (2) + NAME(20) + ` ` + TYPE(10) + ` ` + LINE(10) + ` ` = 45, plus
/// 4 when the entry sits inside a group (the extra indent).
fn value_col_start(indented: bool) -> usize {
    45 + if indented { 4 } else { 0 }
}

/// True when file `fi` lives inside a Dir group (rendered with extra indent).
fn entry_indented(app: &TuiApp, fi: usize) -> bool {
    app.profile.tree.iter().any(
        |n| matches!(n, crate::model::profile::TreeNode::Dir(g) if g.file_indices.contains(&fi)),
    )
}

/// Width (in cells) of the VALUE column available to the inline editor for the
/// entry currently being edited. Used by the event loop to clamp the viewport.
pub fn inline_value_width(area_width: u16, app: &TuiApp) -> usize {
    let indented = app
        .inline_edit
        .as_ref()
        .is_some_and(|e| entry_indented(app, e.fi));
    (area_width as usize).saturating_sub(value_col_start(indented))
}

/// Reverse-highlighted window of `buffer` starting at `scroll`, `width` columns
/// wide, with the char at `cursor` block-highlighted (a trailing space when the
/// cursor is past the end). No glyph is inserted, so characters never shift.
/// (Ported from confy.)
fn inline_field_spans(
    buffer: &str,
    cursor: usize,
    scroll: usize,
    width: usize,
) -> Vec<Span<'static>> {
    let chars: Vec<char> = buffer.chars().collect();
    let len = chars.len();
    let cur = cursor.min(len);
    let w = width.max(1);
    let start = scroll.min(len);
    let end = (start + w).min(len);
    let rev = Style::default().add_modifier(Modifier::REVERSED);
    let mut spans: Vec<Span> = Vec::with_capacity(end - start + 1);
    for (j, ch) in chars[start..end].iter().enumerate() {
        let s = ch.to_string();
        if start + j == cur {
            spans.push(Span::styled(s, rev));
        } else {
            spans.push(Span::raw(s));
        }
    }
    if cur == len && cur >= start && cur < start + w {
        spans.push(Span::styled(" ", rev));
    }
    spans
}

/// Position hint for the inline editor, shown in the status bar:
/// `col {caret}/{len}` (1-based caret column over total chars) always, plus the
/// 1-based visible char window `⟨start–end⟩` when the value overflows the column.
fn inline_position_hint(cursor: usize, scroll: usize, len: usize, width: usize) -> String {
    let col = cursor.min(len) + 1; // 1-based caret column (len+1 when at the end)
    if len < width {
        format!("col {col}/{len}")
    } else {
        let start = scroll.min(len);
        let end = (start + width.max(1)).min(len);
        format!("col {col}/{len}  ⟨{}–{}⟩", start + 1, end)
    }
}

/// Build spans for a string with highlighted character positions.
/// Characters at `highlight_indices` get `hl_style`, others get `normal_style`.
fn build_highlighted_spans<'a>(
    text: &str,
    highlight_indices: &[usize],
    normal_style: Style,
    hl_style: Style,
) -> Vec<Span<'a>> {
    if highlight_indices.is_empty() {
        return vec![Span::styled(text.to_string(), normal_style)];
    }

    let hl_set: std::collections::HashSet<usize> = highlight_indices.iter().copied().collect();
    let mut spans = Vec::new();
    let mut current = String::new();
    let mut current_is_hl = false;

    for (i, ch) in text.chars().enumerate() {
        let is_hl = hl_set.contains(&i);
        if i == 0 {
            current_is_hl = is_hl;
        }
        if is_hl != current_is_hl {
            if !current.is_empty() {
                let style = if current_is_hl {
                    hl_style
                } else {
                    normal_style
                };
                spans.push(Span::styled(std::mem::take(&mut current), style));
            }
            current_is_hl = is_hl;
        }
        current.push(ch);
    }
    if !current.is_empty() {
        let style = if current_is_hl {
            hl_style
        } else {
            normal_style
        };
        spans.push(Span::styled(current, style));
    }
    spans
}

pub fn draw(f: &mut Frame, app: &mut TuiApp) {
    let has_search = app.search.is_some();
    let constraints = if has_search {
        vec![
            Constraint::Length(1), // title bar
            Constraint::Min(1),    // main list
            Constraint::Length(1), // search bar
            Constraint::Length(1), // status bar
        ]
    } else {
        vec![
            Constraint::Length(1), // title bar
            Constraint::Min(1),    // main list
            Constraint::Length(1), // status bar
        ]
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(f.area());

    draw_title(f, chunks[0], app);
    draw_list(f, chunks[1], app);

    if has_search {
        draw_search_bar(f, chunks[2], app);
        draw_status(f, chunks[3], app);
    } else {
        draw_status(f, chunks[2], app);
    }

    // Draw confirmation popups on top
    match &app.mode {
        AppMode::ConfirmDelete
        | AppMode::ConfirmQuit
        | AppMode::ConfirmRemoveFile
        | AppMode::ConfirmRemoveGroup
        | AppMode::ConfirmCreateFile
        | AppMode::ConfirmDeleteFile
        | AppMode::ConfirmOverwrite => {
            draw_confirm_popup(f, f.area(), app);
        }
        AppMode::ShowingDetail => {
            draw_detail_popup(f, f.area(), app);
        }
        AppMode::ShowingHelp => {
            draw_help_popup(f, f.area(), app);
        }
        AppMode::SelectingSnippet => {
            draw_snippet_popup(f, f.area(), app);
        }
        AppMode::TextInput => {
            draw_text_input_popup(f, f.area(), app);
        }
        _ => {}
    }

    if no_color() {
        strip_colors(f.buffer_mut());
    }
}

fn draw_title(f: &mut Frame, area: Rect, app: &TuiApp) {
    let shell_name = app.profile.shell_type.name();
    let version = env!("CARGO_PKG_VERSION");
    let prefix_len = (shell_name.len() + 16 + version.len()) as u16;
    let dash_count = area.width.saturating_sub(prefix_len) as usize;
    let line = Line::from(vec![
        Span::raw(format!(" wenv — {} ", shell_name)),
        Span::raw("─".repeat(dash_count)),
        Span::styled(format!(" v{} ", version), Style::default().fg(Color::Gray)),
    ]);
    let block = Block::default().style(Style::default().bg(Color::Blue).fg(Color::White));
    let text = Paragraph::new(line).block(block);
    f.render_widget(text, area);
}

fn draw_list(f: &mut Frame, area: Rect, app: &TuiApp) {
    // Reserve rows for fixed header (1) + separator (1)
    let header_height: u16 = 2;
    if area.height <= header_height {
        return;
    }

    let header_area = Rect::new(area.x, area.y, area.width, header_height);
    let list_area = Rect::new(
        area.x,
        area.y + header_height,
        area.width,
        area.height - header_height,
    );

    // --- Fixed column header ---
    let header_line = Line::from(vec![
        Span::raw("  "), // indent to match entry prefix
        Span::styled(
            pad_display(app.messages.get("header_name"), 20),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
        Span::styled(
            pad_display(app.messages.get("header_type"), 10),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
        Span::styled(
            pad_display(app.messages.get("header_line"), 10),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" "),
        Span::styled(
            app.messages.get("header_value"),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
    ]);
    let separator_line = Line::from(Span::styled(
        "─".repeat(area.width as usize),
        Style::default().fg(Color::DarkGray),
    ));
    let header_widget = Paragraph::new(vec![header_line, separator_line]);
    f.render_widget(header_widget, header_area);

    // --- Entry list ---
    let items: Vec<ratatui::widgets::ListItem> = app
        .visible_items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let is_cursor = i == app.cursor;
            let is_selected = app.selection.is_selected(i);
            let is_move_target = (app.mode == AppMode::Moving
                && app
                    .move_state
                    .as_ref()
                    .is_some_and(|ms| ms.insertion_cursor == i))
                || (app.mode == AppMode::MovingFile
                    && app
                        .file_move_state
                        .as_ref()
                        .is_some_and(|fms| fms.insertion_cursor == i));
            // During copy/cut placement, the source entries are marked blue.
            let is_move_source = app.mode == AppMode::Moving
                && matches!(item, ProfileListItem::Entry(fi, ei)
                    if app.move_state.as_ref().is_some_and(|ms|
                        ms.source_items.contains(&(*fi, *ei))));

            match item {
                ProfileListItem::FileHeader(fi) => {
                    let in_group = app.profile.tree.iter().any(|n|
                        matches!(n, crate::model::profile::TreeNode::Dir(g) if g.file_indices.contains(fi))
                    );
                    let indent = if in_group { "  " } else { "" };
                    let file = &app.profile.files[*fi];
                    let icon = if file.expanded { "▼" } else { "▶" };
                    let dirty = if file.dirty { " ●" } else { "" };
                    let readonly = if !file.writable { " 🔒" } else { "" };
                    let entries_badge =
                        app.messages.fmt("list_entries_count", &[&file.entry_count()]);
                    let text = format!(
                        "{}📜 {} {} {}{}{}",
                        indent,
                        icon,
                        file.display_name(),
                        entries_badge,
                        dirty,
                        readonly
                    );

                    let mut style = if !file.writable {
                        if is_cursor {
                            Style::default()
                                .bg(Color::DarkGray)
                                .fg(Color::White)
                                .add_modifier(Modifier::BOLD)
                        } else {
                            Style::default()
                                .fg(Color::DarkGray)
                                .add_modifier(Modifier::BOLD)
                        }
                    } else if is_cursor {
                        Style::default()
                            .bg(Color::DarkGray)
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD)
                    };

                    if is_move_target {
                        style = style.bg(Color::Green).fg(Color::Black);
                    }

                    ratatui::widgets::ListItem::new(text).style(style)
                }
                ProfileListItem::Entry(fi, ei) => {
                    let in_group = app.profile.tree.iter().any(|n|
                        matches!(n, crate::model::profile::TreeNode::Dir(g) if g.file_indices.contains(fi))
                    );
                    let entry_indent = if in_group { "    " } else { "" };
                    let file = &app.profile.files[*fi];
                    let entry = &file.entries[*ei];
                    let is_readonly = !file.writable;

                    let prefix = if is_selected { format!("{}● ", entry_indent) } else { format!("{}  ", entry_indent) };
                    let name_str = pad_display(&sanitize_inline(&entry.name), 20);
                    let type_str = format!("{:<10}", entry.entry_type.to_string());
                    let line_str = format!("{:<10}", format_line_info(entry));
                    let value_str = format_value_display(&entry.value);
                    let tc = type_color(&entry.entry_type);

                    // In filter mode, all visible entries are matches — apply keyword highlight.
                    let filter_active = app.search.as_ref().is_some_and(|s| !s.query.is_empty());

                    // Inline editor: this row's VALUE column becomes a live buffer.
                    let inline = if app.mode == AppMode::InlineEdit {
                        app.inline_edit
                            .as_ref()
                            .filter(|e| e.fi == *fi && e.ei == *ei)
                    } else {
                        None
                    };

                    // Build line with per-character highlighting when filter is active
                    let line = if let Some(e) = inline {
                        let width = (area.width as usize).saturating_sub(value_col_start(in_group));
                        let mut spans = vec![
                            Span::raw(prefix.to_string()),
                            Span::styled(name_str, Style::default().fg(Color::White)),
                            Span::raw(" "),
                            Span::styled(
                                type_str,
                                Style::default().fg(tc).add_modifier(Modifier::BOLD),
                            ),
                            Span::raw(" "),
                            Span::styled(line_str, Style::default().fg(Color::Gray)),
                            Span::raw(" "),
                        ];
                        spans.extend(inline_field_spans(&e.buffer, e.cursor, e.scroll, width));
                        Line::from(spans)
                    } else if is_readonly {
                        let grey = if is_cursor {
                            Style::default().fg(Color::Gray)
                        } else {
                            Style::default().fg(Color::DarkGray)
                        };
                        Line::from(vec![
                            Span::raw(prefix.to_string()),
                            Span::styled(name_str, grey),
                            Span::raw(" "),
                            Span::styled(type_str, grey),
                            Span::raw(" "),
                            Span::styled(line_str, grey),
                            Span::raw(" "),
                            Span::styled(value_str, grey),
                        ])
                    } else if filter_active {
                        let hl_style = Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD);
                        let char_indices = app
                            .search
                            .as_ref()
                            .and_then(|s| s.matched_char_indices(*fi, *ei, entry.name.chars().count()));
                        let (name_hl, value_hl) = char_indices.unwrap_or_default();

                        let name_normal = Style::default().fg(Color::White);
                        let value_normal = Style::default().fg(Color::Gray);

                        let mut spans = vec![Span::raw(prefix.to_string())];
                        spans.extend(build_highlighted_spans(
                            &name_str,
                            &name_hl,
                            name_normal,
                            hl_style,
                        ));
                        spans.push(Span::raw(" "));
                        spans.push(Span::styled(
                            type_str,
                            Style::default().fg(tc).add_modifier(Modifier::BOLD),
                        ));
                        spans.push(Span::raw(" "));
                        spans.push(Span::styled(line_str, Style::default().fg(Color::Gray)));
                        spans.push(Span::raw(" "));
                        spans.extend(build_highlighted_spans(
                            &value_str,
                            &value_hl,
                            value_normal,
                            hl_style,
                        ));
                        Line::from(spans)
                    } else {
                        Line::from(vec![
                            Span::raw(prefix.to_string()),
                            Span::styled(name_str, Style::default().fg(Color::White)),
                            Span::raw(" "),
                            Span::styled(
                                type_str,
                                Style::default().fg(tc).add_modifier(Modifier::BOLD),
                            ),
                            Span::raw(" "),
                            Span::styled(line_str, Style::default().fg(Color::Gray)),
                            Span::raw(" "),
                            Span::styled(value_str, Style::default().fg(Color::Gray)),
                        ])
                    };

                    // Row background: use normal cursor/selection styling in all modes.
                    // While inline-editing this row, drop the cursor background so the
                    // reverse-video block cursor in the VALUE column stays legible.
                    let mut style = if inline.is_some() {
                        Style::default()
                    } else {
                        match (is_cursor, is_selected) {
                            (true, _) => Style::default()
                                .bg(Color::Blue)
                                .fg(Color::White)
                                .add_modifier(Modifier::BOLD),
                            (false, true) => Style::default()
                                .bg(Color::DarkGray)
                                .add_modifier(Modifier::BOLD),
                            (false, false) => Style::default(),
                        }
                    };

                    // Source rows blue; target row green (green wins if they coincide).
                    if is_move_source {
                        style = style
                            .bg(Color::Blue)
                            .fg(Color::White)
                            .add_modifier(Modifier::BOLD);
                    }
                    if is_move_target {
                        style = style.bg(Color::Green).fg(Color::Black);
                    }

                    ratatui::widgets::ListItem::new(line).style(style)
                }
                ProfileListItem::DirHeader(ti) => {
                    let group = if let Some(crate::model::profile::TreeNode::Dir(g)) = app.profile.tree.get(*ti) {
                        g
                    } else {
                        return ratatui::widgets::ListItem::new("").style(Style::default());
                    };
                    let icon = if group.expanded { "▼" } else { "▶" };
                    let files_badge =
                        app.messages.fmt("list_files_count", &[&group.file_indices.len()]);
                    let text = format!("📁 {} {} {}", icon, group.display_label, files_badge);
                    let style = if is_move_target {
                        Style::default().fg(Color::Black).bg(Color::Green)
                    } else if is_cursor {
                        Style::default().fg(Color::Black).bg(Color::Cyan)
                    } else {
                        Style::default().fg(Color::Cyan)
                    };
                    ratatui::widgets::ListItem::new(text).style(style)
                }
            }
        })
        .collect();

    let list = List::new(items).block(Block::default().borders(Borders::NONE));

    let mut list_state = ratatui::widgets::ListState::default();
    list_state.select(Some(app.followed_row()));
    *list_state.offset_mut() = app.scroll_offset;

    f.render_stateful_widget(list, list_area, &mut list_state);
}

fn draw_status(f: &mut Frame, area: Rect, app: &TuiApp) {
    let status = if let Some(e) = app
        .inline_edit
        .as_ref()
        .filter(|_| app.mode == AppMode::InlineEdit)
    {
        let width = inline_value_width(area.width, app);
        let len = e.buffer.chars().count();
        let pos = inline_position_hint(e.cursor, e.scroll, len, width);
        app.messages.fmt("status_inline_editing", &[&pos])
    } else if app.mode == AppMode::Moving {
        // Persistent placement hint (the per-keypress message gets cleared on nav).
        let is_cut = app.move_state.as_ref().is_some_and(|ms| ms.cut);
        if is_cut {
            app.messages.get("status_moving").to_string()
        } else {
            app.messages.get("status_copying").to_string()
        }
    } else if app.mode == AppMode::MovingFile {
        app.messages.get("status_moving_file").to_string()
    } else if let Some(msg) = &app.message {
        msg.clone()
    } else {
        let total = app.profile.total_entries();
        let files = app.profile.files.len();
        if app.selection.selected_count() > 0 {
            app.messages.fmt(
                "status_selected",
                &[&app.selection.selected_count(), &files, &total],
            )
        } else {
            app.messages.fmt("status_normal", &[&files, &total])
        }
    };
    let text = Paragraph::new(status).style(Style::default().bg(Color::DarkGray).fg(Color::White));
    f.render_widget(text, area);
}

fn draw_confirm_popup(f: &mut Frame, area: Rect, app: &TuiApp) {
    let default_prompt = app.messages.get("popup_confirm_prompt");
    let msg = app.message.as_deref().unwrap_or(default_prompt);

    let lines: Vec<&str> = msg.split('\n').collect();
    // Display width (cells), not byte length — CJK text is double-width.
    let max_line_width = lines.iter().map(|l| l.width()).max().unwrap_or(20);

    let popup_width = ((max_line_width as u16) + 4).min(area.width.saturating_sub(4));
    let popup_height = ((lines.len() as u16) + 2).min(area.height.saturating_sub(2));
    let x = (area.width.saturating_sub(popup_width)) / 2;
    let y = (area.height.saturating_sub(popup_height)) / 2;
    let popup_area = Rect::new(x, y, popup_width, popup_height);

    f.render_widget(Clear, popup_area);

    let title = match &app.mode {
        AppMode::ConfirmDelete | AppMode::ConfirmDeleteFile => {
            app.messages.get("tui_confirm_delete_title")
        }
        AppMode::ConfirmQuit => app.messages.get("popup_title_unsaved_changes"),
        _ => app.messages.get("popup_title_confirm"),
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Red));

    let text_lines: Vec<Line> = lines.iter().map(|l| Line::from(*l)).collect();
    let text = Paragraph::new(text_lines)
        .block(block)
        .alignment(Alignment::Center);
    f.render_widget(text, popup_area);
}

fn draw_search_bar(f: &mut Frame, area: Rect, app: &TuiApp) {
    if let Some(search) = &app.search {
        let match_count = search.matches.len();
        if app.mode == AppMode::FilterInput {
            // Editable field: block caret at the caret position (not always at
            // the end), with the query window scrolled to keep it visible.
            let prefix = " / ";
            let suffix = app.messages.fmt("search_matches", &[&match_count]);
            let field_width = (area.width as usize)
                .saturating_sub(prefix.width() + suffix.width())
                .max(1);
            let len = search.query.chars().count();
            let cursor = search.cursor.min(len);
            let scroll = (cursor + 1).saturating_sub(field_width);
            let mut spans = vec![Span::raw(prefix)];
            spans.extend(inline_field_spans(
                &search.query,
                cursor,
                scroll,
                field_width,
            ));
            spans.push(Span::raw(suffix));
            let style = Style::default().bg(Color::Black).fg(Color::Yellow);
            f.render_widget(Paragraph::new(Line::from(spans)).style(style), area);
        } else {
            // FilterActive: show filter badge with Esc hint
            let text = app
                .messages
                .fmt("search_filter_active", &[&search.query, &match_count]);
            let style = Style::default().bg(Color::Black).fg(Color::Cyan);
            f.render_widget(Paragraph::new(text).style(style), area);
        }
    }
}

fn draw_text_input_popup(f: &mut Frame, area: Rect, app: &TuiApp) {
    if let Some(input) = &app.text_input {
        let popup_width = (area.width.saturating_sub(8)).clamp(20, 80).min(area.width);
        let popup_height = 3u16.min(area.height); // 1 input row + top/bottom border
        let x = (area.width.saturating_sub(popup_width)) / 2;
        let y = (area.height.saturating_sub(popup_height)) / 2;
        let popup_area = Rect::new(x, y, popup_width, popup_height);

        f.render_widget(Clear, popup_area);

        let block = Block::default()
            .title(format!(" {} ", input.prompt.trim_end_matches([':', ' '])))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan));

        let inner = block.inner(popup_area);
        f.render_widget(block, popup_area);

        // Horizontal scroll (derived, not stored): keep the caret visible when
        // the value overflows the field. `cursor_pos` is a char index.
        let width = inner.width as usize;
        let chars: Vec<char> = input.value.chars().collect();
        let cursor = input.cursor_pos.min(chars.len());
        let scroll = (cursor + 1).saturating_sub(width.max(1));
        let visible: String = chars[scroll.min(chars.len())..].iter().collect();
        let text = Paragraph::new(visible).style(Style::default().fg(Color::White));
        f.render_widget(text, inner);

        // Caret cell offset in display cells (CJK chars are double-width).
        let pre: String = chars[scroll.min(chars.len())..cursor].iter().collect();
        let cursor_x = inner.x + pre.width() as u16;
        f.set_cursor_position((
            cursor_x.min(inner.x + inner.width.saturating_sub(1)),
            inner.y,
        ));
    }
}

fn draw_detail_popup(f: &mut Frame, area: Rect, app: &mut TuiApp) {
    // Get the entry at cursor
    let (fi, ei) = match app.visible_items.get(app.cursor) {
        Some(ProfileListItem::Entry(fi, ei)) => (*fi, *ei),
        _ => return,
    };
    let file = &app.profile.files[fi];
    let entry = &file.entries[ei];

    // Build content lines
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(vec![
        Span::styled(
            app.messages.get("detail_file"),
            Style::default().fg(Color::Yellow),
        ),
        Span::raw(file.display_name()),
    ]));
    lines.push(Line::from(vec![
        Span::styled(
            app.messages.get("detail_type"),
            Style::default().fg(Color::Yellow),
        ),
        Span::raw(entry.entry_type.to_string()),
    ]));
    lines.push(Line::from(vec![
        Span::styled(
            app.messages.get("detail_name"),
            Style::default().fg(Color::Yellow),
        ),
        Span::raw(&entry.name),
    ]));
    lines.push(Line::from(vec![
        Span::styled(
            app.messages.get("detail_lines"),
            Style::default().fg(Color::Yellow),
        ),
        Span::raw(match (entry.line_number, entry.end_line) {
            (Some(start), Some(end)) => format!("{}-{}", start, end),
            (Some(start), None) => format!("{}", start),
            _ => app.messages.get("detail_lines_unknown").to_string(),
        }),
    ]));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        app.messages.get("detail_value"),
        Style::default().fg(Color::Yellow),
    )));

    // Split value by \n and show each line (trim trailing \r from CRLF files)
    for line in entry.value.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        lines.push(Line::from(Span::raw(format!("  {}", line))));
    }

    // Size popup to content, max 80% of screen
    let max_width = (area.width * 4 / 5).max(20);
    let max_height = (area.height * 4 / 5).max(6);
    let popup_width = max_width.min(area.width);
    let inner_width = (popup_width - 2).max(1);
    let paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });
    let visual_line_count = paragraph.line_count(inner_width);

    let needs_scroll = visual_line_count + 2 > max_height as usize;
    let inner_height = if needs_scroll {
        max_height - 2
    } else {
        visual_line_count as u16
    };
    let popup_height = inner_height + 2;

    let max_scroll = (visual_line_count as u16).saturating_sub(inner_height);
    app.detail_scroll_offset = app.detail_scroll_offset.min(max_scroll);
    app.detail_page_size = inner_height.saturating_sub(1).max(1);

    let x = (area.width.saturating_sub(popup_width)) / 2;
    let y = (area.height.saturating_sub(popup_height)) / 2;
    let popup_area = area.intersection(Rect::new(x, y, popup_width, popup_height));

    f.render_widget(Clear, popup_area);

    let block = Block::default()
        .title(app.messages.fmt(
            "detail_title_hint",
            &[&app.messages.get("tui_entry_details_title")],
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let mut paragraph = paragraph.block(block);
    if needs_scroll {
        paragraph = paragraph.scroll((app.detail_scroll_offset, 0));
    }
    f.render_widget(paragraph, popup_area);
}

fn draw_help_popup(f: &mut Frame, area: Rect, app: &mut TuiApp) {
    let lines = vec![
        Line::from(Span::styled(
            app.messages.get("help_section_nav"),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(app.messages.get("help_nav_up_down")),
        Line::from(app.messages.get("help_nav_page")),
        Line::from(app.messages.get("help_nav_home_end")),
        Line::from(app.messages.get("help_nav_toggle")),
        Line::from(app.messages.get("help_nav_collapse_expand")),
        Line::from(""),
        Line::from(Span::styled(
            app.messages.get("help_section_selection"),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(app.messages.get("help_sel_toggle")),
        Line::from(app.messages.get("help_sel_range")),
        Line::from(""),
        Line::from(Span::styled(
            app.messages.get("help_section_editing"),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(app.messages.get("help_edit_inline")),
        Line::from(app.messages.get("help_edit_external")),
        Line::from(app.messages.get("help_edit_add")),
        Line::from(app.messages.get("help_edit_new_file")),
        Line::from(app.messages.get("help_edit_delete")),
        Line::from(app.messages.get("help_edit_copy")),
        Line::from(app.messages.get("help_edit_cut")),
        Line::from(app.messages.get("help_edit_cut_hint")),
        Line::from(app.messages.get("help_edit_move_file")),
        Line::from(app.messages.get("help_edit_undo")),
        Line::from(app.messages.get("help_edit_redo")),
        Line::from(app.messages.get("help_edit_remark")),
        Line::from(""),
        Line::from(Span::styled(
            app.messages.get("help_section_other"),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(app.messages.get("help_other_filter")),
        Line::from(app.messages.get("help_other_save")),
        Line::from(app.messages.get("help_other_quit")),
        Line::from(app.messages.get("help_other_help")),
        Line::from(""),
        Line::from(Span::styled(
            app.messages.get("help_section_about"),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )),
        // Single-sourced from Cargo.toml at build time.
        Line::from(app.messages.fmt(
            "help_about_version",
            &[&env!("CARGO_PKG_VERSION"), &env!("CARGO_PKG_DESCRIPTION")],
        )),
        Line::from(
            app.messages
                .fmt("help_about_author", &[&env!("CARGO_PKG_AUTHORS")]),
        ),
        Line::from(
            app.messages
                .fmt("help_about_license", &[&env!("CARGO_PKG_LICENSE")]),
        ),
        Line::from(format!("  {}", env!("CARGO_PKG_REPOSITORY"))),
        Line::from(""),
        Line::from(Span::styled(
            app.messages.get("help_section_privacy"),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(app.messages.get("help_privacy_offline")),
    ];

    // Size to content, max 80% of the screen; scroll when it doesn't fit
    // (mirrors the detail popup; they share scroll state and page size).
    let max_width = (area.width * 4 / 5).max(1).min(area.width);
    let max_height = (area.height * 4 / 5).max(3).min(area.height);
    let popup_width = 62u16.min(max_width);
    let inner_width = popup_width.saturating_sub(2).max(1);
    let paragraph = Paragraph::new(lines).wrap(Wrap { trim: false });
    let visual_line_count = paragraph.line_count(inner_width);

    let needs_scroll = visual_line_count + 2 > max_height as usize;
    let inner_height = if needs_scroll {
        max_height.saturating_sub(2)
    } else {
        visual_line_count as u16
    };
    let popup_height = inner_height + 2;

    let max_scroll = (visual_line_count as u16).saturating_sub(inner_height);
    app.detail_scroll_offset = app.detail_scroll_offset.min(max_scroll);
    app.detail_page_size = inner_height.saturating_sub(1).max(1);

    let x = (area.width.saturating_sub(popup_width)) / 2;
    let y = (area.height.saturating_sub(popup_height)) / 2;
    let popup_area = area.intersection(Rect::new(x, y, popup_width, popup_height));

    f.render_widget(Clear, popup_area);

    let block = Block::default()
        .title(app.messages.get("help_popup_title"))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let mut paragraph = paragraph.block(block);
    if needs_scroll {
        paragraph = paragraph.scroll((app.detail_scroll_offset, 0));
    }
    f.render_widget(paragraph, popup_area);
}

fn draw_snippet_popup(f: &mut Frame, area: Rect, app: &TuiApp) {
    let snippets = &app.snippets;
    if snippets.is_empty() {
        return;
    }

    let hint_line = app.messages.get("snippet_hint");
    let mut lines: Vec<Line> = Vec::new();

    let name_width = snippets.iter().map(|s| s.name.width()).max().unwrap_or(0);

    for (i, snippet) in snippets.iter().enumerate() {
        let is_selected = i == app.snippet_cursor;
        let name_part = format!("  {:<width$}", snippet.name, width = name_width);
        let desc_part = if snippet.description.is_empty() {
            String::new()
        } else {
            format!(" \u{2014} {}", snippet.description)
        };

        let style = if is_selected {
            Style::default().add_modifier(Modifier::REVERSED)
        } else {
            Style::default()
        };

        lines.push(Line::from(Span::styled(
            format!("{}{}", name_part, desc_part),
            style,
        )));
    }

    // Blank separator + hint
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        hint_line,
        Style::default().fg(Color::DarkGray),
    )));

    // Calculate popup size
    let max_line_width = snippets
        .iter()
        .map(|s| name_width + 3 + s.description.width())
        .max()
        .unwrap_or(20)
        .max(hint_line.width());
    let content_lines = lines.len() as u16;
    let popup_width = ((max_line_width as u16) + 4)
        .min((area.width * 4) / 5)
        .min(area.width.saturating_sub(4));
    let max_height = (area.height * 4) / 5;
    let popup_height = (content_lines + 2).min(max_height);

    let x = (area.width.saturating_sub(popup_width)) / 2;
    let y = (area.height.saturating_sub(popup_height)) / 2;
    let popup_area = Rect::new(x, y, popup_width, popup_height);

    f.render_widget(Clear, popup_area);

    let block = Block::default()
        .title(app.messages.get("snippet_title"))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let inner_height = popup_height.saturating_sub(2);
    let snippet_count = snippets.len() as u16;
    let max_scroll = snippet_count.saturating_sub(inner_height.saturating_sub(2));
    let scroll_offset = app.snippet_scroll_offset.min(max_scroll as usize) as u16;

    let mut paragraph = Paragraph::new(lines).block(block);
    if max_scroll > 0 {
        paragraph = paragraph.scroll((scroll_offset, 0));
    }
    f.render_widget(paragraph, popup_area);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_strips_crlf_and_control_chars() {
        // CRLF (Windows) collapses to a single \n marker — no stray \r reaches the terminal
        assert_eq!(sanitize_inline("a\r\nb"), "a\\nb");
        // Lone carriage return is escaped, not passed through
        assert_eq!(sanitize_inline("new(\rvvvv"), "new(\\nvvvv");
        // LF escaped
        assert_eq!(sanitize_inline("a\nb"), "a\\nb");
        // Other control chars (tab, NUL) are dropped
        assert_eq!(sanitize_inline("a\tb\0c"), "abc");
        // No \r ever survives in the output
        assert!(!sanitize_inline("x\r\ny\rz").contains('\r'));
    }

    #[test]
    fn format_value_display_sanitizes_and_truncates() {
        assert_eq!(format_value_display("line1\r\nline2"), "line1\\nline2");
        let long = "x".repeat(150);
        let out = format_value_display(&long);
        assert!(out.ends_with("..."));
        assert_eq!(out.chars().count(), 100);
    }

    #[test]
    fn position_hint_shows_caret_col_and_overflow_window() {
        // Fits within the column: caret column over total, no window.
        assert_eq!(inline_position_hint(3, 0, 10, 20), "col 4/10");
        // Caret at the very end reads as len+1 over len.
        assert_eq!(inline_position_hint(10, 0, 10, 20), "col 11/10");
        // Overflow: caret column plus the 1-based visible char window.
        assert_eq!(inline_position_hint(9, 5, 30, 10), "col 10/30  ⟨6–15⟩");
    }
}

/// Left-align `s` in a column of `width` terminal cells (CJK/emoji count as two).
fn pad_display(s: &str, width: usize) -> String {
    let w = UnicodeWidthStr::width(s);
    format!("{}{}", s, " ".repeat(width.saturating_sub(w)))
}

#[cfg(test)]
mod pad_tests {
    use super::pad_display;

    #[test]
    fn test_pad_display_counts_cells_not_chars() {
        assert_eq!(pad_display("ab", 4), "ab  ");
        assert_eq!(pad_display("日本", 6), "日本  ");
        assert_eq!(pad_display("toolong", 3), "toolong");
    }
}
