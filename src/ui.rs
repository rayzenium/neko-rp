use crate::app::{ActiveModal, App, DisplayKind, Screen, CLOUD_WARNING, SLASH_COMMANDS};
use crate::cat::CatMood;
use crate::character::master_prompt_body;
use crate::config::{MasterPromptPreset, PetKind};
use crate::models::{BackendKind, INSTALLABLE_OLLAMA_MODELS};
use crate::parser::{parse_rp_segments, RpSegment};
use crate::theme::{ThemeKind, ThemePalette};
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;

fn speaker_color(app: &App, t: &ThemePalette, name: &str) -> Color {
    if !app.is_group_chat() {
        return t.accent;
    }
    let idx = app.speaker_color_index(name);
    t.speaker_colors[idx % t.speaker_colors.len()]
}

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    // When previewing inside ThemePicker, show the hovered theme live!
    let preview_theme = if app.modal == ActiveModal::ThemePicker {
        ThemeKind::ALL
            .get(app.modal_idx)
            .copied()
            .unwrap_or(app.config.theme)
    } else {
        app.config.theme
    };
    let t = preview_theme.palette();

    frame.render_widget(Block::default().style(Style::default().bg(t.bg_panel)), area);

    match app.screen {
        Screen::Menu => draw_menu_screen(frame, app, &t, area),
        Screen::Home => draw_home_screen(frame, app, &t, area),
        Screen::Chat => draw_chat_screen(frame, app, &t, area),
    }

    match app.modal {
        ActiveModal::None => {}
        ActiveModal::Models => draw_models_modal(frame, app, &t, area),
        ActiveModal::ModelInstaller => draw_model_installer_modal(frame, app, &t, area),
        ActiveModal::CloudSetup => draw_cloud_setup_modal(frame, app, &t, area),
        ActiveModal::Characters => draw_chars_modal(frame, app, &t, area),
        ActiveModal::GroupBuilder => draw_group_builder_modal(frame, app, &t, area),
        ActiveModal::CharForm { editing_idx } => {
            draw_char_form_modal(frame, app, &t, area, editing_idx.is_some())
        }
        ActiveModal::Personas => draw_personas_modal(frame, app, &t, area),
        ActiveModal::PersonaForm { editing_idx } => {
            draw_persona_form_modal(frame, app, &t, area, editing_idx.is_some())
        }
        ActiveModal::PetPicker => draw_pet_picker_modal(frame, app, &t, area),
        ActiveModal::ThemePicker => draw_theme_picker_modal(frame, app, &t, area),
        ActiveModal::PromptPicker => draw_prompt_picker_modal(frame, app, &t, area),
        ActiveModal::CustomPromptEditor => draw_custom_prompt_editor_modal(frame, app, &t, area),
        ActiveModal::Memory => draw_memory_modal(frame, app, &t, area),
        ActiveModal::Lorebook => draw_lorebook_modal(frame, app, &t, area),
        ActiveModal::SystemPrompt => draw_sys_modal(frame, app, &t, area),
        ActiveModal::Help => draw_help_modal(frame, app, &t, area),
    }
}

fn draw_menu_screen(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Title bar
            Constraint::Min(14),   // Left cat/status + Right menu choices
            Constraint::Length(1), // Footer toast / hint
        ])
        .split(area);

    let title = Paragraph::new(Line::from(vec![
        Span::styled(
            " ✦ neko-rp ",
            Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
        ),
        Span::styled("v0.6.1", Style::default().fg(t.text_dim)),
        Span::styled(
            "  ·  offline solo & group roleplay",
            Style::default().fg(t.text_muted),
        ),
    ]))
    .alignment(Alignment::Center)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.border_dim)),
    );
    frame.render_widget(title, outer[0]);

    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(outer[1]);

    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(8), Constraint::Min(6)])
        .split(body[0]);

    let mut logo_lines: Vec<Line<'static>> = app
        .cat_logo
        .lines
        .iter()
        .map(|l| Line::from(Span::styled(l.clone(), Style::default().fg(t.accent))))
        .collect();
    logo_lines.push(Line::from(Span::styled(
        app.cat_logo.trait_label.clone(),
        Style::default().fg(t.text_dim),
    )));

    let logo_card = Paragraph::new(logo_lines)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(t.border_dim))
                .title(Span::styled(" [g] new cat ", Style::default().fg(t.text_dim))),
        );
    frame.render_widget(logo_card, left[0]);

    let ollama_count = app
        .scan
        .models
        .iter()
        .filter(|m| m.backend == BackendKind::Ollama)
        .count();
    let llama_count = app
        .scan
        .models
        .iter()
        .filter(|m| matches!(m.backend, BackendKind::LlamaCppCli | BackendKind::LlamaCppServer))
        .count();

    let persona = app.active_persona();
    let persona_display = if persona.pronouns.is_empty() {
        persona.name.clone()
    } else {
        format!("{} ({})", persona.name, persona.pronouns)
    };
    let persona_desc = if persona.description.trim().is_empty() {
        "no description yet — pick User-Persona".to_string()
    } else {
        truncate(&persona.description, 34)
    };

    let status_lines = vec![
        Line::from(Span::styled(
            " Your Profile (permanent)",
            Style::default().fg(t.user_fg).add_modifier(Modifier::BOLD),
        )),
        Line::from(vec![
            Span::raw("  "),
            Span::styled(persona_display, Style::default().fg(t.text_primary)),
        ]),
        Line::from(vec![
            Span::raw("  "),
            Span::styled(persona_desc, Style::default().fg(t.text_muted)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            " Setup",
            Style::default().fg(t.accent_soft).add_modifier(Modifier::BOLD),
        )),
        Line::from(vec![
            Span::styled("  Ollama:    ", Style::default().fg(t.text_dim)),
            Span::styled(
                if ollama_count > 0 {
                    format!("{} ready", ollama_count)
                } else {
                    "not detected".to_string()
                },
                Style::default().fg(if ollama_count > 0 { t.ok_fg } else { t.warn_fg }),
            ),
        ]),
        Line::from(vec![
            Span::styled("  llama.cpp: ", Style::default().fg(t.text_dim)),
            Span::styled(
                if llama_count > 0 {
                    format!("{} ready", llama_count)
                } else {
                    "not detected".to_string()
                },
                Style::default().fg(if llama_count > 0 { t.ok_fg } else { t.warn_fg }),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Pet/Theme: ", Style::default().fg(t.text_dim)),
            Span::styled(
                format!("{} · {}", app.config.pet.label(), app.config.theme.label()),
                Style::default().fg(t.accent_soft),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Master:    ", Style::default().fg(t.text_dim)),
            Span::styled(
                app.config.prompt_preset.label(),
                Style::default().fg(t.accent_soft),
            ),
        ]),
    ];

    let status_card = Paragraph::new(status_lines)
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(t.border_dim))
                .title(Span::styled(" Status ", Style::default().fg(t.text_muted))),
        );
    frame.render_widget(status_card, left[1]);

    let continue_desc = app
        .last_session_label
        .clone()
        .unwrap_or_else(|| "no saved session yet".to_string());

    let menu_entries: Vec<(&str, String)> = vec![
        ("Continue", format!("Resume last session ({})", continue_desc)),
        ("Solo Chat", format!("Pick from {} characters", app.characters.len())),
        ("Group Chat", "Multi-persona scene using one local model".to_string()),
        ("New Character", "Create a new bot / persona prompt".to_string()),
        ("User-Persona", "Edit your permanent name & description".to_string()),
        ("Models", "Scan local models · [i] install · [c] cloud".to_string()),
        ("Install Model", if app.scan.ollama_installed { "Download Ollama RP models inside neko-rp".to_string() } else { "Get Ollama & pull models locally".to_string() }),
        ("Cloud API", if app.config.cloud.enabled { format!("ON: {} · {}", app.config.cloud.provider.label(), CLOUD_WARNING) } else { "Optional OpenAI / Gemini / OpenRouter".to_string() }),
        ("Corner Pet", format!("{} ({} pets)", app.config.pet.label(), PetKind::ALL.len())),
        ("Theme", format!("{} ({} themes)", app.config.theme.label(), ThemeKind::ALL.len())),
        ("Master Prompt", format!("Style: {}", app.config.prompt_preset.label())),
        ("Quit", "Save & exit neko-rp".to_string()),
    ];

    // Compact 1-line rows if terminal height is tight
    let compact = body[1].height < 22;
    let items: Vec<ListItem> = menu_entries
        .into_iter()
        .enumerate()
        .map(|(i, (title, sub))| {
            let selected = i == app.menu_idx;
            let bg = if selected { t.bg_selected } else { t.bg_panel };
            let dimmed = i == 0 && !app.has_last_session;
            let arrow = if selected { " ❯ " } else { "   " };
            let fg = if dimmed {
                t.text_dim
            } else if selected {
                t.accent_soft
            } else {
                t.text_primary
            };
            if compact {
                ListItem::new(Line::from(vec![
                    Span::styled(arrow, Style::default().fg(t.accent)),
                    Span::styled(
                        format!("{:<15}", title),
                        Style::default().fg(fg).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(sub, Style::default().fg(t.text_muted)),
                ]))
                .style(Style::default().bg(bg))
            } else {
                ListItem::new(vec![
                    Line::from(vec![
                        Span::styled(arrow, Style::default().fg(t.accent)),
                        Span::styled(
                            title.to_string(),
                            Style::default().fg(fg).add_modifier(Modifier::BOLD),
                        ),
                    ]),
                    Line::from(vec![
                        Span::raw("     "),
                        Span::styled(sub, Style::default().fg(t.text_muted)),
                    ]),
                ])
                .style(Style::default().bg(bg))
            }
        })
        .collect();

    let menu_list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.accent))
            .title(Span::styled(
                " Main Menu (↑↓ move · Enter select · q quit) ",
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            )),
    );
    frame.render_widget(menu_list, body[1]);

    let footer = if let Some((ref msg, _)) = app.status_toast {
        Line::from(vec![
            Span::styled(" ● ", Style::default().fg(t.ok_fg)),
            Span::styled(msg.clone(), Style::default().fg(t.accent_soft)),
        ])
    } else {
        Line::from(Span::styled(
            " ↑↓ choose · Enter open · t theme · r rescan · g new cat · q quit",
            Style::default().fg(t.text_dim),
        ))
    };
    frame.render_widget(Paragraph::new(footer).alignment(Alignment::Center), outer[2]);
}

