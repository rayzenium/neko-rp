mod app;
mod cat;
mod character;
mod client;
mod config;
mod models;
mod parser;
mod theme;
mod ui;

use app::{ActiveModal, App, CharForm, PersonaForm, Screen, MENU_ITEM_COUNT};
use character::load_all_characters;
use config::{AppConfig, MasterPromptPreset, PetKind};
use crossterm::event::{
    self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEventKind, KeyModifiers,
};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use models::scan_local_models;
use parser::normalize_pasted_text;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::time::Duration;
use theme::ThemeKind;

fn restore_terminal() {
    let _ = disable_raw_mode();
    let mut stdout = io::stdout();
    let _ = execute!(stdout, DisableBracketedPaste, LeaveAlternateScreen);
    let _ = execute!(stdout, crossterm::cursor::Show);
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(first) = args.first() {
        match first.as_str() {
            "--help" | "-h" => {
                println!("neko-rp v0.6.1");
                println!("Claude Code-inspired offline solo & group roleplay CLI in pure Rust\n");
                println!("Usage:");
                println!("  neko-rp              Launch main menu & interactive TUI");
                println!("  neko-rp --scan       Scan installed backends & offline models");
                println!("  neko-rp --chars      List saved characters");
                println!("  neko-rp --version    Print version");
                return Ok(());
            }
            "--version" | "-V" => {
                println!("neko-rp 0.6.1");
                return Ok(());
            }
            "--scan" => {
                let cfg = AppConfig::load();
                let report = scan_local_models(&cfg.extra_model_dirs, &cfg.custom_endpoints);
                let logo = cat::generate_random_cat_logo(cat::time_seed());
                for line in &logo.lines {
                    println!("{}", line);
                }
                println!("neko-rp model scan\n");
                println!(
                    "Installed tools: {}",
                    if report.installed_tools.is_empty() {
                        "none detected on PATH".to_string()
                    } else {
                        report.installed_tools.join(", ")
                    }
                );
                if report.models.is_empty() {
                    println!("\nNo offline models found.");
                } else {
                    println!("\n{:<36} {:<14} {:<10} {}", "MODEL", "BACKEND", "SIZE", "DETAIL");
                    for m in &report.models {
                        println!(
                            "{:<36} {:<14} {:<10} {}",
                            m.name,
                            m.backend.label(),
                            m.size_display,
                            m.detail
                        );
                    }
                }
                for w in &report.warnings {
                    println!("\nNote: {}", w);
                }
                return Ok(());
            }
            "--chars" => {
                let chars = load_all_characters();
                for ch in chars {
                    println!("- {} — {}", ch.name, ch.tagline);
                }
                return Ok(());
            }
            _ => {}
        }
    }

    run_tui()
}

fn run_tui() -> io::Result<()> {
    // Always restore terminal state on panic so the shell is never left broken.
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        prev_hook(info);
    }));

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableBracketedPaste)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    let res = event_loop(&mut terminal, &mut app);

    if !app.transcript.is_empty() {
        app.save_last_session();
    }

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        DisableBracketedPaste,
        LeaveAlternateScreen
    )?;
    terminal.show_cursor()?;

    res
}

fn event_loop<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> io::Result<()> {
    while !app.should_quit {
        app.on_tick();
        terminal.draw(|f| ui::draw(f, app))?;

        if event::poll(Duration::from_millis(80))? {
            // Drain a small batch of queued events so rapid typing/pasting stays responsive
            let mut processed = 0usize;
            loop {
                match event::read()? {
                    Event::Key(key) => {
                        if key.kind == KeyEventKind::Press {
                            handle_key_event(app, key.code, key.modifiers);
                        }
                    }
                    Event::Paste(raw) => {
                        handle_paste_event(app, &raw);
                    }
                    Event::Resize(_, _) => {}
                    _ => {}
                }
                processed += 1;
                if app.should_quit || processed >= 64 || !event::poll(Duration::from_millis(0))? {
                    break;
                }
            }
        }
    }
    Ok(())
}