fn draw_home_screen(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(7),
            Constraint::Min(8),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .split(area);

    let banner = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(22), Constraint::Min(28)])
        .split(outer[0]);

    let logo_lines: Vec<Line<'static>> = app
        .cat_logo
        .lines
        .iter()
        .map(|l| Line::from(Span::styled(l.clone(), Style::default().fg(t.accent))))
        .collect();

    let logo_card = Paragraph::new(logo_lines)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(t.border_dim))
                .title(Span::styled(" [g] reroll ", Style::default().fg(t.text_dim))),
        );
    frame.render_widget(logo_card, banner[0]);

    let model_text = if app.has_active_model() {
        app.active_model_display()
    } else {
        "none found — press [m] to scan or install".to_string()
    };
    let model_color = if app.config.cloud.enabled {
        t.warn_fg
    } else if app.has_active_model() {
        t.ok_fg
    } else {
        t.warn_fg
    };
    let persona = app.active_persona();

    let info_lines = vec![
        Line::from(vec![
            Span::styled(
                " ✦ Solo Character Hub ",
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled("·  Esc back to menu", Style::default().fg(t.text_muted)),
        ]),
        Line::from(vec![
            Span::styled(" model:   ", Style::default().fg(t.text_dim)),
            Span::styled(model_text, Style::default().fg(model_color)),
        ]),
        Line::from(vec![
            Span::styled(" persona: ", Style::default().fg(t.text_dim)),
            Span::styled(persona.name.clone(), Style::default().fg(t.user_fg)),
            Span::styled("   pet: ", Style::default().fg(t.text_dim)),
            Span::styled(app.config.pet.label(), Style::default().fg(t.accent_soft)),
            Span::styled("   theme: ", Style::default().fg(t.text_dim)),
            Span::styled(app.config.theme.label(), Style::default().fg(t.accent_soft)),
        ]),
        Line::from(vec![
            Span::styled(" chars:   ", Style::default().fg(t.text_dim)),
            Span::styled(
                format!(
                    "{} saved  ·  master: {}",
                    app.characters.len(),
                    app.config.prompt_preset.label()
                ),
                Style::default().fg(t.text_muted),
            ),
        ]),
    ];

    let info_card = Paragraph::new(info_lines).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.border_dim)),
    );
    frame.render_widget(info_card, banner[1]);

    let mid = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(46), Constraint::Percentage(54)])
        .split(outer[1]);

    let items: Vec<ListItem> = app
        .characters
        .iter()
        .enumerate()
        .map(|(i, ch)| {
            let selected = i == app.home_idx;
            let active = i == app.active_char_idx;
            let bg = if selected { t.bg_selected } else { t.bg_panel };
            let arrow = if selected { " ❯ " } else { "   " };
            let badge = if active { " •" } else { "" };
            ListItem::new(vec![
                Line::from(vec![
                    Span::styled(arrow, Style::default().fg(t.accent)),
                    Span::styled(
                        ch.name.clone(),
                        Style::default()
                            .fg(if selected { t.accent_soft } else { t.text_primary })
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(badge, Style::default().fg(t.ok_fg)),
                ]),
                Line::from(vec![
                    Span::raw("     "),
                    Span::styled(
                        truncate(&ch.tagline, mid[0].width.saturating_sub(8) as usize),
                        Style::default().fg(t.text_muted),
                    ),
                ]),
            ])
            .style(Style::default().bg(bg))
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.accent))
            .title(Span::styled(
                " Characters (↑↓ select · Enter chat) ",
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            )),
    );
    frame.render_widget(list, mid[0]);

    let preview_ch = app.characters.get(app.home_idx);
    let mut prev_lines = Vec::new();
    if let Some(ch) = preview_ch {
        prev_lines.push(Line::from(vec![
            Span::styled(
                ch.name.clone(),
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                if ch.tagline.is_empty() {
                    String::new()
                } else {
                    format!("  —  {}", ch.tagline)
                },
                Style::default().fg(t.text_muted),
            ),
        ]));
        prev_lines.push(Line::from(""));
        if !ch.scenario.trim().is_empty() {
            prev_lines.push(Line::from(Span::styled(
                "Scenario",
                Style::default().fg(t.accent_soft).add_modifier(Modifier::BOLD),
            )));
            prev_lines.push(Line::from(Span::styled(
                ch.resolve_text(&ch.scenario, &persona.name),
                Style::default().fg(t.text_primary),
            )));
            prev_lines.push(Line::from(""));
        }
        if !ch.persona.trim().is_empty() {
            prev_lines.push(Line::from(Span::styled(
                "Persona",
                Style::default().fg(t.accent_soft).add_modifier(Modifier::BOLD),
            )));
            prev_lines.push(Line::from(Span::styled(
                truncate(&ch.resolve_text(&ch.persona, &persona.name), 320),
                Style::default().fg(t.action_fg),
            )));
            prev_lines.push(Line::from(""));
        }
        if !ch.greeting.trim().is_empty() {
            prev_lines.push(Line::from(Span::styled(
                "Opening",
                Style::default().fg(t.accent_soft).add_modifier(Modifier::BOLD),
            )));
            prev_lines.push(Line::from(Span::styled(
                truncate(&ch.resolve_text(&ch.greeting, &persona.name), 220),
                Style::default().fg(t.dialogue_fg).add_modifier(Modifier::ITALIC),
            )));
        }
    }

    let preview = Paragraph::new(prev_lines).wrap(Wrap { trim: false }).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.border_dim))
            .title(Span::styled(" Preview ", Style::default().fg(t.text_muted))),
    );
    frame.render_widget(preview, mid[1]);

    let mut bar_spans = Vec::new();
    for (idx, (key, label)) in [
        ("Enter", "Chat"),
        ("s", "New Chat"),
        ("c", "Group"),
        ("n", "New"),
        ("e", "Edit"),
        ("u", "Persona"),
        ("m", "Models"),
        ("p", "Pet"),
        ("t", "Theme"),
        ("d", "Del"),
        ("Esc", "Menu"),
    ]
    .iter()
    .enumerate()
    {
        if idx > 0 {
            bar_spans.push(Span::styled(" · ", Style::default().fg(t.text_dim)));
        }
        bar_spans.push(Span::styled(
            format!("[{}]", key),
            Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
        ));
        bar_spans.push(Span::styled(
            format!(" {}", label),
            Style::default().fg(t.text_primary),
        ));
    }
    let bar = Paragraph::new(Line::from(bar_spans))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(t.border_dim)),
        );
    frame.render_widget(bar, outer[2]);

    let footer = if let Some((ref msg, _)) = app.status_toast {
        Line::from(vec![
            Span::styled(" ● ", Style::default().fg(t.ok_fg)),
            Span::styled(msg.clone(), Style::default().fg(t.accent_soft)),
        ])
    } else {
        Line::from(Span::styled(
            " Press Enter to chat  ·  c for Group Chat  ·  t to switch theme  ·  Esc back to Menu",
            Style::default().fg(t.text_dim),
        ))
    };
    frame.render_widget(Paragraph::new(footer).alignment(Alignment::Center), outer[3]);
}

fn draw_chat_screen(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let composer_inner_w = area.width.saturating_sub(5).max(1) as usize;
    let max_composer_lines = (area.height / 2).max(3) as usize;
    let content_lines = wrap_input_lines(&app.input, composer_inner_w).len();
    let composer_height = (content_lines.clamp(1, max_composer_lines) as u16) + 2;

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Min(4),
            Constraint::Length(composer_height),
            Constraint::Length(1),
        ])
        .split(area);

    draw_header(frame, app, t, chunks[0]);
    draw_transcript(frame, app, t, chunks[1]);
    draw_composer(frame, app, t, chunks[2]);
    draw_status_bar(frame, app, t, chunks[3]);

    let suggestions = app.slash_suggestions();
    if app.modal == ActiveModal::None && !suggestions.is_empty() {
        draw_slash_popup(frame, t, &suggestions, chunks[2]);
    }
}

fn draw_header(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let outer = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(28), Constraint::Length(15)])
        .split(area);

    let model_label = app.active_model_display();

    let title_line = if app.is_group_chat() {
        let mut spans = vec![
            Span::styled(
                " ✦ group ",
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled("· ", Style::default().fg(t.text_dim)),
        ];
        for (i, name) in app.group_names().into_iter().enumerate() {
            if i > 0 {
                spans.push(Span::styled(" · ", Style::default().fg(t.text_dim)));
            }
            let c = speaker_color(app, t, &name);
            spans.push(Span::styled(
                name,
                Style::default().fg(c).add_modifier(Modifier::BOLD),
            ));
        }
        spans.push(Span::styled(
            format!("  [{}]", app.group_reply_mode.label()),
            Style::default().fg(t.text_dim),
        ));
        Line::from(spans)
    } else {
        let ch = app.active_char();
        Line::from(vec![
            Span::styled(
                " ✦ neko-rp ",
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled("· ", Style::default().fg(t.text_dim)),
            Span::styled(
                &ch.name,
                Style::default().fg(t.accent_soft).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                if ch.tagline.is_empty() {
                    String::new()
                } else {
                    format!(" — {}", ch.tagline)
                },
                Style::default().fg(t.text_muted),
            ),
        ])
    };

    let mut mem_badge = String::new();
    if !app.scene_memory.is_empty() {
        mem_badge.push_str(&format!("   mem: {}", app.scene_memory.len()));
    }
    if !app.lorebook.is_empty() {
        let active = app.triggered_lore_entries().len();
        mem_badge.push_str(&format!("   lore: {}/{}", active, app.lorebook.len()));
    }

    let header_lines = vec![
        title_line,
        Line::from(vec![
            Span::styled(" you: ", Style::default().fg(t.text_dim)),
            Span::styled(app.active_persona().name.clone(), Style::default().fg(t.user_fg)),
            Span::styled("   model: ", Style::default().fg(t.text_dim)),
            Span::styled(
                model_label,
                Style::default().fg(if app.config.cloud.enabled { t.warn_fg } else if app.has_active_model() { t.ok_fg } else { t.warn_fg }),
            ),
            Span::styled(mem_badge, Style::default().fg(t.accent_soft)),
        ]),
        Line::from(vec![
            Span::styled(" Esc", Style::default().fg(t.accent_soft)),
            Span::styled(" menu  ", Style::default().fg(t.text_dim)),
            Span::styled("/pin", Style::default().fg(t.accent_soft)),
            Span::styled(" mem  ", Style::default().fg(t.text_dim)),
            Span::styled("/prompt", Style::default().fg(t.accent_soft)),
            Span::styled(" style  ", Style::default().fg(t.text_dim)),
            Span::styled("/theme", Style::default().fg(t.accent_soft)),
            Span::styled(" theme  ", Style::default().fg(t.text_dim)),
            Span::styled("/pet", Style::default().fg(t.accent_soft)),
            Span::styled(" pet", Style::default().fg(t.text_dim)),
        ]),
    ];

    let info_block = Paragraph::new(header_lines).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.border_dim)),
    );
    frame.render_widget(info_block, outer[0]);

    let mood = app.cat_mood();
    let pet_art = mood.lines_for(app.config.pet, app.tick);
    let pet_color = if app.is_generating { t.accent } else { t.accent_soft };
    let pet_lines = vec![
        Line::from(Span::styled(pet_art[0], Style::default().fg(pet_color))),
        Line::from(Span::styled(pet_art[1], Style::default().fg(t.text_primary))),
        Line::from(Span::styled(pet_art[2], Style::default().fg(pet_color))),
    ];
    let pet_block = Paragraph::new(pet_lines)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(if app.is_generating {
                    t.accent
                } else {
                    t.border_dim
                }))
                .title(Span::styled(
                    format!(" {} ", mood.caption()),
                    Style::default().fg(t.text_dim),
                )),
        );
    frame.render_widget(pet_block, outer[1]);
}

fn push_styled_rp_lines(
    lines: &mut Vec<Line<'static>>,
    t: &ThemePalette,
    raw: &str,
    speaker: &str,
    bar_color: Color,
) {
    for line_str in raw.lines() {
        let segs = parse_rp_segments(line_str, Some(speaker));
        let mut spans = vec![Span::styled(" │ ", Style::default().fg(bar_color))];
        for seg in segs {
            match seg {
                RpSegment::Speaker(s) => {
                    spans.push(Span::styled(
                        s,
                        Style::default().fg(bar_color).add_modifier(Modifier::BOLD),
                    ));
                }
                RpSegment::Dialogue(d) => {
                    spans.push(Span::styled(d, Style::default().fg(t.dialogue_fg)));
                }
                RpSegment::Action(a) => {
                    spans.push(Span::styled(
                        a,
                        Style::default().fg(t.action_fg).add_modifier(Modifier::ITALIC),
                    ));
                }
                RpSegment::Plain(p) => {
                    spans.push(Span::styled(p, Style::default().fg(t.text_primary)));
                }
            }
        }
        lines.push(Line::from(spans));
    }
}