fn handle_paste_event(app: &mut App, raw: &str) {
    match app.modal {
        ActiveModal::None => {
            if app.screen == Screen::Chat {
                app.insert_str(raw);
            }
        }
        ActiveModal::CharForm { .. } => {
            let allow_nl = app.char_form.is_multiline_field();
            let cleaned = normalize_pasted_text(raw, allow_nl);
            app.char_form.current_mut().push_str(&cleaned);
            app.set_toast("Pasted into character field.");
        }
        ActiveModal::PersonaForm { .. } => {
            let allow_nl = app.persona_form.is_multiline_field();
            let cleaned = normalize_pasted_text(raw, allow_nl);
            app.persona_form.current_mut().push_str(&cleaned);
            app.set_toast("Pasted into persona field.");
        }
        ActiveModal::CustomPromptEditor => {
            let cleaned = normalize_pasted_text(raw, true);
            app.custom_prompt_draft.push_str(&cleaned);
            app.set_toast("Pasted into custom Master Prompt.");
        }
        ActiveModal::CloudSetup => {
            if let Some(buf) = app.cloud_form.text_mut() {
                let cleaned = normalize_pasted_text(raw, false);
                buf.push_str(&cleaned);
                app.set_toast("Pasted into Cloud API field.");
            }
        }
        // Ignore pastes on menus/pickers so stray text never triggers deletes/quits
        _ => {}
    }
}

fn handle_key_event(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    if modifiers.contains(KeyModifiers::CONTROL) && code == KeyCode::Char('c') {
        app.save_last_session();
        app.should_quit = true;
        return;
    }

    match app.modal {
        ActiveModal::None => match app.screen {
            Screen::Menu => handle_menu_key(app, code),
            Screen::Home => handle_home_key(app, code),
            Screen::Chat => handle_chat_key(app, code, modifiers),
        },
        ActiveModal::Models => handle_models_key(app, code),
        ActiveModal::ModelInstaller => handle_model_installer_key(app, code),
        ActiveModal::CloudSetup => handle_cloud_setup_key(app, code, modifiers),
        ActiveModal::Characters => handle_chars_key(app, code),
        ActiveModal::GroupBuilder => handle_group_builder_key(app, code),
        ActiveModal::CharForm { editing_idx } => {
            handle_char_form_key(app, code, modifiers, editing_idx)
        }
        ActiveModal::Personas => handle_personas_key(app, code),
        ActiveModal::PersonaForm { editing_idx } => {
            handle_persona_form_key(app, code, modifiers, editing_idx)
        }
        ActiveModal::PetPicker => handle_pet_picker_key(app, code),
        ActiveModal::ThemePicker => handle_theme_picker_key(app, code),
        ActiveModal::PromptPicker => handle_prompt_picker_key(app, code),
        ActiveModal::CustomPromptEditor => handle_custom_prompt_editor_key(app, code, modifiers),
        ActiveModal::Memory => handle_memory_key(app, code),
        ActiveModal::Lorebook => handle_lorebook_key(app, code),
        ActiveModal::SystemPrompt | ActiveModal::Help => handle_scrollable_modal_key(app, code),
    }
}

fn handle_scrollable_modal_key(app: &mut App, code: KeyCode) {
    match code {
        KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q') => {
            app.modal = ActiveModal::None;
            app.modal_scroll = 0;
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.modal_scroll = app.modal_scroll.saturating_sub(1);
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.modal_scroll = app.modal_scroll.saturating_add(1);
        }
        KeyCode::PageUp => {
            app.modal_scroll = app.modal_scroll.saturating_sub(8);
        }
        KeyCode::PageDown => {
            app.modal_scroll = app.modal_scroll.saturating_add(8);
        }
        _ => {}
    }
}