fn draw_transcript(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let mut lines: Vec<Line<'static>> = Vec::new();
    let user_name = &app.active_persona().name;

    for entry in &app.transcript {
        match &entry.kind {
            DisplayKind::User => {
                // Split multi-line pasted user prompts cleanly so every line renders properly
                let mut user_lines = entry.text.lines();
                if let Some(first) = user_lines.next() {
                    lines.push(Line::from(vec![
                        Span::styled(
                            " › ",
                            Style::default().fg(t.user_fg).add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(
                            format!("{}: ", user_name),
                            Style::default().fg(t.user_fg).add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(first.to_string(), Style::default().fg(t.text_primary)),
                    ]));
                }
                for rest in user_lines {
                    lines.push(Line::from(vec![
                        Span::raw("   "),
                        Span::styled(rest.to_string(), Style::default().fg(t.text_primary)),
                    ]));
                }
            }
            DisplayKind::Character(name) => {
                let c = speaker_color(app, t, name);
                push_styled_rp_lines(&mut lines, t, &entry.text, name, c);
                if entry.swipes.len() >= 2 {
                    lines.push(Line::from(Span::styled(
                        format!(
                            " │ ‹ {}/{} ›  ([ ] to switch takes)",
                            entry.active_swipe + 1,
                            entry.swipes.len()
                        ),
                        Style::default().fg(t.text_dim),
                    )));
                }
            }
            DisplayKind::Notice => {
                lines.push(Line::from(vec![
                    Span::styled(" • ", Style::default().fg(t.warn_fg)),
                    Span::styled(entry.text.clone(), Style::default().fg(t.text_muted)),
                ]));
            }
            DisplayKind::Error => {
                lines.push(Line::from(vec![
                    Span::styled(" ⚠ ", Style::default().fg(t.err_fg)),
                    Span::styled(entry.text.clone(), Style::default().fg(t.err_fg)),
                ]));
            }
        }
        lines.push(Line::from(""));
    }

    if app.is_generating {
        let spinner = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
        let frame_ch = spinner[(app.tick as usize) % spinner.len()];
        let name = app.active_char().name.clone();
        let c = speaker_color(app, t, &name);
        let preview = app.streaming_preview();
        if preview.trim().is_empty() {
            lines.push(Line::from(vec![
                Span::styled(format!(" {} ", frame_ch), Style::default().fg(c)),
                Span::styled(
                    format!("{} is thinking...", name),
                    Style::default().fg(t.text_muted).add_modifier(Modifier::ITALIC),
                ),
            ]));
        } else {
            push_styled_rp_lines(&mut lines, t, &preview, &name, c);
            lines.push(Line::from(Span::styled(
                format!(" │ {} streaming (Esc stop)", frame_ch),
                Style::default().fg(c),
            )));
        }
    }

    let inner_height = area.height.saturating_sub(2) as usize;
    let total_lines = estimate_wrapped_lines(&lines, area.width.saturating_sub(2) as usize);
    let max_scroll = total_lines.saturating_sub(inner_height) as u16;
    let scroll_y = max_scroll.saturating_sub(app.scroll_from_bottom);

    let transcript = Paragraph::new(lines)
        .wrap(Wrap { trim: false })
        .scroll((scroll_y, 0))
        .block(
            Block::default()
                .borders(Borders::NONE)
                .style(Style::default().bg(t.bg_panel)),
        );
    frame.render_widget(transcript, area);
}

fn estimate_wrapped_lines(lines: &[Line<'_>], width: usize) -> usize {
    if width == 0 {
        return lines.len();
    }
    lines
        .iter()
        .map(|l| {
            let w: usize = l.spans.iter().map(|s| s.content.chars().count()).sum();
            if w == 0 {
                1
            } else {
                (w + width - 1) / width
            }
        })
        .sum()
}

fn wrap_input_lines(input: &str, width: usize) -> Vec<String> {
    if width == 0 {
        return vec![input.to_string()];
    }
    let mut rows = Vec::new();
    for raw_line in input.split('\n') {
        if raw_line.is_empty() {
            rows.push(String::new());
            continue;
        }
        let mut current = String::new();
        let mut count = 0usize;
        for ch in raw_line.chars() {
            if count >= width {
                rows.push(std::mem::take(&mut current));
                count = 0;
            }
            current.push(ch);
            count += 1;
        }
        rows.push(current);
    }
    if rows.is_empty() {
        rows.push(String::new());
    }
    rows
}

fn cursor_row_col(input: &str, cursor_chars: usize, width: usize) -> (usize, usize) {
    let width = width.max(1);
    let mut row = 0usize;
    let mut col = 0usize;
    for (i, ch) in input.chars().enumerate() {
        if i == cursor_chars {
            return (row, col);
        }
        if ch == '\n' {
            row += 1;
            col = 0;
        } else {
            col += 1;
            if col >= width {
                row += 1;
                col = 0;
            }
        }
    }
    (row, col)
}

fn draw_composer(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let inner_w = area.width.saturating_sub(5).max(1) as usize;
    let inner_h = area.height.saturating_sub(2).max(1) as usize;

    let hint = if app.is_group_chat() {
        "Say something to the group... (paste safe · Shift+Enter newline)"
    } else {
        "Type or paste your RP turn... (Shift+Enter newline, Esc menu)"
    };

    let lines: Vec<Line<'static>> = if app.input.is_empty() {
        vec![Line::from(vec![
            Span::styled(
                " ❯ ",
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled(hint, Style::default().fg(t.text_dim)),
        ])]
    } else {
        wrap_input_lines(&app.input, inner_w)
            .into_iter()
            .enumerate()
            .map(|(idx, seg)| {
                let prefix = if idx == 0 { " ❯ " } else { "   " };
                Line::from(vec![
                    Span::styled(
                        prefix,
                        Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(seg, Style::default().fg(t.text_primary)),
                ])
            })
            .collect()
    };

    let (cur_row, cur_col) = cursor_row_col(&app.input, app.cursor, inner_w);
    let scroll_y = if cur_row >= inner_h {
        (cur_row + 1 - inner_h) as u16
    } else {
        0
    };

    let composer = Paragraph::new(lines).scroll((scroll_y, 0)).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(if app.modal == ActiveModal::None {
                t.accent
            } else {
                t.border_dim
            })),
    );
    frame.render_widget(composer, area);

    if app.modal == ActiveModal::None {
        let visible_row = cur_row.saturating_sub(scroll_y as usize);
        let cursor_x = area.x + 4 + cur_col as u16;
        let cursor_y = area.y + 1 + visible_row as u16;
        let max_x = area.x + area.width.saturating_sub(2);
        let max_y = area.y + area.height.saturating_sub(2);
        frame.set_cursor_position((cursor_x.min(max_x), cursor_y.min(max_y)));
    }
}

fn draw_status_bar(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let text = if let Some((ref toast, _)) = app.status_toast {
        Line::from(vec![
            Span::styled(" ● ", Style::default().fg(t.ok_fg)),
            Span::styled(toast.clone(), Style::default().fg(t.accent_soft)),
        ])
    } else {
        Line::from(vec![
            Span::styled(" PgUp/Dn", Style::default().fg(t.accent_soft)),
            Span::styled(" scroll  ", Style::default().fg(t.text_dim)),
            Span::styled("/retry", Style::default().fg(t.accent_soft)),
            Span::styled(" regen  ", Style::default().fg(t.text_dim)),
            Span::styled("/help", Style::default().fg(t.accent_soft)),
            Span::styled(" cmds  ", Style::default().fg(t.text_dim)),
            Span::styled(
                format!(
                    "· {} · temp {:.2} · ctx {} · think {}",
                    app.config.prompt_preset.label(),
                    app.config.params.temperature,
                    app.config.params.context_size,
                    if app.config.params.reasoning_off { "off" } else { "on" }
                ),
                Style::default().fg(t.text_dim),
            ),
        ])
    };
    frame.render_widget(Paragraph::new(text), area);
}

fn draw_slash_popup(
    frame: &mut Frame,
    t: &ThemePalette,
    suggestions: &[(&str, &str)],
    composer: Rect,
) {
    let h = (suggestions.len().min(6) as u16) + 2;
    let y = composer.y.saturating_sub(h);
    let rect = Rect::new(composer.x + 1, y, composer.width.min(72).saturating_sub(2), h);
    frame.render_widget(Clear, rect);

    let items: Vec<ListItem> = suggestions
        .iter()
        .take(6)
        .map(|(cmd, desc)| {
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!(" {:<11}", cmd),
                    Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
                ),
                Span::styled(*desc, Style::default().fg(t.text_muted)),
            ]))
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.border_dim))
            .style(Style::default().bg(t.bg_modal)),
    );
    frame.render_widget(list, rect);
}

fn centered_rect(area: Rect, percent_x: u16, percent_y: u16) -> Rect {
    let w = (area.width * percent_x / 100)
        .max(42)
        .min(area.width.saturating_sub(2));
    let h = (area.height * percent_y / 100)
        .max(12)
        .min(area.height.saturating_sub(2));
    Rect::new(
        area.x + (area.width - w) / 2,
        area.y + (area.height - h) / 2,
        w,
        h,
    )
}

fn draw_group_builder_modal(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let rect = centered_rect(area, 76, 70);
    frame.render_widget(Clear, rect);

    let inner = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Min(5), Constraint::Length(3)])
        .split(rect);

    frame.render_widget(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.accent))
            .style(Style::default().bg(t.bg_modal))
            .title(Span::styled(
                " Group Chat Builder (one model, multiple personas) ",
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            )),
        rect,
    );

    let items: Vec<ListItem> = app
        .characters
        .iter()
        .enumerate()
        .map(|(i, ch)| {
            let checked = app.group_draft.contains(&i);
            let selected = i == app.modal_idx;
            let style = if selected {
                Style::default().bg(t.bg_selected)
            } else {
                Style::default()
            };
            let box_str = if checked { "[✓] " } else { "[ ] " };
            let c = t.speaker_colors[i % t.speaker_colors.len()];
            ListItem::new(Line::from(vec![
                Span::styled(if selected { " ❯ " } else { "   " }, Style::default().fg(t.accent)),
                Span::styled(box_str, Style::default().fg(if checked { t.ok_fg } else { t.text_dim })),
                Span::styled(
                    format!("{:<16}", ch.name),
                    Style::default()
                        .fg(if checked { c } else { t.text_primary })
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(truncate(&ch.tagline, 38), Style::default().fg(t.text_muted)),
            ]))
            .style(style)
        })
        .collect();

    frame.render_widget(List::new(items), inner[0]);

    let info = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("  Selected: ", Style::default().fg(t.text_dim)),
            Span::styled(
                format!("{} character(s)", app.group_draft.len()),
                Style::default().fg(if app.group_draft.len() >= 2 { t.ok_fg } else { t.warn_fg }),
            ),
            Span::styled("   ·   Reply mode [m]: ", Style::default().fg(t.text_dim)),
            Span::styled(app.group_reply_mode.label(), Style::default().fg(t.accent_soft)),
        ]),
        Line::from(Span::styled(
            "  Space toggle  ·  m reply mode  ·  Enter start group chat  ·  Esc cancel",
            Style::default().fg(t.text_dim),
        )),
    ]);
    frame.render_widget(info, inner[1]);
}

fn draw_models_modal(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let rect = centered_rect(area, 78, 66);
    frame.render_widget(Clear, rect);

    let mut items = Vec::new();
    if app.scan.models.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "  No local models detected. Press 'i' to install via Ollama, 'c' for Cloud API, or 'r' to rescan.",
            Style::default().fg(t.warn_fg),
        ))));
    } else {
        for (i, m) in app.scan.models.iter().enumerate() {
            let active = app.active_model_idx == Some(i);
            let selected = i == app.modal_idx;
            let prefix = if selected { " ❯ " } else { "   " };
            let badge = if active { " ●" } else { "" };
            let style = if selected {
                Style::default().bg(t.bg_selected)
            } else {
                Style::default()
            };
            items.push(
                ListItem::new(Line::from(vec![
                    Span::styled(prefix, Style::default().fg(t.accent)),
                    Span::styled(
                        format!("{:<32}", truncate(&m.name, 31)),
                        Style::default()
                            .fg(t.text_primary)
                            .add_modifier(if active { Modifier::BOLD } else { Modifier::empty() }),
                    ),
                    Span::styled(
                        format!("{:<13}", m.backend.label()),
                        Style::default().fg(t.accent_soft),
                    ),
                    Span::styled(format!("{:<9}", m.size_display), Style::default().fg(t.ok_fg)),
                    Span::styled(badge, Style::default().fg(t.ok_fg)),
                ]))
                .style(style),
            );
        }
    }

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.accent))
            .style(Style::default().bg(t.bg_modal))
            .title(Span::styled(
                " Models (Enter pick · i install · c cloud · r rescan · Esc close) ",
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            )),
    );
    frame.render_widget(list, rect);
}

fn draw_chars_modal(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let rect = centered_rect(area, 76, 66);
    frame.render_widget(Clear, rect);

    let items: Vec<ListItem> = app
        .characters
        .iter()
        .enumerate()
        .map(|(i, ch)| {
            let active = i == app.active_char_idx;
            let selected = i == app.modal_idx;
            let style = if selected {
                Style::default().bg(t.bg_selected)
            } else {
                Style::default()
            };
            ListItem::new(Line::from(vec![
                Span::styled(if selected { " ❯ " } else { "   " }, Style::default().fg(t.accent)),
                Span::styled(
                    format!("{:<16}", ch.name),
                    Style::default()
                        .fg(if active { t.accent } else { t.text_primary })
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(truncate(&ch.tagline, 42), Style::default().fg(t.text_muted)),
            ]))
            .style(style)
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.accent))
            .style(Style::default().bg(t.bg_modal))
            .title(Span::styled(
                " Characters (Enter resume · s new chat · n new char · e edit · d delete · Esc close) ",
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            )),
    );
    frame.render_widget(list, rect);
}

fn draw_char_form_modal(
    frame: &mut Frame,
    app: &App,
    t: &ThemePalette,
    area: Rect,
    editing: bool,
) {
    let rect = centered_rect(area, 88, 86);
    frame.render_widget(Clear, rect);

    let fields = [
        ("Name", &app.char_form.name, false),
        ("Tagline", &app.char_form.tagline, false),
        ("Persona Prompt", &app.char_form.persona, true),
        ("Scenario", &app.char_form.scenario, true),
        ("Greeting", &app.char_form.greeting, true),
    ];

    let mut lines = Vec::new();
    for (idx, (label, val, multi)) in fields.iter().enumerate() {
        let active = app.char_form.field == idx;
        let tag = if *multi { " (paste / Shift+Enter newline)" } else { "" };
        lines.push(Line::from(vec![
            Span::styled(if active { " ❯ " } else { "   " }, Style::default().fg(t.accent)),
            Span::styled(
                format!("{}:", label),
                Style::default()
                    .fg(if active { t.accent_soft } else { t.text_muted })
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(tag, Style::default().fg(t.text_dim)),
        ]));
        let display_val = if val.is_empty() {
            if active { "█".to_string() } else { "(empty)".to_string() }
        } else if active {
            format!("{}█", val)
        } else {
            (*val).clone()
        };
        for seg in display_val.split('\n') {
            lines.push(Line::from(vec![
                Span::raw("     "),
                Span::styled(
                    seg.to_string(),
                    Style::default().fg(if val.is_empty() && !active {
                        t.text_dim
                    } else {
                        t.text_primary
                    }),
                ),
            ]));
        }
        lines.push(Line::from(""));
    }

    lines.push(Line::from(Span::styled(
        "  Tab / ↑↓ switch field · paste safe · Enter save character · Esc cancel",
        Style::default().fg(t.text_dim),
    )));

    let title = if editing { " Edit Character " } else { " New Character " };
    let p = Paragraph::new(lines).wrap(Wrap { trim: false }).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.accent))
            .style(Style::default().bg(t.bg_modal))
            .title(Span::styled(
                title,
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            )),
    );
    frame.render_widget(p, rect);
}