fn handle_menu_key(app: &mut App, code: KeyCode) {
    match code {
        KeyCode::Up | KeyCode::Char('k') => {
            app.menu_idx = if app.menu_idx == 0 {
                MENU_ITEM_COUNT - 1
            } else {
                app.menu_idx - 1
            };
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.menu_idx = (app.menu_idx + 1) % MENU_ITEM_COUNT;
        }
        KeyCode::Char('g') => app.reroll_logo(),
        KeyCode::Char('r') => app.rescan_models(),
        KeyCode::Char('t') => {
            app.modal_idx = ThemeKind::ALL
                .iter()
                .position(|t| *t == app.config.theme)
                .unwrap_or(0);
            app.modal = ActiveModal::ThemePicker;
        }
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Enter => match app.menu_idx {
            0 => app.continue_last_session(),
            1 => {
                app.home_idx = app.active_char_idx;
                app.screen = Screen::Home;
            }
            2 => app.open_group_builder(),
            3 => {
                app.char_form = CharForm::default();
                app.modal = ActiveModal::CharForm { editing_idx: None };
            }
            4 => {
                app.modal_idx = app.active_persona_idx;
                app.modal = ActiveModal::Personas;
            }
            5 => {
                app.modal_idx = app.active_model_idx.unwrap_or(0);
                app.modal = ActiveModal::Models;
            }
            6 => app.open_model_installer(),
            7 => app.open_cloud_setup(),
            8 => {
                app.modal_idx = PetKind::ALL
                    .iter()
                    .position(|p| *p == app.config.pet)
                    .unwrap_or(0);
                app.modal = ActiveModal::PetPicker;
            }
            9 => {
                app.modal_idx = ThemeKind::ALL
                    .iter()
                    .position(|t| *t == app.config.theme)
                    .unwrap_or(0);
                app.modal = ActiveModal::ThemePicker;
            }
            10 => {
                app.modal_idx = MasterPromptPreset::ALL
                    .iter()
                    .position(|p| *p == app.config.prompt_preset)
                    .unwrap_or(0);
                app.modal = ActiveModal::PromptPicker;
            }
            _ => app.should_quit = true,
        },
        _ => {}
    }
}