fn draw_personas_modal(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let rect = centered_rect(area, 76, 62);
    frame.render_widget(Clear, rect);

    let items: Vec<ListItem> = app
        .personas
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let active = i == app.active_persona_idx;
            let selected = i == app.modal_idx;
            let style = if selected {
                Style::default().bg(t.bg_selected)
            } else {
                Style::default()
            };
            let meta = if !p.description.is_empty() {
                truncate(&p.description, 42)
            } else if !p.pronouns.is_empty() {
                p.pronouns.clone()
            } else {
                "(no description)".to_string()
            };
            ListItem::new(Line::from(vec![
                Span::styled(if selected { " ❯ " } else { "   " }, Style::default().fg(t.accent)),
                Span::styled(
                    format!("{:<16}", p.name),
                    Style::default()
                        .fg(if active { t.user_fg } else { t.text_primary })
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(meta, Style::default().fg(t.text_muted)),
                Span::styled(if active { " ●" } else { "" }, Style::default().fg(t.ok_fg)),
            ]))
            .style(style)
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.user_fg))
            .style(Style::default().bg(t.bg_modal))
            .title(Span::styled(
                " Permanent User-Personas (Enter use · n new · e edit · d delete · Esc close) ",
                Style::default().fg(t.user_fg).add_modifier(Modifier::BOLD),
            )),
    );
    frame.render_widget(list, rect);
}

fn draw_persona_form_modal(
    frame: &mut Frame,
    app: &App,
    t: &ThemePalette,
    area: Rect,
    editing: bool,
) {
    let rect = centered_rect(area, 78, 60);
    frame.render_widget(Clear, rect);

    let fields = [
        ("Your Name", &app.persona_form.name, false),
        ("Pronouns (optional)", &app.persona_form.pronouns, false),
        (
            "About You / Persona Description (saved permanently)",
            &app.persona_form.description,
            true,
        ),
    ];

    let mut lines = Vec::new();
    for (idx, (label, val, multi)) in fields.iter().enumerate() {
        let active = app.persona_form.field == idx;
        let tag = if *multi { " (paste safe)" } else { "" };
        lines.push(Line::from(vec![
            Span::styled(if active { " ❯ " } else { "   " }, Style::default().fg(t.user_fg)),
            Span::styled(
                format!("{}:", label),
                Style::default()
                    .fg(if active { t.user_fg } else { t.text_muted })
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(tag, Style::default().fg(t.text_dim)),
        ]));
        let display_val = if val.is_empty() {
            if active { "█".to_string() } else { "(empty)".to_string() }
        } else if active {
            format!("{}█", val)
        } else {
            (*val).clone()
        };
        for seg in display_val.split('\n') {
            lines.push(Line::from(vec![
                Span::raw("     "),
                Span::styled(
                    seg.to_string(),
                    Style::default().fg(if val.is_empty() && !active {
                        t.text_dim
                    } else {
                        t.text_primary
                    }),
                ),
            ]));
        }
        lines.push(Line::from(""));
    }

    lines.push(Line::from(Span::styled(
        "  Tab / ↑↓ switch field · Enter save persona · Esc cancel",
        Style::default().fg(t.text_dim),
    )));

    let title = if editing {
        " Edit User-Persona "
    } else {
        " New User-Persona "
    };
    let p = Paragraph::new(lines).wrap(Wrap { trim: false }).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.user_fg))
            .style(Style::default().bg(t.bg_modal))
            .title(Span::styled(
                title,
                Style::default().fg(t.user_fg).add_modifier(Modifier::BOLD),
            )),
    );
    frame.render_widget(p, rect);
}

fn draw_pet_picker_modal(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let rect = centered_rect(area, 72, 74);
    frame.render_widget(Clear, rect);

    let inner = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(Rect::new(
            rect.x + 1,
            rect.y + 1,
            rect.width.saturating_sub(2),
            rect.height.saturating_sub(2),
        ));

    frame.render_widget(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.accent))
            .style(Style::default().bg(t.bg_modal))
            .title(Span::styled(
                format!(
                    " Corner Pet ({} total · ↑↓ preview · Enter pick · Esc close) ",
                    PetKind::ALL.len()
                ),
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            )),
        rect,
    );

    let items: Vec<ListItem> = PetKind::ALL
        .iter()
        .enumerate()
        .map(|(i, pet)| {
            let active = *pet == app.config.pet;
            let selected = i == app.modal_idx;
            let style = if selected {
                Style::default().bg(t.bg_selected)
            } else {
                Style::default()
            };
            ListItem::new(Line::from(vec![
                Span::styled(if selected { " ❯ " } else { "   " }, Style::default().fg(t.accent)),
                Span::styled(
                    format!("{:<16}", pet.label()),
                    Style::default()
                        .fg(if active { t.accent } else { t.text_primary })
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(pet.desc(), Style::default().fg(t.text_muted)),
            ]))
            .style(style)
        })
        .collect();

    frame.render_widget(List::new(items), inner[0]);

    let preview_pet = PetKind::ALL
        .get(app.modal_idx)
        .copied()
        .unwrap_or(PetKind::Cat);
    let art = CatMood::Idle.lines_for(preview_pet, app.tick);
    let thinking = CatMood::Thinking.lines_for(preview_pet, app.tick);
    let happy = CatMood::Happy.lines_for(preview_pet, app.tick);
    let prev = Paragraph::new(vec![
        Line::from(Span::styled(
            preview_pet.label(),
            Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled("Idle", Style::default().fg(t.text_dim))),
        Line::from(Span::styled(art[0], Style::default().fg(t.accent_soft))),
        Line::from(Span::styled(art[1], Style::default().fg(t.text_primary))),
        Line::from(Span::styled(art[2], Style::default().fg(t.accent_soft))),
        Line::from(""),
        Line::from(Span::styled("Thinking", Style::default().fg(t.text_dim))),
        Line::from(Span::styled(thinking[0], Style::default().fg(t.warn_fg))),
        Line::from(Span::styled(thinking[1], Style::default().fg(t.text_primary))),
        Line::from(Span::styled(thinking[2], Style::default().fg(t.warn_fg))),
        Line::from(""),
        Line::from(Span::styled("Happy", Style::default().fg(t.text_dim))),
        Line::from(Span::styled(happy[0], Style::default().fg(t.accent))),
        Line::from(Span::styled(happy[1], Style::default().fg(t.text_primary))),
        Line::from(Span::styled(happy[2], Style::default().fg(t.accent))),
    ])
    .alignment(Alignment::Center);
    frame.render_widget(prev, inner[1]);
}

fn draw_theme_picker_modal(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let rect = centered_rect(area, 72, 64);
    frame.render_widget(Clear, rect);

    let inner = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
        .split(Rect::new(
            rect.x + 1,
            rect.y + 1,
            rect.width.saturating_sub(2),
            rect.height.saturating_sub(2),
        ));

    frame.render_widget(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.accent))
            .style(Style::default().bg(t.bg_modal))
            .title(Span::styled(
                " Theme (↑↓ live preview · Enter apply · Esc close) ",
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            )),
        rect,
    );

    let items: Vec<ListItem> = ThemeKind::ALL
        .iter()
        .enumerate()
        .map(|(i, theme)| {
            let active = *theme == app.config.theme;
            let selected = i == app.modal_idx;
            let style = if selected {
                Style::default().bg(t.bg_selected)
            } else {
                Style::default()
            };
            let badge = if active { " ●" } else { "" };
            ListItem::new(Line::from(vec![
                Span::styled(if selected { " ❯ " } else { "   " }, Style::default().fg(t.accent)),
                Span::styled(
                    format!("{:<11}", theme.label()),
                    Style::default()
                        .fg(if active { t.accent } else { t.text_primary })
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(truncate(theme.desc(), 26), Style::default().fg(t.text_muted)),
                Span::styled(badge, Style::default().fg(t.ok_fg)),
            ]))
            .style(style)
        })
        .collect();

    frame.render_widget(List::new(items), inner[0]);

    let sw = t.speaker_colors;
    let preview = Paragraph::new(vec![
        Line::from(""),
        Line::from(Span::styled(
            "Sample RP Line",
            Style::default().fg(t.text_dim),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled(" │ ", Style::default().fg(t.accent)),
            Span::styled("Miso: ", Style::default().fg(t.accent).add_modifier(Modifier::BOLD)),
            Span::styled("\"Looking good.\"", Style::default().fg(t.dialogue_fg)),
        ]),
        Line::from(vec![
            Span::styled(" │ ", Style::default().fg(t.accent)),
            Span::styled(
                "*taps screen*",
                Style::default().fg(t.action_fg).add_modifier(Modifier::ITALIC),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(" › ", Style::default().fg(t.user_fg).add_modifier(Modifier::BOLD)),
            Span::styled("You: ", Style::default().fg(t.user_fg).add_modifier(Modifier::BOLD)),
            Span::styled("Nice!", Style::default().fg(t.text_primary)),
        ]),
        Line::from(""),
        Line::from(Span::styled("Palette Swatches", Style::default().fg(t.text_dim))),
        Line::from(vec![
            Span::styled(" ██", Style::default().fg(sw[0])),
            Span::styled(" ██", Style::default().fg(sw[1])),
            Span::styled(" ██", Style::default().fg(sw[2])),
            Span::styled(" ██", Style::default().fg(sw[3])),
            Span::styled(" ██", Style::default().fg(sw[4])),
            Span::styled(" ██", Style::default().fg(sw[5])),
        ]),
    ])
    .alignment(Alignment::Center);
    frame.render_widget(preview, inner[1]);
}

fn draw_prompt_picker_modal(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let rect = centered_rect(area, 86, 78);
    frame.render_widget(Clear, rect);

    let inner = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Length(8), Constraint::Min(6), Constraint::Length(1)])
        .split(rect);

    frame.render_widget(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.accent))
            .style(Style::default().bg(t.bg_modal))
            .title(Span::styled(
                " Master Prompt Presets (Enter select · e edit · r reset · Esc close) ",
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            )),
        rect,
    );

    let items: Vec<ListItem> = MasterPromptPreset::ALL
        .iter()
        .enumerate()
        .map(|(i, preset)| {
            let active = *preset == app.config.prompt_preset;
            let selected = i == app.modal_idx;
            let style = if selected {
                Style::default().bg(t.bg_selected)
            } else {
                Style::default()
            };
            let edited = if app.config.has_prompt_override(*preset) { " [edited]" } else { "" };
            let badge = match (active, !edited.is_empty()) {
                (true, true) => " [edited] ●",
                (true, false) => " ●",
                (false, true) => " [edited]",
                (false, false) => "",
            };
            ListItem::new(Line::from(vec![
                Span::styled(if selected { " ❯ " } else { "   " }, Style::default().fg(t.accent)),
                Span::styled(
                    format!("{:<17}", preset.label()),
                    Style::default()
                        .fg(if active { t.accent } else { t.text_primary })
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(preset.desc(), Style::default().fg(t.text_muted)),
                Span::styled(badge, Style::default().fg(t.ok_fg)),
            ]))
            .style(style)
        })
        .collect();

    frame.render_widget(List::new(items), inner[0]);

    let hovered = MasterPromptPreset::ALL
        .get(app.modal_idx)
        .copied()
        .unwrap_or(MasterPromptPreset::Vivid);
    let override_txt = app.config.effective_prompt_override(hovered);
    let preview_preset = if !override_txt.trim().is_empty() {
        MasterPromptPreset::Custom
    } else {
        hovered
    };
    let preview_text = master_prompt_body(
        preview_preset,
        override_txt,
        &app.active_char().name,
        &app.active_persona().name,
        app.is_group_chat(),
        "others",
    );
    let preview = Paragraph::new(preview_text)
        .style(Style::default().fg(t.text_primary))
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(t.border_dim))
                .title(Span::styled(
                    format!(" Preview: {} ", hovered.label()),
                    Style::default().fg(t.accent_soft),
                )),
        );
    frame.render_widget(preview, inner[1]);

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "  Automatically injected into every turn — no need to teach bots how to RP.",
            Style::default().fg(t.text_dim),
        ))),
        inner[2],
    );
}

fn draw_custom_prompt_editor_modal(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let rect = centered_rect(area, 86, 76);
    frame.render_widget(Clear, rect);

    let text = if app.custom_prompt_draft.is_empty() {
        "Paste or type your custom master rules here.\nPlaceholders: {user}, {char}\n\n█".to_string()
    } else {
        format!("{}█", app.custom_prompt_draft)
    };
    let p = Paragraph::new(text)
        .style(Style::default().fg(t.text_primary))
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(t.accent))
                .style(Style::default().bg(t.bg_modal))
                .title(Span::styled(
                    format!(" Edit Prompt: {} (paste safe · Shift+Enter newline · Enter save · Esc back) ", app.editing_prompt_preset.label()),
                    Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
                )),
        );
    frame.render_widget(p, rect);
}

fn draw_memory_modal(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let rect = centered_rect(area, 76, 60);
    frame.render_widget(Clear, rect);

    let items: Vec<ListItem> = if app.scene_memory.is_empty() {
        vec![ListItem::new(Line::from(Span::styled(
            "  No pinned facts yet. Use `/pin <fact>` in chat so the bot never forgets it.",
            Style::default().fg(t.text_muted),
        )))]
    } else {
        app.scene_memory
            .iter()
            .enumerate()
            .map(|(i, fact)| {
                let selected = i == app.modal_idx;
                let style = if selected {
                    Style::default().bg(t.bg_selected)
                } else {
                    Style::default()
                };
                ListItem::new(Line::from(vec![
                    Span::styled(if selected { " ❯ " } else { "   " }, Style::default().fg(t.accent)),
                    Span::styled(
                        format!("{}. ", i + 1),
                        Style::default().fg(t.accent_soft).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(fact.clone(), Style::default().fg(t.text_primary)),
                ]))
                .style(style)
            })
            .collect()
    };

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.accent))
            .style(Style::default().bg(t.bg_modal))
            .title(Span::styled(
                " Pinned Scene Memory (d remove · c clear · Esc close) ",
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            )),
    );
    frame.render_widget(list, rect);
}

fn draw_sys_modal(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let rect = centered_rect(area, 86, 80);
    frame.render_widget(Clear, rect);
    let prompt = app.expose_system_prompt();
    let p = Paragraph::new(prompt)
        .style(Style::default().fg(t.text_primary))
        .wrap(Wrap { trim: false })
        .scroll((app.modal_scroll, 0))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(t.accent))
                .style(Style::default().bg(t.bg_modal))
                .title(Span::styled(
                    " Active System Prompt (↑↓ scroll · Esc close) ",
                    Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
                )),
        );
    frame.render_widget(p, rect);
}

fn draw_help_modal(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let rect = centered_rect(area, 76, 78);
    frame.render_widget(Clear, rect);
    let mut lines: Vec<Line> = SLASH_COMMANDS
        .iter()
        .map(|(cmd, desc)| {
            Line::from(vec![
                Span::styled(
                    format!("  {:<12}", cmd),
                    Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
                ),
                Span::styled(*desc, Style::default().fg(t.text_primary)),
            ])
        })
        .collect();
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  Keys: Enter send · Shift+Enter newline · Paste is safe (won't auto-send)",
        Style::default().fg(t.text_muted),
    )));
    lines.push(Line::from(Span::styled(
        "        Ctrl+U clear line · Ctrl+W delete word · Esc menu · Ctrl+C save & quit",
        Style::default().fg(t.text_muted),
    )));
    let p = Paragraph::new(lines)
        .scroll((app.modal_scroll, 0))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(t.accent))
                .style(Style::default().bg(t.bg_modal))
                .title(Span::styled(
                    " Commands & Keys (↑↓ scroll · Esc close) ",
                    Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
                )),
        );
    frame.render_widget(p, rect);
}

fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_long_input_into_multiple_rows() {
        let rows = wrap_input_lines("abcdefghij", 4);
        assert_eq!(rows, vec!["abcd", "efgh", "ij"]);
    }

    #[test]
    fn respects_explicit_newlines_and_cursor() {
        let rows = wrap_input_lines("hello\nworld", 20);
        assert_eq!(rows, vec!["hello", "world"]);
        assert_eq!(cursor_row_col("hello\nworld", 6, 20), (1, 0));
        assert_eq!(cursor_row_col("abcdef", 5, 4), (1, 1));
    }
}