fn handle_home_key(app: &mut App, code: KeyCode) {
    let len = app.characters.len();
    match code {
        KeyCode::Esc => app.screen = Screen::Menu,
        KeyCode::Up | KeyCode::Char('k') => {
            if len > 0 {
                app.home_idx = if app.home_idx == 0 { len - 1 } else { app.home_idx - 1 };
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 {
                app.home_idx = (app.home_idx + 1) % len;
            }
        }
        KeyCode::Enter => {
            app.enter_chat_with(app.home_idx);
        }
        KeyCode::Char('s') => {
            app.start_new_chat_with(app.home_idx);
        }
        KeyCode::Char('c') => {
            app.open_group_builder();
        }
        KeyCode::Char('n') => {
            app.char_form = CharForm::default();
            app.modal = ActiveModal::CharForm { editing_idx: None };
        }
        KeyCode::Char('e') => {
            if let Some(ch) = app.characters.get(app.home_idx) {
                app.char_form = CharForm::from_char(ch);
                app.modal = ActiveModal::CharForm {
                    editing_idx: Some(app.home_idx),
                };
            }
        }
        KeyCode::Char('u') => {
            app.modal_idx = app.active_persona_idx;
            app.modal = ActiveModal::Personas;
        }
        KeyCode::Char('m') => {
            app.modal_idx = app.active_model_idx.unwrap_or(0);
            app.modal = ActiveModal::Models;
        }
        KeyCode::Char('p') => {
            app.modal_idx = PetKind::ALL
                .iter()
                .position(|p| *p == app.config.pet)
                .unwrap_or(0);
            app.modal = ActiveModal::PetPicker;
        }
        KeyCode::Char('t') => {
            app.modal_idx = ThemeKind::ALL
                .iter()
                .position(|t| *t == app.config.theme)
                .unwrap_or(0);
            app.modal = ActiveModal::ThemePicker;
        }
        KeyCode::Char('g') => app.reroll_logo(),
        KeyCode::Char('d') => {
            if len > 0 {
                app.delete_character_at(app.home_idx);
            }
        }
        KeyCode::Char('q') => app.should_quit = true,
        _ => {}
    }
}

fn handle_chat_key(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    if modifiers.contains(KeyModifiers::CONTROL) {
        match code {
            KeyCode::Char('x') if app.is_generating => {
                app.cancel_generation();
                return;
            }
            KeyCode::Char('a') => {
                app.cursor = 0;
                return;
            }
            KeyCode::Char('e') => {
                app.cursor = app.input.chars().count();
                return;
            }
            KeyCode::Char('u') => {
                app.kill_to_start();
                return;
            }
            KeyCode::Char('w') => {
                app.delete_word_back();
                return;
            }
            _ => {}
        }
    }

    match code {
        KeyCode::Esc => {
            if app.is_generating {
                app.cancel_generation();
            } else {
                app.save_last_session();
                app.screen = Screen::Menu;
            }
        }
        KeyCode::Enter => {
            if modifiers.contains(KeyModifiers::SHIFT) || modifiers.contains(KeyModifiers::ALT) {
                app.insert_char('\n');
            } else {
                app.submit_input();
            }
        }
        KeyCode::Backspace => app.backspace(),
        KeyCode::Delete => app.delete_at_cursor(),
        KeyCode::Left => {
            if modifiers.contains(KeyModifiers::ALT) {
                app.swipe_last_reply(-1);
            } else {
                app.move_cursor_left();
            }
        }
        KeyCode::Right => {
            if modifiers.contains(KeyModifiers::ALT) {
                app.swipe_last_reply(1);
            } else {
                app.move_cursor_right();
            }
        }
        KeyCode::Home => app.cursor = 0,
        KeyCode::End => app.cursor = app.input.chars().count(),
        KeyCode::PageUp => {
            app.scroll_from_bottom = app.scroll_from_bottom.saturating_add(5);
        }
        KeyCode::PageDown => {
            app.scroll_from_bottom = app.scroll_from_bottom.saturating_sub(5);
        }
        KeyCode::Tab => {
            let sugg = app.slash_suggestions();
            if let Some((cmd, _)) = sugg.first() {
                app.input = (*cmd).to_string();
                app.cursor = app.input.chars().count();
            }
        }
        KeyCode::Char('[') if app.input.is_empty() && !modifiers.contains(KeyModifiers::CONTROL) => {
            app.swipe_last_reply(-1);
        }
        KeyCode::Char(']') if app.input.is_empty() && !modifiers.contains(KeyModifiers::CONTROL) => {
            app.swipe_last_reply(1);
        }
        KeyCode::Char(c) => {
            if !modifiers.contains(KeyModifiers::CONTROL) {
                app.insert_char(c);
            }
        }
        _ => {}
    }
}

fn handle_group_builder_key(app: &mut App, code: KeyCode) {
    let len = app.characters.len();
    match code {
        KeyCode::Esc => app.modal = ActiveModal::None,
        KeyCode::Up | KeyCode::Char('k') => {
            if len > 0 {
                app.modal_idx = if app.modal_idx == 0 { len - 1 } else { app.modal_idx - 1 };
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 {
                app.modal_idx = (app.modal_idx + 1) % len;
            }
        }
        KeyCode::Char(' ') => {
            app.toggle_group_draft(app.modal_idx);
        }
        KeyCode::Char('m') => {
            app.group_reply_mode = app.group_reply_mode.next();
        }
        KeyCode::Enter => {
            app.start_group_chat_from_draft();
        }
        _ => {}
    }
}

fn handle_models_key(app: &mut App, code: KeyCode) {
    let len = app.scan.models.len();
    match code {
        KeyCode::Esc => app.modal = ActiveModal::None,
        KeyCode::Char('r') => {
            app.rescan_models();
            app.modal_idx = app.active_model_idx.unwrap_or(0);
        }
        KeyCode::Char('i') => {
            app.open_model_installer();
        }
        KeyCode::Char('c') => {
            app.open_cloud_setup();
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if len > 0 {
                app.modal_idx = if app.modal_idx == 0 { len - 1 } else { app.modal_idx - 1 };
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 {
                app.modal_idx = (app.modal_idx + 1) % len;
            }
        }
        KeyCode::Enter => {
            if len > 0 {
                app.select_model(app.modal_idx);
            }
            app.modal = ActiveModal::None;
        }
        _ => {}
    }
}

fn handle_chars_key(app: &mut App, code: KeyCode) {
    let len = app.characters.len();
    match code {
        KeyCode::Esc => app.modal = ActiveModal::None,
        KeyCode::Char('n') => {
            app.char_form = CharForm::default();
            app.modal = ActiveModal::CharForm { editing_idx: None };
        }
        KeyCode::Char('e') => {
            if let Some(ch) = app.characters.get(app.modal_idx) {
                app.char_form = CharForm::from_char(ch);
                app.modal = ActiveModal::CharForm {
                    editing_idx: Some(app.modal_idx),
                };
            }
        }
        KeyCode::Char('d') => {
            if len > 0 {
                app.delete_character_at(app.modal_idx);
                if app.modal_idx >= app.characters.len() {
                    app.modal_idx = app.characters.len().saturating_sub(1);
                }
            }
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if len > 0 {
                app.modal_idx = if app.modal_idx == 0 { len - 1 } else { app.modal_idx - 1 };
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 {
                app.modal_idx = (app.modal_idx + 1) % len;
            }
        }
        KeyCode::Enter => {
            if len > 0 {
                app.group_members.clear();
                app.select_character(app.modal_idx);
            }
            app.modal = ActiveModal::None;
        }
        KeyCode::Char('s') => {
            if len > 0 {
                app.start_new_chat_with(app.modal_idx);
            }
            app.modal = ActiveModal::None;
        }
        _ => {}
    }
}

fn handle_char_form_key(
    app: &mut App,
    code: KeyCode,
    modifiers: KeyModifiers,
    editing_idx: Option<usize>,
) {
    match code {
        KeyCode::Esc => app.modal = ActiveModal::None,
        KeyCode::Tab | KeyCode::Down => app.char_form.next_field(),
        KeyCode::BackTab | KeyCode::Up => app.char_form.prev_field(),
        KeyCode::Enter => {
            if (modifiers.contains(KeyModifiers::SHIFT) || modifiers.contains(KeyModifiers::ALT))
                && app.char_form.is_multiline_field()
            {
                app.char_form.current_mut().push('\n');
            } else {
                app.save_char_form(editing_idx);
            }
        }
        KeyCode::Backspace => {
            app.char_form.current_mut().pop();
        }
        KeyCode::Char(c) => {
            if !modifiers.contains(KeyModifiers::CONTROL) {
                app.char_form.current_mut().push(c);
            }
        }
        _ => {}
    }
}

fn handle_personas_key(app: &mut App, code: KeyCode) {
    let len = app.personas.len();
    match code {
        KeyCode::Esc => app.modal = ActiveModal::None,
        KeyCode::Char('n') => {
            app.persona_form = PersonaForm::default();
            app.modal = ActiveModal::PersonaForm { editing_idx: None };
        }
        KeyCode::Char('e') => {
            if let Some(p) = app.personas.get(app.modal_idx) {
                app.persona_form = PersonaForm::from_persona(p);
                app.modal = ActiveModal::PersonaForm {
                    editing_idx: Some(app.modal_idx),
                };
            }
        }
        KeyCode::Char('d') => {
            if len > 0 {
                app.delete_persona_at(app.modal_idx);
                if app.modal_idx >= app.personas.len() {
                    app.modal_idx = app.personas.len().saturating_sub(1);
                }
            }
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if len > 0 {
                app.modal_idx = if app.modal_idx == 0 { len - 1 } else { app.modal_idx - 1 };
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 {
                app.modal_idx = (app.modal_idx + 1) % len;
            }
        }
        KeyCode::Enter => {
            if len > 0 {
                app.select_persona(app.modal_idx);
            }
            app.modal = ActiveModal::None;
        }
        _ => {}
    }
}

fn handle_persona_form_key(
    app: &mut App,
    code: KeyCode,
    modifiers: KeyModifiers,
    editing_idx: Option<usize>,
) {
    match code {
        KeyCode::Esc => app.modal = ActiveModal::Personas,
        KeyCode::Tab | KeyCode::Down => app.persona_form.next_field(),
        KeyCode::BackTab | KeyCode::Up => app.persona_form.prev_field(),
        KeyCode::Enter => {
            if (modifiers.contains(KeyModifiers::SHIFT) || modifiers.contains(KeyModifiers::ALT))
                && app.persona_form.is_multiline_field()
            {
                app.persona_form.current_mut().push('\n');
            } else {
                app.save_persona_form(editing_idx);
            }
        }
        KeyCode::Backspace => {
            app.persona_form.current_mut().pop();
        }
        KeyCode::Char(c) => {
            if !modifiers.contains(KeyModifiers::CONTROL) {
                app.persona_form.current_mut().push(c);
            }
        }
        _ => {}
    }
}

fn handle_pet_picker_key(app: &mut App, code: KeyCode) {
    let len = PetKind::ALL.len();
    match code {
        KeyCode::Esc => app.modal = ActiveModal::None,
        KeyCode::Up | KeyCode::Char('k') => {
            app.modal_idx = if app.modal_idx == 0 { len - 1 } else { app.modal_idx - 1 };
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.modal_idx = (app.modal_idx + 1) % len;
        }
        KeyCode::Enter => {
            app.select_pet(app.modal_idx);
            app.modal = ActiveModal::None;
        }
        _ => {}
    }
}

fn handle_theme_picker_key(app: &mut App, code: KeyCode) {
    let len = ThemeKind::ALL.len();
    match code {
        KeyCode::Esc => app.modal = ActiveModal::None,
        KeyCode::Up | KeyCode::Char('k') => {
            app.modal_idx = if app.modal_idx == 0 { len - 1 } else { app.modal_idx - 1 };
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.modal_idx = (app.modal_idx + 1) % len;
        }
        KeyCode::Enter => {
            app.select_theme(app.modal_idx);
            app.modal = ActiveModal::None;
        }
        _ => {}
    }
}

fn handle_prompt_picker_key(app: &mut App, code: KeyCode) {
    let len = MasterPromptPreset::ALL.len();
    match code {
        KeyCode::Esc => app.modal = ActiveModal::None,
        KeyCode::Up | KeyCode::Char('k') => {
            app.modal_idx = if app.modal_idx == 0 { len - 1 } else { app.modal_idx - 1 };
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.modal_idx = (app.modal_idx + 1) % len;
        }
        KeyCode::Char('e') => {
            if let Some(preset) = MasterPromptPreset::ALL.get(app.modal_idx).copied() {
                app.open_prompt_editor(preset);
            }
        }
        KeyCode::Char('r') => {
            if let Some(preset) = MasterPromptPreset::ALL.get(app.modal_idx).copied() {
                app.reset_prompt_override(preset);
            }
        }
        KeyCode::Enter => {
            if MasterPromptPreset::ALL.get(app.modal_idx) == Some(&MasterPromptPreset::Custom) {
                app.open_prompt_editor(MasterPromptPreset::Custom);
            } else {
                app.select_prompt_preset(app.modal_idx);
                app.modal = ActiveModal::None;
            }
        }
        _ => {}
    }
}

fn handle_custom_prompt_editor_key(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    match code {
        KeyCode::Esc => app.modal = ActiveModal::PromptPicker,
        KeyCode::Enter => {
            if modifiers.contains(KeyModifiers::SHIFT) || modifiers.contains(KeyModifiers::ALT) {
                app.custom_prompt_draft.push('\n');
            } else {
                app.save_custom_master_prompt();
                app.modal = ActiveModal::None;
            }
        }
        KeyCode::Backspace => {
            app.custom_prompt_draft.pop();
        }
        KeyCode::Char(c) => {
            if !modifiers.contains(KeyModifiers::CONTROL) {
                app.custom_prompt_draft.push(c);
            }
        }
        _ => {}
    }
}

fn handle_memory_key(app: &mut App, code: KeyCode) {
    let len = app.scene_memory.len();
    match code {
        KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q') => app.modal = ActiveModal::None,
        KeyCode::Up | KeyCode::Char('k') => {
            if len > 0 {
                app.modal_idx = if app.modal_idx == 0 { len - 1 } else { app.modal_idx - 1 };
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 {
                app.modal_idx = (app.modal_idx + 1) % len;
            }
        }
        KeyCode::Char('d') => {
            if len > 0 {
                app.remove_memory_at(app.modal_idx);
                if app.modal_idx >= app.scene_memory.len() {
                    app.modal_idx = app.scene_memory.len().saturating_sub(1);
                }
            }
        }
        KeyCode::Char('c') => {
            app.scene_memory.clear();
            app.save_last_session();
            app.modal_idx = 0;
            app.set_toast("Cleared scene memory.");
        }
        _ => {}
    }
}

fn handle_lorebook_key(app: &mut App, code: KeyCode) {
    let len = app.lorebook.len();
    match code {
        KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q') => app.modal = ActiveModal::None,
        KeyCode::Up | KeyCode::Char('k') => {
            if len > 0 {
                app.modal_idx = if app.modal_idx == 0 { len - 1 } else { app.modal_idx - 1 };
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if len > 0 {
                app.modal_idx = (app.modal_idx + 1) % len;
            }
        }
        KeyCode::Char('d') => {
            if len > 0 {
                app.remove_lore_at(app.modal_idx);
                if app.modal_idx >= app.lorebook.len() {
                    app.modal_idx = app.lorebook.len().saturating_sub(1);
                }
            }
        }
        KeyCode::Char('c') => {
            app.lorebook.clear();
            app.save_last_session();
            app.modal_idx = 0;
            app.set_toast("Cleared lorebook.");
        }
        _ => {}
    }
}

fn handle_model_installer_key(app: &mut App, code: KeyCode) {
    let len = models::INSTALLABLE_OLLAMA_MODELS.len();
    match code {
        KeyCode::Esc => {
            if app.is_pulling {
                app.cancel_model_pull();
            } else {
                app.modal = ActiveModal::None;
            }
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if !app.is_pulling && len > 0 {
                app.modal_idx = if app.modal_idx == 0 { len - 1 } else { app.modal_idx - 1 };
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if !app.is_pulling && len > 0 {
                app.modal_idx = (app.modal_idx + 1) % len;
            }
        }
        KeyCode::Char('r') => {
            app.rescan_models();
        }
        KeyCode::Enter => {
            app.start_model_pull(app.modal_idx);
        }
        _ => {}
    }
}

fn handle_cloud_setup_key(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    match code {
        KeyCode::Esc => app.modal = ActiveModal::None,
        KeyCode::Tab | KeyCode::Down => app.cloud_form.next_field(),
        KeyCode::BackTab | KeyCode::Up => app.cloud_form.prev_field(),
        KeyCode::Enter => {
            app.save_cloud_setup();
        }
        KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') if app.cloud_form.field == 0 => {
            app.cloud_form.enabled = !app.cloud_form.enabled;
        }
        KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') if app.cloud_form.field == 1 => {
            app.cloud_form.provider = app.cloud_form.provider.next();
            app.cloud_form.base_url.clear();
            app.cloud_form.model.clear();
        }
        KeyCode::Backspace => {
            if let Some(buf) = app.cloud_form.text_mut() {
                buf.pop();
            }
        }
        KeyCode::Char(c) => {
            if !modifiers.contains(KeyModifiers::CONTROL) {
                if let Some(buf) = app.cloud_form.text_mut() {
                    buf.push(c);
                }
            }
        }
        _ => {}
    }
}