fn draw_lorebook_modal(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let rect = centered_rect(area, 82, 64);
    frame.render_widget(Clear, rect);

    let items: Vec<ListItem> = if app.lorebook.is_empty() {
        vec![ListItem::new(Line::from(Span::styled(
            "  No lore entries yet. Use `/lore add key1, key2 :: fact` in chat.",
            Style::default().fg(t.text_muted),
        )))]
    } else {
        app.lorebook
            .iter()
            .enumerate()
            .map(|(i, entry)| {
                let selected = i == app.modal_idx;
                let style = if selected {
                    Style::default().bg(t.bg_selected)
                } else {
                    Style::default()
                };
                ListItem::new(vec![
                    Line::from(vec![
                        Span::styled(
                            if selected { " ❯ " } else { "   " },
                            Style::default().fg(t.accent),
                        ),
                        Span::styled(
                            format!("{}. [{}]", i + 1, entry.keywords.join(", ")),
                            Style::default()
                                .fg(t.accent_soft)
                                .add_modifier(Modifier::BOLD),
                        ),
                    ]),
                    Line::from(vec![
                        Span::raw("      "),
                        Span::styled(entry.content.clone(), Style::default().fg(t.text_primary)),
                    ]),
                ])
                .style(style)
            })
            .collect()
    };

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.accent))
            .style(Style::default().bg(t.bg_modal))
            .title(Span::styled(
                " Keyword Lorebook (triggers automatically · d remove · c clear · Esc close) ",
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            )),
    );
    frame.render_widget(list, rect);
}

fn draw_model_installer_modal(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let rect = centered_rect(area, 82, 74);
    frame.render_widget(Clear, rect);

    let inner = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(8),
            Constraint::Length(7),
        ])
        .split(rect);

    frame.render_widget(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.accent))
            .style(Style::default().bg(t.bg_modal))
            .title(Span::styled(
                " In-App Offline Model Installer (Ollama) ",
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            )),
        rect,
    );

    let status_lines = if app.scan.ollama_installed {
        vec![
            Line::from(vec![
                Span::styled("  ● ", Style::default().fg(t.ok_fg)),
                Span::styled("Ollama detected. Pick a model and press Enter to pull it right here.", Style::default().fg(t.text_primary)),
            ]),
            Line::from(Span::styled(
                "    Auto-rescans and selects the model when finished. Esc cancels an active pull.",
                Style::default().fg(t.text_dim),
            )),
        ]
    } else {
        vec![
            Line::from(vec![
                Span::styled("  ⚠ ", Style::default().fg(t.warn_fg)),
                Span::styled("Ollama not found on PATH. Install it once, then press [r] to rescan:", Style::default().fg(t.warn_fg)),
            ]),
            Line::from(Span::styled(
                "    Linux/macOS: curl -fsSL https://ollama.com/install.sh | sh   |   Win: winget install Ollama.Ollama",
                Style::default().fg(t.text_primary),
            )),
        ]
    };
    frame.render_widget(Paragraph::new(status_lines).wrap(Wrap { trim: false }), inner[0]);

    let items: Vec<ListItem> = INSTALLABLE_OLLAMA_MODELS
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let selected = i == app.modal_idx;
            let installed = app
                .scan
                .models
                .iter()
                .any(|lm| lm.backend == BackendKind::Ollama && lm.name.starts_with(m.id));
            let style = if selected {
                Style::default().bg(t.bg_selected)
            } else {
                Style::default()
            };
            ListItem::new(Line::from(vec![
                Span::styled(if selected { " ❯ " } else { "   " }, Style::default().fg(t.accent)),
                Span::styled(
                    format!("{:<16}", m.id),
                    Style::default()
                        .fg(if installed { t.ok_fg } else { t.text_primary })
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("{:<10}", m.size), Style::default().fg(t.accent_soft)),
                Span::styled(m.desc, Style::default().fg(t.text_muted)),
                Span::styled(
                    if installed { "  [installed]" } else { "" },
                    Style::default().fg(t.ok_fg),
                ),
            ]))
            .style(style)
        })
        .collect();
    frame.render_widget(List::new(items), inner[1]);

    let log_lines: Vec<Line<'static>> = if app.pull_log.is_empty() {
        vec![Line::from(Span::styled(
            "  No download running. Select a model above and press Enter.",
            Style::default().fg(t.text_dim),
        ))]
    } else {
        app.pull_log
            .iter()
            .rev()
            .take(5)
            .rev()
            .map(|l| Line::from(Span::styled(format!("  {}", l), Style::default().fg(t.text_primary))))
            .collect()
    };
    let log_title = if app.is_pulling {
        format!(" Downloading {} (Esc to cancel) ", app.pull_model_name)
    } else {
        " Output ".to_string()
    };
    let log_box = Paragraph::new(log_lines)
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(if app.is_pulling { t.accent } else { t.border_dim }))
                .title(Span::styled(log_title, Style::default().fg(t.accent_soft))),
        );
    frame.render_widget(log_box, inner[2]);
}

fn draw_cloud_setup_modal(frame: &mut Frame, app: &App, t: &ThemePalette, area: Rect) {
    let rect = centered_rect(area, 80, 68);
    frame.render_widget(Clear, rect);

    let f = &app.cloud_form;
    let masked_key = if f.api_key.is_empty() {
        format!("(empty — falls back to ${})", f.provider.env_var())
    } else {
        let len = f.api_key.chars().count();
        if len <= 8 {
            "•".repeat(len)
        } else {
            let tail: String = f.api_key.chars().skip(len - 4).collect();
            format!("••••••••{}", tail)
        }
    };

    let url_display = if f.base_url.trim().is_empty() {
        format!("{} (default)", f.provider.default_base_url())
    } else {
        f.base_url.clone()
    };
    let model_display = if f.model.trim().is_empty() {
        format!("{} (default)", f.provider.default_model())
    } else {
        f.model.clone()
    };

    let mut lines = vec![
        Line::from(vec![
            Span::styled("  ⚠ ", Style::default().fg(t.warn_fg).add_modifier(Modifier::BOLD)),
            Span::styled(
                CLOUD_WARNING,
                Style::default().fg(t.warn_fg).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
    ];

    let rows: [(&str, String); 5] = [
        ("Enabled", if f.enabled { "ON  (Space/←→ to toggle)".to_string() } else { "OFF (Space/←→ to toggle)".to_string() }),
        ("Provider", format!("{}  (Space/←→ to cycle)", f.provider.label())),
        ("Base URL", url_display),
        ("Model", model_display),
        ("API Key", masked_key),
    ];

    for (idx, (label, val)) in rows.iter().enumerate() {
        let active = f.field == idx;
        let cursor = if active && idx >= 2 { "█" } else { "" };
        lines.push(Line::from(vec![
            Span::styled(if active { " ❯ " } else { "   " }, Style::default().fg(t.accent)),
            Span::styled(
                format!("{:<10} ", format!("{}:", label)),
                Style::default()
                    .fg(if active { t.accent_soft } else { t.text_muted })
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{}{}", val, cursor),
                Style::default().fg(if idx == 0 && f.enabled {
                    t.warn_fg
                } else {
                    t.text_primary
                }),
            ),
        ]));
        lines.push(Line::from(""));
    }

    lines.push(Line::from(Span::styled(
        "  Tab / ↑↓ move · Space toggle · paste key safe · Enter save · Esc cancel",
        Style::default().fg(t.text_dim),
    )));

    let p = Paragraph::new(lines).wrap(Wrap { trim: false }).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.warn_fg))
            .style(Style::default().bg(t.bg_modal))
            .title(Span::styled(
                " Cloud API Setup (Optional) ",
                Style::default().fg(t.warn_fg).add_modifier(Modifier::BOLD),
            )),
    );
    frame.render_widget(p, rect);
}
