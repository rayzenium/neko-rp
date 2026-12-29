use crate::cat::{generate_random_cat_logo, time_seed, CatLogo, CatMood};
use crate::character::{delete_character, load_all_characters, save_character, Character};
use crate::client::{build_stop_sequences, run_ollama_pull, send_chat_stream, ChatMessage, PullEvent, Role, StreamEvent};
use crate::config::{
    load_personas, save_personas, AppConfig, CloudConfig, CloudProvider, LoreEntry,
    MasterPromptPreset, PetKind, UserPersona,
};
use crate::models::{scan_local_models, BackendKind, LocalModel, ScanReport, INSTALLABLE_OLLAMA_MODELS};
use crate::parser::{build_forbidden_speakers, ensure_speaker_prefix, find_impersonation_cut, normalize_pasted_text, truncate_impersonation, StreamThinkFilter};
use crate::theme::ThemeKind;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::thread;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Menu,
    Home,
    Chat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GroupReplyMode {
    #[default]
    Smart,
    All,
    One,
}

impl GroupReplyMode {
    pub fn label(self) -> &'static str {
        match self {
            GroupReplyMode::Smart => "Smart (1–2)",
            GroupReplyMode::All => "All Members",
            GroupReplyMode::One => "One (rotate)",
        }
    }

    pub fn next(self) -> Self {
        match self {
            GroupReplyMode::Smart => GroupReplyMode::All,
            GroupReplyMode::All => GroupReplyMode::One,
            GroupReplyMode::One => GroupReplyMode::Smart,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DisplayKind {
    User,
    Character(String),
    Notice,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayEntry {
    pub kind: DisplayKind,
    pub text: String,
    #[serde(default)]
    pub swipes: Vec<String>,
    #[serde(default)]
    pub active_swipe: usize,
}

impl DisplayEntry {
    pub fn new(kind: DisplayKind, text: String) -> Self {
        Self {
            kind,
            text,
            swipes: Vec::new(),
            active_swipe: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveModal {
    None,
    Models,
    ModelInstaller,
    CloudSetup,
    Characters,
    GroupBuilder,
    CharForm { editing_idx: Option<usize> },
    Personas,
    PersonaForm { editing_idx: Option<usize> },
    PetPicker,
    ThemePicker,
    PromptPicker,
    CustomPromptEditor,
    Memory,
    Lorebook,
    SystemPrompt,
    Help,
}

#[derive(Debug, Clone, Default)]
pub struct CharForm {
    pub field: usize,
    pub name: String,
    pub tagline: String,
    pub persona: String,
    pub scenario: String,
    pub greeting: String,
}

impl CharForm {
    pub fn from_char(ch: &Character) -> Self {
        Self {
            field: 0,
            name: ch.name.clone(),
            tagline: ch.tagline.clone(),
            persona: ch.persona.clone(),
            scenario: ch.scenario.clone(),
            greeting: ch.greeting.clone(),
        }
    }

    pub fn current_mut(&mut self) -> &mut String {
        match self.field {
            0 => &mut self.name,
            1 => &mut self.tagline,
            2 => &mut self.persona,
            3 => &mut self.scenario,
            _ => &mut self.greeting,
        }
    }

    pub fn is_multiline_field(&self) -> bool {
        self.field >= 2
    }

    pub fn next_field(&mut self) {
        self.field = (self.field + 1) % 5;
    }

    pub fn prev_field(&mut self) {
        self.field = if self.field == 0 { 4 } else { self.field - 1 };
    }
}

#[derive(Debug, Clone, Default)]
pub struct PersonaForm {
    pub field: usize,
    pub name: String,
    pub pronouns: String,
    pub description: String,
}

impl PersonaForm {
    pub fn from_persona(p: &UserPersona) -> Self {
        Self {
            field: 0,
            name: p.name.clone(),
            pronouns: p.pronouns.clone(),
            description: p.description.clone(),
        }
    }

    pub fn current_mut(&mut self) -> &mut String {
        match self.field {
            0 => &mut self.name,
            1 => &mut self.pronouns,
            _ => &mut self.description,
        }
    }

    pub fn is_multiline_field(&self) -> bool {
        self.field == 2
    }

    pub fn next_field(&mut self) {
        self.field = (self.field + 1) % 3;
    }

    pub fn prev_field(&mut self) {
        self.field = if self.field == 0 { 2 } else { self.field - 1 };
    }
}


#[derive(Debug, Clone, Default)]
pub struct CloudForm {
    pub field: usize,
    pub enabled: bool,
    pub provider: CloudProvider,
    pub base_url: String,
    pub model: String,
    pub api_key: String,
}

impl CloudForm {
    pub fn from_config(cfg: &CloudConfig) -> Self {
        Self {
            field: 0,
            enabled: cfg.enabled,
            provider: cfg.provider,
            base_url: cfg.base_url.clone(),
            model: cfg.model.clone(),
            api_key: cfg.api_key.clone(),
        }
    }

    pub fn text_mut(&mut self) -> Option<&mut String> {
        match self.field {
            2 => Some(&mut self.base_url),
            3 => Some(&mut self.model),
            4 => Some(&mut self.api_key),
            _ => None,
        }
    }

    pub fn next_field(&mut self) {
        self.field = (self.field + 1) % 5;
    }

    pub fn prev_field(&mut self) {
        self.field = if self.field == 0 { 4 } else { self.field - 1 };
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedSession {
    pub character_name: String,
    #[serde(default)]
    pub group_names: Vec<String>,
    #[serde(default)]
    pub group_reply_mode: GroupReplyMode,
    pub user_name: String,
    #[serde(default)]
    pub scene_memory: Vec<String>,
    #[serde(default)]
    pub lorebook: Vec<LoreEntry>,
    pub transcript: Vec<DisplayEntry>,
    pub history: Vec<ChatMessage>,
}

pub struct App {
    pub screen: Screen,
    pub menu_idx: usize,
    pub home_idx: usize,
    pub cat_logo: CatLogo,
    pub logo_seed: u64,

    pub config: AppConfig,
    pub characters: Vec<Character>,
    pub active_char_idx: usize,
    pub personas: Vec<UserPersona>,
    pub active_persona_idx: usize,

    pub group_members: Vec<usize>,
    pub group_draft: Vec<usize>,
    pub group_reply_mode: GroupReplyMode,
    pub group_rotation: usize,
    pub pending_speakers: VecDeque<usize>,

    pub scan: ScanReport,
    pub active_model_idx: Option<usize>,

    pub transcript: Vec<DisplayEntry>,
    pub history: Vec<ChatMessage>,
    pub scene_memory: Vec<String>,
    pub lorebook: Vec<LoreEntry>,

    pub has_last_session: bool,
    pub last_session_label: Option<String>,

    pub input: String,
    pub cursor: usize,
    pub scroll_from_bottom: u16,

    pub modal: ActiveModal,
    pub modal_idx: usize,
    pub modal_scroll: u16,
    pub char_form: CharForm,
    pub persona_form: PersonaForm,
    pub cloud_form: CloudForm,
    pub custom_prompt_draft: String,
    pub editing_prompt_preset: MasterPromptPreset,

    pub is_generating: bool,
    pub stream_rx: Option<Receiver<StreamEvent>>,
    pub cancel_flag: Arc<AtomicBool>,
    pub streaming_buf: String,
    pub streaming_clean_buf: String,
    pub think_filter: StreamThinkFilter,
    pub forbidden_speakers: Vec<String>,
    pub stopped_impersonation: bool,
    /// Stashed swipe alternates when retrying the last assistant reply.
    pub pending_swipes: Vec<String>,

    pub is_pulling: bool,
    pub pull_model_name: String,
    pub pull_log: Vec<String>,
    pub pull_rx: Option<Receiver<PullEvent>>,
    pub pull_cancel: Arc<AtomicBool>,

    pub cloud_warning_shown: bool,

    pub tick: u64,
    pub last_active_tick: u64,
    pub just_replied_ticks: u64,
    pub should_quit: bool,
    pub status_toast: Option<(String, u64)>,
}

pub const MENU_ITEM_COUNT: usize = 12;
pub const CLOUD_WARNING: &str = "using online models will ruin the fun 😏";


pub const SLASH_COMMANDS: &[(&str, &str)] = &[
    ("/menu", "Back to main menu"),
    ("/home", "Back to character picker"),
    ("/group", "Open Group Chat builder (multi-persona)"),
    ("/next", "Have next character chime in (/next [name])"),
    ("/memory", "View or pin scene memory (/memory add <fact>)"),
    ("/pin", "Pin a fact so the bot never forgets it"),
    ("/lore", "Keyword lorebook (/lore add k1,k2 :: fact)"),
    ("/prompt", "Switch Master Prompt preset (or edit custom)"),
    ("/theme", "Change UI color theme"),
    ("/pet", "Change the watching corner pet"),
    ("/models", "Pick or switch installed local model"),
    ("/install", "Download an offline Ollama RP model inside neko-rp"),
    ("/cloud", "Configure optional Cloud API (OpenAI/Gemini/OpenRouter)"),
    ("/scan", "Rescan Ollama, llama.cpp, LM Studio, GGUF files"),
    ("/chars", "Switch, create, edit, or delete characters"),
    ("/char new", "Create a new character persona"),
    ("/persona", "Manage your permanent User-Persona"),
    ("/sys", "Inspect exact active Master + character prompt"),
    ("/params", "Show or tweak temp, min_p, repeat_penalty, reasoning"),
    ("/think", "Toggle thinking/reasoning mode (/think on|off)"),
    ("/retry", "Generate another take (keeps old take as swipe)"),
    ("/undo", "Remove the last turn"),
    ("/save", "Save session (/save [name])"),
    ("/load", "Load session (/load <name>)"),
    ("/new", "Start a brand-new chat session with this character"),
    ("/clear", "Clear chat, memory, and this character's autosave"),
    ("/help", "Show all commands & keybindings"),
    ("/quit", "Save & exit neko-rp"),
];

pub fn sanitize_session_name(raw: &str) -> String {
    let slug: String = raw
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = slug.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "session".to_string()
    } else {
        trimmed
    }
}

impl App {
    pub fn last_session_path() -> PathBuf {
        AppConfig::config_dir().join("last_session.json")
    }

    pub fn new() -> Self {
        let config = AppConfig::load();
        let characters = load_all_characters();
        let active_char_idx = characters
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(&config.last_character))
            .unwrap_or(0);

        let personas = load_personas(&config.user_name);
        let active_persona_idx = personas
            .iter()
            .position(|p| p.name.eq_ignore_ascii_case(&config.active_persona))
            .unwrap_or(0);

        let scan = scan_local_models(&config.extra_model_dirs, &config.custom_endpoints);
        let active_model_idx = if let Some(ref saved_id) = config.last_model_id {
            scan.models
                .iter()
                .position(|m| &m.id == saved_id)
                .or_else(|| if scan.models.is_empty() { None } else { Some(0) })
        } else if scan.models.is_empty() {
            None
        } else {
            Some(0)
        };

        let (has_last_session, last_session_label) = Self::peek_last_session();
        let seed = time_seed();
        let cat_logo = generate_random_cat_logo(seed);

        let default_group: Vec<usize> = if characters.len() >= 2 {
            vec![0, 1]
        } else {
            vec![0]
        };

        let custom_prompt_draft = config.custom_master_prompt.clone();
        let cloud_form = CloudForm::from_config(&config.cloud);

        let mut app = Self {
            screen: Screen::Menu,
            menu_idx: if has_last_session { 0 } else { 1 },
            home_idx: active_char_idx,
            cat_logo,
            logo_seed: seed,
            config,
            characters,
            active_char_idx,
            personas,
            active_persona_idx,
            group_members: Vec::new(),
            group_draft: default_group,
            group_reply_mode: GroupReplyMode::Smart,
            group_rotation: 0,
            pending_speakers: VecDeque::new(),
            scan,
            active_model_idx,
            transcript: Vec::new(),
            history: Vec::new(),
            scene_memory: Vec::new(),
            lorebook: Vec::new(),
            has_last_session,
            last_session_label,
            input: String::new(),
            cursor: 0,
            scroll_from_bottom: 0,
            modal: ActiveModal::None,
            modal_idx: 0,
            modal_scroll: 0,
            char_form: CharForm::default(),
            persona_form: PersonaForm::default(),
            cloud_form,
            custom_prompt_draft,
            editing_prompt_preset: MasterPromptPreset::Custom,
            is_generating: false,
            stream_rx: None,
            cancel_flag: Arc::new(AtomicBool::new(false)),
            streaming_buf: String::new(),
            streaming_clean_buf: String::new(),
            think_filter: StreamThinkFilter::default(),
            forbidden_speakers: Vec::new(),
            stopped_impersonation: false,
            pending_swipes: Vec::new(),
            is_pulling: false,
            pull_model_name: String::new(),
            pull_log: Vec::new(),
            pull_rx: None,
            pull_cancel: Arc::new(AtomicBool::new(false)),
            cloud_warning_shown: false,
            tick: 0,
            last_active_tick: 0,
            just_replied_ticks: 0,
            should_quit: false,
            status_toast: None,
        };

        app.seed_greeting();
        app
    }

    fn peek_last_session() -> (bool, Option<String>) {
        let path = Self::last_session_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(saved) = serde_json::from_str::<SavedSession>(&raw) {
                let label = if saved.group_names.len() >= 2 {
                    format!("Group: {}", saved.group_names.join(" · "))
                } else {
                    saved.character_name
                };
                return (true, Some(label));
            }
        }
        (false, None)
    }

    fn autosave_path_for_current(&self) -> PathBuf {
        let key = if self.is_group_chat() {
            let mut names = self.group_names();
            names.sort_by_key(|n| n.to_lowercase());
            format!("group-{}", sanitize_session_name(&names.join("-")))
        } else {
            self.active_char().filename_slug()
        };
        AppConfig::autosaves_dir().join(format!("{}.json", key))
    }

    fn load_autosave_for_current(&mut self) -> bool {
        let path = self.autosave_path_for_current();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(saved) = serde_json::from_str::<SavedSession>(&raw) {
                self.pending_speakers.clear();
                self.pending_swipes.clear();
                self.group_reply_mode = saved.group_reply_mode;
                self.scene_memory = saved.scene_memory;
                self.lorebook = saved.lorebook;
                self.transcript = saved.transcript;
                self.history = saved.history;
                return true;
            }
        }
        false
    }

    pub fn is_group_chat(&self) -> bool {
        self.group_members.len() >= 2
    }

    pub fn group_names(&self) -> Vec<String> {
        self.group_members
            .iter()
            .filter_map(|&i| self.characters.get(i).map(|c| c.name.clone()))
            .collect()
    }

    pub fn reroll_logo(&mut self) {
        self.logo_seed = self.logo_seed.wrapping_add(7919).wrapping_mul(2654435761);
        self.cat_logo = generate_random_cat_logo(self.logo_seed);
    }

    pub fn active_char(&self) -> &Character {
        let idx = self.active_char_idx.min(self.characters.len().saturating_sub(1));
        &self.characters[idx]
    }

    pub fn active_persona(&self) -> &UserPersona {
        let idx = self.active_persona_idx.min(self.personas.len().saturating_sub(1));
        &self.personas[idx]
    }

    pub fn active_model(&self) -> Option<&LocalModel> {
        self.active_model_idx.and_then(|i| self.scan.models.get(i))
    }

    pub fn active_model_resolved(&self) -> Option<(LocalModel, Option<String>)> {
        if self.config.cloud.enabled {
            let model = LocalModel {
                id: format!("cloud:{}:{}", self.config.cloud.provider.label().to_lowercase(), self.config.cloud.resolved_model()),
                name: self.config.cloud.resolved_model(),
                backend: BackendKind::Cloud,
                endpoint: self.config.cloud.resolved_base_url(),
                size_display: "cloud".to_string(),
                detail: self.config.cloud.provider.label().to_string(),
            };
            let key = self.config.cloud.resolved_api_key();
            return Some((model, key));
        }
        self.active_model().cloned().map(|m| (m, None))
    }

    pub fn active_model_display(&self) -> String {
        if self.config.cloud.enabled {
            format!("{} ({} · Cloud)", self.config.cloud.resolved_model(), self.config.cloud.provider.label())
        } else if let Some(m) = self.active_model() {
            format!("{} ({})", m.name, m.backend.label())
        } else {
            "none detected".to_string()
        }
    }

    pub fn has_active_model(&self) -> bool {
        self.config.cloud.enabled || self.active_model().is_some()
    }

    pub fn cat_mood(&self) -> CatMood {
        CatMood::from_input(
            self.input.chars().count(),
            self.cursor,
            self.is_generating,
            self.tick,
            self.last_active_tick,
            self.just_replied_ticks,
        )
    }

    pub fn cancel_generation(&mut self) {
        if self.is_generating {
            self.cancel_flag.store(true, Ordering::Relaxed);
            self.pending_speakers.clear();
            self.set_toast("Stopping generation...");
        }
    }

    pub fn triggered_lore_entries(&self) -> Vec<String> {
        if self.lorebook.is_empty() {
            return Vec::new();
        }
        let mut recent = String::new();
        for m in self.history.iter().rev().take(6) {
            recent.push_str(&m.content.to_lowercase());
            recent.push('\n');
        }
        if !self.input.is_empty() {
            recent.push_str(&self.input.to_lowercase());
        }
        self.lorebook
            .iter()
            .filter(|e| e.matches_text(&recent))
            .map(|e| e.content.clone())
            .collect()
    }

    pub fn open_group_builder(&mut self) {
        if self.group_members.len() >= 2 {
            self.group_draft = self.group_members.clone();
        } else if self.group_draft.is_empty() && self.characters.len() >= 2 {
            self.group_draft = vec![0, 1];
        }
        self.modal_idx = 0;
        self.modal = ActiveModal::GroupBuilder;
    }

    pub fn toggle_group_draft(&mut self, char_idx: usize) {
        if let Some(pos) = self.group_draft.iter().position(|&x| x == char_idx) {
            self.group_draft.remove(pos);
        } else if char_idx < self.characters.len() {
            self.group_draft.push(char_idx);
        }
    }

    pub fn start_group_chat_from_draft(&mut self) {
        if self.group_draft.len() < 2 {
            self.set_toast("Pick at least 2 characters for a group chat.");
            return;
        }
        if !self.transcript.is_empty() {
            self.save_last_session();
        }
        self.group_members = self.group_draft.clone();
        self.active_char_idx = self.group_members[0];
        self.group_rotation = 0;
        self.pending_speakers.clear();
        self.pending_swipes.clear();
        let resumed = self.load_autosave_for_current();
        if !resumed {
            self.scene_memory.clear();
            self.lorebook.clear();
            self.seed_greeting();
        }
        self.modal = ActiveModal::None;
        self.screen = Screen::Chat;
        self.scroll_from_bottom = 0;
        let names = self.group_names().join(" · ");
        self.set_toast(if resumed {
            format!("Resumed group: {}", names)
        } else {
            format!("Group chat started: {}", names)
        });
        self.save_last_session();
    }

    pub fn continue_last_session(&mut self) {
        let path = Self::last_session_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(saved) = serde_json::from_str::<SavedSession>(&raw) {
                self.apply_saved_session(saved);
                self.screen = Screen::Chat;
                self.scroll_from_bottom = 0;
                self.set_toast("Resumed last session.");
                return;
            }
        }
        self.group_members.clear();
        self.screen = Screen::Chat;
        self.set_toast("No saved session yet — starting fresh chat.");
    }

    fn apply_saved_session(&mut self, saved: SavedSession) {
        self.pending_speakers.clear();
        self.pending_swipes.clear();
        if saved.group_names.len() >= 2 {
            let idxs: Vec<usize> = saved
                .group_names
                .iter()
                .filter_map(|name| {
                    self.characters
                        .iter()
                        .position(|c| c.name.eq_ignore_ascii_case(name))
                })
                .collect();
            if idxs.len() >= 2 {
                self.group_members = idxs;
                self.active_char_idx = self.group_members[0];
            } else {
                self.group_members.clear();
            }
        } else {
            self.group_members.clear();
            if let Some(idx) = self
                .characters
                .iter()
                .position(|c| c.name.eq_ignore_ascii_case(&saved.character_name))
            {
                self.active_char_idx = idx;
            }
        }
        self.group_reply_mode = saved.group_reply_mode;
        self.scene_memory = saved.scene_memory;
        self.lorebook = saved.lorebook;
        self.transcript = saved.transcript;
        self.history = saved.history;
    }

    pub fn enter_chat_with(&mut self, idx: usize) {
        if idx < self.characters.len() {
            if !self.transcript.is_empty() {
                self.save_last_session();
            }
            self.group_members.clear();
            self.pending_speakers.clear();
            self.select_character(idx);
            self.screen = Screen::Chat;
            self.scroll_from_bottom = 0;
        }
    }

    pub fn start_new_chat_with(&mut self, idx: usize) {
        if idx < self.characters.len() {
            if !self.transcript.is_empty() {
                self.save_last_session();
            }
            self.group_members.clear();
            self.pending_speakers.clear();
            self.active_char_idx = idx;
            self.home_idx = idx;
            self.config.last_character = self.characters[idx].name.clone();
            let _ = self.config.save();
            self.scene_memory.clear();
            self.lorebook.clear();
            self.seed_greeting();
            self.save_last_session();
            self.screen = Screen::Chat;
            self.scroll_from_bottom = 0;
            self.set_toast(format!("Started new chat with {}", self.characters[idx].name));
        }
    }

    pub fn seed_greeting(&mut self) {
        self.transcript.clear();
        self.history.clear();
        self.pending_speakers.clear();
        self.pending_swipes.clear();
        let user_name = self.active_persona().name.clone();

        if self.is_group_chat() {
            let names = self.group_names().join(", ");
            self.transcript.push(DisplayEntry::new(
                DisplayKind::Notice,
                format!(
                    "Group scene ready ({}) — one local model switches personas per turn. Use @Name to address someone, /next to nudge another speaker, or /pin to lock a fact into memory.",
                    names
                ),
            ));
            for &idx in &self.group_members.clone() {
                if let Some(ch) = self.characters.get(idx).cloned() {
                    if !ch.greeting.trim().is_empty() {
                        let resolved = ch.resolve_text(&ch.greeting, &user_name);
                        let formatted = ensure_speaker_prefix(&resolved, &ch.name);
                        self.transcript.push(DisplayEntry::new(
                            DisplayKind::Character(ch.name.clone()),
                            formatted.clone(),
                        ));
                        self.history.push(ChatMessage {
                            role: Role::Assistant,
                            content: formatted,
                        });
                    }
                }
            }
        } else {
            let ch = self.active_char().clone();
            if !ch.greeting.trim().is_empty() {
                let resolved = ch.resolve_text(&ch.greeting, &user_name);
                let formatted = ensure_speaker_prefix(&resolved, &ch.name);
                self.transcript.push(DisplayEntry::new(
                    DisplayKind::Character(ch.name.clone()),
                    formatted.clone(),
                ));
                self.history.push(ChatMessage {
                    role: Role::Assistant,
                    content: formatted,
                });
            }
        }

        if self.scan.models.is_empty() {
            self.transcript.push(DisplayEntry::new(
                DisplayKind::Notice,
                "No local model detected yet. Run /install to pull one in-app, /cloud for an API key, or /scan after starting Ollama / llama-server.".to_string(),
            ));
        }
    }

    pub fn set_toast(&mut self, msg: impl Into<String>) {
        self.status_toast = Some((msg.into(), self.tick + 55));
    }

    pub fn on_tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        if self.just_replied_ticks > 0 {
            self.just_replied_ticks -= 1;
        }
        if let Some((_, expires)) = &self.status_toast {
            if self.tick >= *expires {
                self.status_toast = None;
            }
        }
        self.poll_stream();
        self.poll_pull();
    }

    pub fn streaming_preview(&self) -> String {
        let name = self.active_char().name.clone();
        ensure_speaker_prefix(&self.streaming_clean_buf, &name)
    }

    pub fn open_cloud_setup(&mut self) {
        self.cloud_form = CloudForm::from_config(&self.config.cloud);
        self.modal = ActiveModal::CloudSetup;
    }

    pub fn save_cloud_setup(&mut self) {
        self.config.cloud.enabled = self.cloud_form.enabled;
        self.config.cloud.provider = self.cloud_form.provider;
        self.config.cloud.base_url = self.cloud_form.base_url.trim().to_string();
        self.config.cloud.model = self.cloud_form.model.trim().to_string();
        self.config.cloud.api_key = self.cloud_form.api_key.trim().to_string();
        let _ = self.config.save();
        self.modal = ActiveModal::None;
        if self.config.cloud.enabled {
            self.cloud_warning_shown = false;
            self.set_toast(format!("Cloud API ON — {}", CLOUD_WARNING));
        } else {
            self.set_toast("Cloud API OFF — back to local offline models.");
        }
    }

    pub fn open_model_installer(&mut self) {
        self.modal_idx = 0;
        self.modal = ActiveModal::ModelInstaller;
    }

    pub fn start_model_pull(&mut self, idx: usize) {
        if self.is_pulling {
            self.set_toast("Already downloading a model (Esc to cancel).");
            return;
        }
        if !self.scan.ollama_installed {
            self.set_toast("Install Ollama first using the command shown below.");
            return;
        }
        let Some(entry) = INSTALLABLE_OLLAMA_MODELS.get(idx) else {
            return;
        };
        let model_id = entry.id.to_string();
        self.pull_model_name = model_id.clone();
        self.pull_log.clear();
        self.pull_log.push(format!("Running: ollama pull {}", model_id));
        let cancel = Arc::new(AtomicBool::new(false));
        self.pull_cancel = cancel.clone();
        let (tx, rx) = mpsc::channel();
        self.pull_rx = Some(rx);
        self.is_pulling = true;
        self.set_toast(format!("Pulling {}...", model_id));
        thread::spawn(move || {
            run_ollama_pull(model_id, cancel, tx);
        });
    }

    pub fn cancel_model_pull(&mut self) {
        if self.is_pulling {
            self.pull_cancel.store(true, Ordering::Relaxed);
            self.pull_log.push("Cancelling download...".to_string());
        }
    }

    fn poll_pull(&mut self) {
        let rx = match &self.pull_rx {
            Some(r) => r,
            None => return,
        };
        let mut done = false;
        let mut cancelled = false;
        let mut err_msg = None;

        while let Ok(evt) = rx.try_recv() {
            match evt {
                PullEvent::Line(line) => {
                    if let Some(last) = self.pull_log.last_mut() {
                        if (last.contains("pulling ") && line.contains("pulling "))
                            || (last.contains('%') && line.contains('%'))
                        {
                            *last = line;
                            continue;
                        }
                    }
                    self.pull_log.push(line);
                    if self.pull_log.len() > 14 {
                        self.pull_log.remove(0);
                    }
                }
                PullEvent::Done => {
                    done = true;
                    break;
                }
                PullEvent::Cancelled => {
                    cancelled = true;
                    done = true;
                    break;
                }
                PullEvent::Error(e) => {
                    err_msg = Some(e);
                    done = true;
                    break;
                }
            }
        }

        if done {
            self.pull_rx = None;
            self.is_pulling = false;
            if cancelled {
                self.pull_log.push("Download cancelled.".to_string());
                self.set_toast("Model download cancelled.");
            } else if let Some(err) = err_msg {
                self.pull_log.push(format!("Error: {}", err));
                self.set_toast(format!("Pull failed: {}", err));
            } else {
                let pulled = self.pull_model_name.clone();
                self.pull_log.push(format!("Finished installing {}!", pulled));
                self.rescan_models();
                if let Some(pos) = self
                    .scan
                    .models
                    .iter()
                    .position(|m| m.backend == BackendKind::Ollama && m.name.starts_with(&pulled))
                {
                    self.select_model(pos);
                }
                self.set_toast(format!("Installed & selected {}!", pulled));
            }
        }
    }

    fn push_assistant_entry(&mut self, name: String, formatted: String) {
        let mut entry = DisplayEntry::new(DisplayKind::Character(name), formatted.clone());
        if !self.pending_swipes.is_empty() {
            let mut swipes = std::mem::take(&mut self.pending_swipes);
            swipes.push(formatted.clone());
            entry.active_swipe = swipes.len() - 1;
            entry.swipes = swipes;
        }
        self.transcript.push(entry);
        self.history.push(ChatMessage {
            role: Role::Assistant,
            content: formatted,
        });
    }

    pub fn swipe_last_reply(&mut self, delta: isize) {
        if self.is_generating {
            return;
        }
        let Some(last_entry) = self.transcript.last_mut() else {
            return;
        };
        if !matches!(last_entry.kind, DisplayKind::Character(_)) || last_entry.swipes.len() < 2 {
            return;
        }
        let len = last_entry.swipes.len() as isize;
        let next = ((last_entry.active_swipe as isize + delta).rem_euclid(len)) as usize;
        last_entry.active_swipe = next;
        let chosen = last_entry.swipes[next].clone();
        last_entry.text = chosen.clone();
        if let Some(last_hist) = self.history.last_mut() {
            if last_hist.role == Role::Assistant {
                last_hist.content = chosen;
            }
        }
        self.save_last_session();
        self.set_toast(format!("Swipe {}/{}", next + 1, len));
    }

    fn poll_stream(&mut self) {
        let rx = match &self.stream_rx {
            Some(r) => r,
            None => return,
        };

        let mut finished = false;
        let mut cancelled = false;
        let mut err_msg = None;

        while let Ok(evt) = rx.try_recv() {
            match evt {
                StreamEvent::Token(chunk) => {
                    let clean = self.think_filter.push_chunk(&chunk, self.config.params.reasoning_off);
                    if !clean.is_empty() {
                        self.streaming_clean_buf.push_str(&clean);
                        if let Some(cut) = find_impersonation_cut(&self.streaming_clean_buf, &self.forbidden_speakers) {
                            self.streaming_clean_buf.truncate(cut);
                            self.stopped_impersonation = true;
                            self.cancel_flag.store(true, Ordering::Relaxed);
                            finished = true;
                            break;
                        }
                    }
                    self.streaming_buf.push_str(&chunk);
                    self.last_active_tick = self.tick;
                    self.scroll_from_bottom = 0;
                }
                StreamEvent::Done => {
                    finished = true;
                    break;
                }
                StreamEvent::Cancelled => {
                    cancelled = true;
                    finished = true;
                    break;
                }
                StreamEvent::Error(e) => {
                    err_msg = Some(e);
                    finished = true;
                    break;
                }
            }
        }

        if finished {
            self.stream_rx = None;
            self.is_generating = false;
            let tail = self.think_filter.flush();
            if !tail.is_empty() {
                self.streaming_clean_buf.push_str(&tail);
            }
            self.streaming_buf.clear();
            let raw_clean = std::mem::take(&mut self.streaming_clean_buf);
            let cleaned = truncate_impersonation(&raw_clean, &self.forbidden_speakers);
            let auto_cut = self.stopped_impersonation;
            self.stopped_impersonation = false;

            if auto_cut {
                if !cleaned.trim().is_empty() {
                    let name = self.active_char().name.clone();
                    let formatted = ensure_speaker_prefix(&cleaned, &name);
                    self.push_assistant_entry(name, formatted);
                    self.just_replied_ticks = 30;
                } else {
                    self.pending_swipes.clear();
                }
                self.save_last_session();
            } else if cancelled {
                self.pending_speakers.clear();
                if !cleaned.trim().is_empty() {
                    let name = self.active_char().name.clone();
                    let formatted = ensure_speaker_prefix(&cleaned, &name);
                    self.push_assistant_entry(name, formatted);
                } else {
                    self.pending_swipes.clear();
                }
                self.save_last_session();
                self.set_toast("Generation stopped.");
            } else if let Some(err) = err_msg {
                self.pending_speakers.clear();
                if !cleaned.trim().is_empty() {
                    let name = self.active_char().name.clone();
                    let formatted = ensure_speaker_prefix(&cleaned, &name);
                    self.push_assistant_entry(name, formatted);
                } else {
                    self.pending_swipes.clear();
                }
                self.transcript.push(DisplayEntry::new(DisplayKind::Error, err));
                self.save_last_session();
            } else if !cleaned.trim().is_empty() {
                let name = self.active_char().name.clone();
                let formatted = ensure_speaker_prefix(&cleaned, &name);
                self.push_assistant_entry(name, formatted);
                self.just_replied_ticks = 30;
                self.save_last_session();

                if let Some(next_idx) = self.pending_speakers.pop_front() {
                    if next_idx < self.characters.len() {
                        if let Some((model, api_key)) = self.active_model_resolved() {
                            self.active_char_idx = next_idx;
                            self.start_generation(model, api_key);
                        }
                    }
                }
            } else {
                self.pending_swipes.clear();
            }
            self.scroll_from_bottom = 0;
        }
    }

    fn cursor_byte_idx(&self) -> usize {
        self.input
            .char_indices()
            .nth(self.cursor)
            .map(|(i, _)| i)
            .unwrap_or(self.input.len())
    }

    pub fn insert_char(&mut self, c: char) {
        let byte_idx = self.cursor_byte_idx();
        self.input.insert(byte_idx, c);
        self.cursor += 1;
        self.last_active_tick = self.tick;
    }

    pub fn insert_str(&mut self, raw: &str) {
        let text = normalize_pasted_text(raw, true);
        if text.is_empty() {
            return;
        }
        let byte_idx = self.cursor_byte_idx();
        self.input.insert_str(byte_idx, &text);
        self.cursor += text.chars().count();
        self.last_active_tick = self.tick;
        let line_count = text.lines().count();
        if line_count > 1 {
            self.set_toast(format!("Pasted {} lines (Enter to send).", line_count));
        }
    }

    pub fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        let target = self.cursor - 1;
        if let Some((byte_idx, _)) = self.input.char_indices().nth(target) {
            self.input.remove(byte_idx);
            self.cursor -= 1;
            self.last_active_tick = self.tick;
        }
    }

    pub fn delete_at_cursor(&mut self) {
        let byte_idx = self.cursor_byte_idx();
        if byte_idx < self.input.len() {
            self.input.remove(byte_idx);
            self.last_active_tick = self.tick;
        }
    }

    pub fn kill_to_start(&mut self) {
        let byte_idx = self.cursor_byte_idx();
        if byte_idx > 0 {
            self.input.drain(..byte_idx);
            self.cursor = 0;
            self.last_active_tick = self.tick;
        }
    }

    pub fn delete_word_back(&mut self) {
        if self.cursor == 0 {
            return;
        }
        let end = self.cursor_byte_idx();
        let before = &self.input[..end];
        let trimmed = before.trim_end_matches(|c: char| c.is_whitespace());
        let new_end = trimmed
            .rfind(|c: char| c.is_whitespace())
            .map(|i| i + trimmed[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1))
            .unwrap_or(0);
        let removed_chars = self.input[new_end..end].chars().count();
        self.input.drain(new_end..end);
        self.cursor = self.cursor.saturating_sub(removed_chars);
        self.last_active_tick = self.tick;
    }

    pub fn move_cursor_left(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.last_active_tick = self.tick;
        }
    }

    pub fn move_cursor_right(&mut self) {
        let len = self.input.chars().count();
        if self.cursor < len {
            self.cursor += 1;
            self.last_active_tick = self.tick;
        }
    }

    pub fn submit_input(&mut self) {
        let text = self.input.trim().to_string();
        self.input.clear();
        self.cursor = 0;
        self.last_active_tick = self.tick;
        if text.is_empty() {
            return;
        }
        if text.starts_with('/') && !text.contains('\n') {
            self.handle_slash_command(&text);
            return;
        }
        if self.is_generating {
            self.set_toast("Wait or press Esc to stop the current reply.");
            return;
        }
        self.send_user_turn(text);
    }

    pub fn pick_group_speakers(&mut self, user_text: &str) -> Vec<usize> {
        if !self.is_group_chat() {
            return vec![self.active_char_idx];
        }
        let lower = user_text.to_lowercase();

        let mut mentioned = Vec::new();
        for &idx in &self.group_members {
            if let Some(ch) = self.characters.get(idx) {
                let name_lc = ch.name.to_lowercase();
                if lower.contains(&format!("@{}", name_lc)) || lower.contains(&name_lc) {
                    if !mentioned.contains(&idx) {
                        mentioned.push(idx);
                    }
                }
            }
        }

        if let Some(&first) = mentioned.first() {
            if let Some(ch) = self.characters.get(first) {
                let name_lc = ch.name.to_lowercase();
                if lower.contains(&format!("@{}!", name_lc)) {
                    return vec![first];
                }
            }
        }

        match self.group_reply_mode {
            GroupReplyMode::One => {
                if let Some(&first) = mentioned.first() {
                    vec![first]
                } else {
                    let pick = self.group_members[self.group_rotation % self.group_members.len()];
                    self.group_rotation = self.group_rotation.wrapping_add(1);
                    vec![pick]
                }
            }
            GroupReplyMode::All => {
                let mut order = mentioned;
                for &idx in &self.group_members {
                    if !order.contains(&idx) {
                        order.push(idx);
                    }
                }
                order
            }
            GroupReplyMode::Smart => {
                let mut order = mentioned;
                let target = self.group_members.len().min(2);
                let mut safety = 0;
                while order.len() < target && safety < self.group_members.len() {
                    let candidate =
                        self.group_members[self.group_rotation % self.group_members.len()];
                    self.group_rotation = self.group_rotation.wrapping_add(1);
                    if !order.contains(&candidate) {
                        order.push(candidate);
                    }
                    safety += 1;
                }
                order
            }
        }
    }

    pub fn send_user_turn(&mut self, text: String) {
        let (model, api_key) = match self.active_model_resolved() {
            Some(pair) => pair,
            None => {
                self.transcript.push(DisplayEntry::new(
                    DisplayKind::Error,
                    "No model selected. Run /install to pull an offline model, /cloud for an API key, or /scan.".to_string(),
                ));
                return;
            }
        };
        if model.backend == BackendKind::Cloud && !self.cloud_warning_shown {
            self.cloud_warning_shown = true;
            self.set_toast(CLOUD_WARNING);
        }

        self.pending_swipes.clear();
        let user_prefix = format!("{}: {}", self.active_persona().name, text);
        self.transcript.push(DisplayEntry::new(DisplayKind::User, text.clone()));
        self.history.push(ChatMessage {
            role: Role::User,
            content: if self.is_group_chat() {
                user_prefix
            } else {
                text.clone()
            },
        });
        self.scroll_from_bottom = 0;
        self.save_last_session();

        let speakers = self.pick_group_speakers(&text);
        self.pending_speakers.clear();
        if let Some((&first, rest)) = speakers.split_first() {
            self.active_char_idx = first;
            for &idx in rest {
                self.pending_speakers.push_back(idx);
            }
            self.start_generation(model, api_key);
        }
    }

    fn current_system_prompt(&self) -> String {
        let custom = self.config.effective_prompt_override(self.config.prompt_preset);
        let active_preset = if !custom.trim().is_empty() {
            MasterPromptPreset::Custom
        } else {
            self.config.prompt_preset
        };
        let lore = self.triggered_lore_entries();
        if self.is_group_chat() {
            let speaker = self.active_char();
            let others: Vec<&Character> = self
                .group_members
                .iter()
                .filter(|&&i| i != self.active_char_idx)
                .filter_map(|&i| self.characters.get(i))
                .collect();
            speaker.build_group_system_prompt(
                &others,
                self.active_persona(),
                active_preset,
                custom,
                &self.scene_memory,
                &lore,
            )
        } else {
            self.active_char().build_system_prompt(
                self.active_persona(),
                active_preset,
                custom,
                &self.scene_memory,
                &lore,
            )
        }
    }

    fn start_generation(&mut self, model: LocalModel, api_key: Option<String>) {
        let sys_prompt = self.current_system_prompt();
        let mut messages = Vec::with_capacity(self.history.len() + 1);
        messages.push(ChatMessage {
            role: Role::System,
            content: sys_prompt,
        });
        messages.extend(self.history.clone());

        let other_chars: Vec<String> = if self.is_group_chat() {
            self.group_members
                .iter()
                .filter(|&&i| i != self.active_char_idx)
                .filter_map(|&i| self.characters.get(i).map(|c| c.name.clone()))
                .collect()
        } else {
            Vec::new()
        };
        let forbidden = build_forbidden_speakers(&self.active_persona().name, &other_chars);
        let stop_seqs = build_stop_sequences(&forbidden);
        self.forbidden_speakers = forbidden;
        self.stopped_impersonation = false;

        let params = self.config.params.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel_flag = cancel.clone();

        let (tx, rx) = mpsc::channel();
        self.stream_rx = Some(rx);
        self.streaming_buf.clear();
        self.streaming_clean_buf.clear();
        self.think_filter.reset();
        self.is_generating = true;

        thread::spawn(move || {
            send_chat_stream(&model, &messages, &params, api_key.as_deref(), &stop_seqs, cancel, tx);
        });
    }

    pub fn handle_slash_command(&mut self, raw: &str) {
        let mut parts = raw.splitn(2, char::is_whitespace);
        let cmd = parts.next().unwrap_or("").to_lowercase();
        let arg = parts.next().unwrap_or("").trim();

        match cmd.as_str() {
            "/quit" | "/exit" | "/q" => {
                self.save_last_session();
                self.should_quit = true;
            }
            "/menu" => {
                self.save_last_session();
                self.screen = Screen::Menu;
            }
            "/home" | "/back" => {
                self.save_last_session();
                self.home_idx = self.active_char_idx;
                self.screen = Screen::Home;
            }
            "/group" => self.open_group_builder(),
            "/next" => {
                if self.is_generating {
                    return;
                }
                let (model, api_key) = match self.active_model_resolved() {
                    Some(pair) => pair,
                    None => {
                        self.set_toast("No model selected.");
                        return;
                    }
                };
                if !arg.is_empty() {
                    if let Some(idx) = self
                        .characters
                        .iter()
                        .position(|c| c.name.eq_ignore_ascii_case(arg))
                    {
                        if !self.group_members.contains(&idx) && self.is_group_chat() {
                            self.group_members.push(idx);
                        }
                        self.active_char_idx = idx;
                    } else {
                        self.set_toast(format!("Character '{}' not found.", arg));
                        return;
                    }
                } else if self.is_group_chat() {
                    let pick = self.group_members[self.group_rotation % self.group_members.len()];
                    self.group_rotation = self.group_rotation.wrapping_add(1);
                    self.active_char_idx = pick;
                }
                self.pending_swipes.clear();
                self.start_generation(model, api_key);
            }
            "/memory" | "/mem" | "/pin" | "/note" => self.handle_memory_command(&cmd, arg),
            "/lore" | "/lorebook" => self.handle_lore_command(arg),
            "/help" => {
                self.modal_scroll = 0;
                self.modal = ActiveModal::Help;
            }
            "/models" | "/model" => {
                self.modal_idx = self.active_model_idx.unwrap_or(0);
                self.modal = ActiveModal::Models;
            }
            "/install" | "/pull" => self.open_model_installer(),
            "/cloud" | "/api" => self.open_cloud_setup(),
            "/scan" => self.rescan_models(),
            "/chars" => {
                self.modal_idx = self.active_char_idx;
                self.modal = ActiveModal::Characters;
            }
            "/persona" | "/personas" | "/user" => {
                if arg.is_empty() {
                    self.modal_idx = self.active_persona_idx;
                    self.modal = ActiveModal::Personas;
                } else {
                    self.quick_set_user_name(arg);
                }
            }
            "/pet" | "/pets" => {
                self.modal_idx = PetKind::ALL
                    .iter()
                    .position(|p| *p == self.config.pet)
                    .unwrap_or(0);
                self.modal = ActiveModal::PetPicker;
            }
            "/theme" | "/themes" => {
                self.modal_idx = ThemeKind::ALL
                    .iter()
                    .position(|t| *t == self.config.theme)
                    .unwrap_or(0);
                self.modal = ActiveModal::ThemePicker;
            }
            "/prompt" | "/master" => {
                self.modal_idx = MasterPromptPreset::ALL
                    .iter()
                    .position(|p| *p == self.config.prompt_preset)
                    .unwrap_or(0);
                self.modal = ActiveModal::PromptPicker;
            }
            "/char" => {
                let mut sub = arg.splitn(2, char::is_whitespace);
                let action = sub.next().unwrap_or("").to_lowercase();
                let rest = sub.next().unwrap_or("").trim();
                match action.as_str() {
                    "new" => {
                        self.char_form = CharForm::default();
                        self.modal = ActiveModal::CharForm { editing_idx: None };
                    }
                    "edit" => {
                        self.char_form = CharForm::from_char(self.active_char());
                        self.modal = ActiveModal::CharForm {
                            editing_idx: Some(self.active_char_idx),
                        };
                    }
                    "use" | "switch" => {
                        if let Some(idx) = self
                            .characters
                            .iter()
                            .position(|c| c.name.eq_ignore_ascii_case(rest))
                        {
                            self.save_last_session();
                            self.group_members.clear();
                            self.select_character(idx);
                        } else {
                            self.set_toast(format!("Character '{}' not found.", rest));
                        }
                    }
                    "rm" | "delete" => {
                        if let Some(idx) = self
                            .characters
                            .iter()
                            .position(|c| c.name.eq_ignore_ascii_case(rest))
                        {
                            self.delete_character_at(idx);
                        } else {
                            self.set_toast(format!("Character '{}' not found.", rest));
                        }
                    }
                    _ => {
                        self.modal_idx = self.active_char_idx;
                        self.modal = ActiveModal::Characters;
                    }
                }
            }
            "/sys" | "/system" => {
                self.modal_scroll = 0;
                self.modal = ActiveModal::SystemPrompt;
            }
            "/params" => self.handle_params(arg),
            "/think" => {
                match arg.trim().to_lowercase().as_str() {
                    "on" | "1" | "true" | "yes" => self.config.params.reasoning_off = false,
                    "off" | "0" | "false" | "no" => self.config.params.reasoning_off = true,
                    "" | "toggle" => self.config.params.reasoning_off = !self.config.params.reasoning_off,
                    _ => {
                        self.set_toast("Usage: /think [on|off]");
                        return;
                    }
                }
                let _ = self.config.save();
                let state = if self.config.params.reasoning_off { "OFF" } else { "ON" };
                self.set_toast(format!("Thinking (reasoning): {}", state));
            }
            "/new" => {
                if self.is_generating {
                    self.set_toast("Stop generation first (Esc).");
                    return;
                }
                if self.is_group_chat() {
                    self.scene_memory.clear();
                    self.lorebook.clear();
                    self.seed_greeting();
                    self.save_last_session();
                    self.scroll_from_bottom = 0;
                    self.set_toast("Started new group chat.");
                } else {
                    self.start_new_chat_with(self.active_char_idx);
                }
            }
            "/clear" => {
                self.scene_memory.clear();
                self.lorebook.clear();
                self.seed_greeting();
                self.save_last_session();
                self.set_toast("Conversation, memory, and lore cleared.");
            }
            "/undo" => {
                if self.is_generating {
                    self.set_toast("Cannot undo while generating.");
                    return;
                }
                self.pending_speakers.clear();
                self.pending_swipes.clear();
                if self.history.pop().is_some() {
                    self.transcript.pop();
                    self.save_last_session();
                    self.set_toast("Removed last message.");
                }
            }
            "/retry" => {
                if self.is_generating {
                    return;
                }
                self.pending_swipes.clear();
                if matches!(self.history.last().map(|m| &m.role), Some(Role::Assistant)) {
                    self.history.pop();
                    if let Some(prev) = self.transcript.pop() {
                        if !prev.swipes.is_empty() {
                            self.pending_swipes = prev.swipes;
                        } else if !prev.text.trim().is_empty() {
                            self.pending_swipes = vec![prev.text];
                        }
                    }
                }
                if let Some((model, api_key)) = self.active_model_resolved() {
                    self.start_generation(model, api_key);
                } else {
                    self.pending_swipes.clear();
                    self.set_toast("No model selected.");
                }
            }
            "/save" => {
                let name = if arg.is_empty() {
                    if self.is_group_chat() {
                        "group-scene".to_string()
                    } else {
                        self.active_char().filename_slug()
                    }
                } else {
                    arg.to_string()
                };
                self.save_session(&name);
            }
            "/load" => {
                if arg.is_empty() {
                    self.transcript.push(DisplayEntry::new(
                        DisplayKind::Notice,
                        "Usage: /load <session-name>".to_string(),
                    ));
                } else {
                    self.load_session(arg);
                }
            }
            _ => {
                self.transcript.push(DisplayEntry::new(
                    DisplayKind::Notice,
                    format!("Unknown command '{}'. Type /help to see commands.", cmd),
                ));
            }
        }
    }

    fn handle_memory_command(&mut self, cmd: &str, arg: &str) {
        if (cmd == "/pin" || cmd == "/note") && !arg.is_empty() {
            self.scene_memory.push(arg.to_string());
            self.save_last_session();
            self.set_toast(format!("Pinned to memory ({} total).", self.scene_memory.len()));
            return;
        }
        if arg.is_empty() {
            self.modal_idx = 0;
            self.modal = ActiveModal::Memory;
            return;
        }
        let mut sub = arg.splitn(2, char::is_whitespace);
        let action = sub.next().unwrap_or("").to_lowercase();
        let rest = sub.next().unwrap_or("").trim();
        match action.as_str() {
            "add" | "pin" => {
                if rest.is_empty() {
                    self.set_toast("Usage: /memory add <fact to remember>");
                } else {
                    self.scene_memory.push(rest.to_string());
                    self.save_last_session();
                    self.set_toast(format!("Pinned to memory ({} total).", self.scene_memory.len()));
                }
            }
            "rm" | "del" | "delete" | "remove" => {
                if let Ok(num) = rest.parse::<usize>() {
                    if num >= 1 && num <= self.scene_memory.len() {
                        self.scene_memory.remove(num - 1);
                        self.save_last_session();
                        self.set_toast(format!("Removed memory #{}.", num));
                        return;
                    }
                }
                self.set_toast("Usage: /memory rm <number>");
            }
            "clear" => {
                self.scene_memory.clear();
                self.save_last_session();
                self.set_toast("Cleared scene memory.");
            }
            _ => {
                self.scene_memory.push(arg.to_string());
                self.save_last_session();
                self.set_toast(format!("Pinned to memory ({} total).", self.scene_memory.len()));
            }
        }
    }

    fn handle_lore_command(&mut self, arg: &str) {
        if arg.is_empty() {
            self.modal_idx = 0;
            self.modal = ActiveModal::Lorebook;
            return;
        }
        let mut sub = arg.splitn(2, char::is_whitespace);
        let action = sub.next().unwrap_or("").to_lowercase();
        let rest = sub.next().unwrap_or("").trim();
        match action.as_str() {
            "add" => {
                if let Some((keys_raw, content_raw)) = rest.split_once("::") {
                    let keywords: Vec<String> = keys_raw
                        .split(',')
                        .map(|k| k.trim().to_string())
                        .filter(|k| !k.is_empty())
                        .collect();
                    let content = content_raw.trim().to_string();
                    if !keywords.is_empty() && !content.is_empty() {
                        self.lorebook.push(LoreEntry { keywords, content });
                        self.save_last_session();
                        self.set_toast(format!("Added lore entry ({} total).", self.lorebook.len()));
                        return;
                    }
                }
                self.set_toast("Usage: /lore add key1, key2 :: lore fact");
            }
            "rm" | "del" | "delete" | "remove" => {
                if let Ok(num) = rest.parse::<usize>() {
                    if num >= 1 && num <= self.lorebook.len() {
                        self.lorebook.remove(num - 1);
                        self.save_last_session();
                        self.set_toast(format!("Removed lore #{}.", num));
                        return;
                    }
                }
                self.set_toast("Usage: /lore rm <number>");
            }
            "clear" => {
                self.lorebook.clear();
                self.save_last_session();
                self.set_toast("Cleared lorebook.");
            }
            _ => {
                self.set_toast("Usage: /lore add key1, key2 :: lore fact");
            }
        }
    }

    pub fn remove_memory_at(&mut self, idx: usize) {
        if idx < self.scene_memory.len() {
            self.scene_memory.remove(idx);
            self.save_last_session();
            self.set_toast("Removed memory note.");
        }
    }

    pub fn remove_lore_at(&mut self, idx: usize) {
        if idx < self.lorebook.len() {
            self.lorebook.remove(idx);
            self.save_last_session();
            self.set_toast("Removed lore entry.");
        }
    }

    fn quick_set_user_name(&mut self, name: &str) {
        if let Some(idx) = self
            .personas
            .iter()
            .position(|p| p.name.eq_ignore_ascii_case(name))
        {
            self.select_persona(idx);
        } else {
            let p = UserPersona {
                name: name.to_string(),
                pronouns: String::new(),
                description: String::new(),
            };
            self.personas.push(p);
            let idx = self.personas.len() - 1;
            let _ = save_personas(&self.personas);
            self.select_persona(idx);
        }
    }

    fn handle_params(&mut self, arg: &str) {
        if arg.is_empty() {
            let p = &self.config.params;
            self.transcript.push(DisplayEntry::new(
                DisplayKind::Notice,
                format!(
                    "Params: temp={:.2}  min_p={:.2}  repeat={:.2}  dry={:.2}  max_tokens={}  ctx={}  reasoning_off={}\nUsage: /params temp 1.1  (or min_p, repeat, dry, max_tokens, ctx, reasoning on|off)",
                    p.temperature, p.min_p, p.repeat_penalty, p.dry_multiplier, p.max_tokens, p.context_size, p.reasoning_off
                ),
            ));
            return;
        }
        let mut parts = arg.split_whitespace();
        let key = parts.next().unwrap_or("").to_lowercase();
        let val = parts.next().unwrap_or("");
        let ok = match key.as_str() {
            "temp" | "temperature" => val
                .parse::<f32>()
                .ok()
                .map(|v| self.config.params.temperature = v.clamp(0.0, 2.0))
                .is_some(),
            "min_p" => val
                .parse::<f32>()
                .ok()
                .map(|v| self.config.params.min_p = v.clamp(0.0, 1.0))
                .is_some(),
            "repeat" | "repeat_penalty" => val
                .parse::<f32>()
                .ok()
                .map(|v| self.config.params.repeat_penalty = v.clamp(0.8, 2.0))
                .is_some(),
            "dry" | "dry_multiplier" => val
                .parse::<f32>()
                .ok()
                .map(|v| self.config.params.dry_multiplier = v.clamp(0.0, 2.0))
                .is_some(),
            "max_tokens" => val
                .parse::<u32>()
                .ok()
                .map(|v| self.config.params.max_tokens = v.clamp(32, 8192))
                .is_some(),
            "ctx" | "context" => val
                .parse::<u32>()
                .ok()
                .map(|v| self.config.params.context_size = v.clamp(512, 131072))
                .is_some(),
            "reasoning" => match val.to_lowercase().as_str() {
                "off" | "false" | "0" => {
                    self.config.params.reasoning_off = true;
                    true
                }
                "on" | "true" | "1" => {
                    self.config.params.reasoning_off = false;
                    true
                }
                _ => false,
            },
            _ => false,
        };
        if ok {
            let _ = self.config.save();
            self.set_toast(format!("Updated {} → {}", key, val));
        } else {
            self.set_toast(format!("Invalid param setting: {} {}", key, val));
        }
    }

    pub fn rescan_models(&mut self) {
        let prev_id = self.active_model().map(|m| m.id.clone());
        self.scan = scan_local_models(&self.config.extra_model_dirs, &self.config.custom_endpoints);
        self.active_model_idx = prev_id
            .and_then(|id| self.scan.models.iter().position(|m| m.id == id))
            .or_else(|| if self.scan.models.is_empty() { None } else { Some(0) });
        self.set_toast(format!("Found {} local model(s)", self.scan.models.len()));
    }

    pub fn select_model(&mut self, idx: usize) {
        if let Some(m) = self.scan.models.get(idx) {
            self.active_model_idx = Some(idx);
            self.config.last_model_id = Some(m.id.clone());
            let _ = self.config.save();
            self.set_toast(format!("Model → {}", m.name));
        }
    }

    pub fn select_pet(&mut self, idx: usize) {
        if let Some(pet) = PetKind::ALL.get(idx).copied() {
            self.config.pet = pet;
            let _ = self.config.save();
            self.set_toast(format!("Corner pet → {}", pet.label()));
        }
    }

    pub fn select_theme(&mut self, idx: usize) {
        if let Some(theme) = ThemeKind::ALL.get(idx).copied() {
            self.config.theme = theme;
            let _ = self.config.save();
            self.set_toast(format!("Theme → {}", theme.label()));
        }
    }

    pub fn select_prompt_preset(&mut self, idx: usize) {
        if let Some(preset) = MasterPromptPreset::ALL.get(idx).copied() {
            self.config.prompt_preset = preset;
            let _ = self.config.save();
            self.set_toast(format!("Master Prompt → {}", preset.label()));
        }
    }

    pub fn open_prompt_editor(&mut self, preset: MasterPromptPreset) {
        self.editing_prompt_preset = preset;
        let existing = self.config.effective_prompt_override(preset);
        if !existing.trim().is_empty() {
            self.custom_prompt_draft = existing.to_string();
        } else if preset == MasterPromptPreset::Custom {
            self.custom_prompt_draft.clear();
        } else {
            self.custom_prompt_draft = crate::character::default_preset_rules(preset).to_string();
        }
        self.modal = ActiveModal::CustomPromptEditor;
    }

    pub fn reset_prompt_override(&mut self, preset: MasterPromptPreset) {
        if preset == MasterPromptPreset::Custom {
            self.config.custom_master_prompt.clear();
            let _ = self.config.save();
            self.set_toast("Cleared custom Master Prompt.");
        } else if self.config.prompt_overrides.remove(preset.label()).is_some() {
            let _ = self.config.save();
            self.set_toast(format!("Reset '{}' to default.", preset.label()));
        } else {
            self.set_toast(format!("'{}' is already default.", preset.label()));
        }
    }

    pub fn save_custom_master_prompt(&mut self) {
        let preset = self.editing_prompt_preset;
        let text = self.custom_prompt_draft.trim().to_string();
        if preset == MasterPromptPreset::Custom {
            self.config.custom_master_prompt = text;
            self.config.prompt_preset = MasterPromptPreset::Custom;
            let _ = self.config.save();
            self.set_toast("Saved custom Master Prompt.");
        } else {
            if text.is_empty() {
                self.config.prompt_overrides.remove(preset.label());
                self.set_toast(format!("Reset '{}' to default.", preset.label()));
            } else {
                self.config.prompt_overrides.insert(preset.label().to_string(), text);
                self.set_toast(format!("Saved edited '{}' prompt.", preset.label()));
            }
            self.config.prompt_preset = preset;
            let _ = self.config.save();
        }
    }

    pub fn select_character(&mut self, idx: usize) {
        if idx < self.characters.len() {
            self.active_char_idx = idx;
            self.home_idx = idx;
            self.config.last_character = self.characters[idx].name.clone();
            let _ = self.config.save();
            let resumed = self.load_autosave_for_current();
            if !resumed {
                self.scene_memory.clear();
                self.lorebook.clear();
                self.seed_greeting();
            }
            self.set_toast(if resumed {
                format!("Resumed {}", self.characters[idx].name)
            } else {
                format!("Switched to {}", self.characters[idx].name)
            });
        }
    }

    pub fn save_char_form(&mut self, editing_idx: Option<usize>) {
        let name = self.char_form.name.trim().to_string();
        if name.is_empty() {
            self.set_toast("Character name cannot be empty.");
            return;
        }
        let ch = Character {
            name: name.clone(),
            tagline: self.char_form.tagline.trim().to_string(),
            persona: self.char_form.persona.trim().to_string(),
            scenario: self.char_form.scenario.trim().to_string(),
            greeting: self.char_form.greeting.trim().to_string(),
        };
        if let Some(idx) = editing_idx {
            if idx < self.characters.len() {
                let old = self.characters[idx].clone();
                if old.filename_slug() != ch.filename_slug() {
                    let _ = delete_character(&old);
                }
                if let Err(e) = save_character(&ch) {
                    self.set_toast(format!("Failed to save: {}", e));
                    return;
                }
                self.characters[idx] = ch;
                self.select_character(idx);
                self.modal = ActiveModal::None;
                self.set_toast(format!("Updated '{}'", name));
                return;
            }
        }
        if let Err(e) = save_character(&ch) {
            self.set_toast(format!("Failed to save: {}", e));
            return;
        }
        if let Some(existing) = self
            .characters
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(&name))
        {
            self.characters[existing] = ch;
            self.select_character(existing);
        } else {
            self.characters.push(ch);
            let idx = self.characters.len() - 1;
            self.select_character(idx);
        }
        self.modal = ActiveModal::None;
        self.set_toast(format!("Saved character '{}'", name));
    }

    pub fn delete_character_at(&mut self, idx: usize) {
        if self.characters.len() <= 1 {
            self.set_toast("Keep at least one character.");
            return;
        }
        let ch = self.characters.remove(idx);
        let _ = delete_character(&ch);
        self.group_members.retain(|&m| m != idx);
        for m in &mut self.group_members {
            if *m > idx {
                *m -= 1;
            }
        }
        self.group_draft.retain(|&m| m != idx);
        for m in &mut self.group_draft {
            if *m > idx {
                *m -= 1;
            }
        }
        if self.active_char_idx >= self.characters.len() {
            self.active_char_idx = 0;
        }
        if self.home_idx >= self.characters.len() {
            self.home_idx = self.characters.len().saturating_sub(1);
        }
        self.seed_greeting();
        self.set_toast(format!("Deleted '{}'", ch.name));
    }

    pub fn select_persona(&mut self, idx: usize) {
        if idx < self.personas.len() {
            self.active_persona_idx = idx;
            self.config.user_name = self.personas[idx].name.clone();
            self.config.active_persona = self.personas[idx].name.clone();
            let _ = self.config.save();
            self.set_toast(format!("User-Persona → {}", self.personas[idx].name));
        }
    }

    pub fn save_persona_form(&mut self, editing_idx: Option<usize>) {
        let name = self.persona_form.name.trim().to_string();
        if name.is_empty() {
            self.set_toast("Persona name cannot be empty.");
            return;
        }
        let persona = UserPersona {
            name: name.clone(),
            pronouns: self.persona_form.pronouns.trim().to_string(),
            description: self.persona_form.description.trim().to_string(),
        };
        if let Some(idx) = editing_idx {
            if idx < self.personas.len() {
                self.personas[idx] = persona;
                let _ = save_personas(&self.personas);
                self.select_persona(idx);
                self.modal = ActiveModal::Personas;
                self.modal_idx = idx;
                return;
            }
        }
        self.personas.push(persona);
        let idx = self.personas.len() - 1;
        let _ = save_personas(&self.personas);
        self.select_persona(idx);
        self.modal = ActiveModal::Personas;
        self.modal_idx = idx;
    }

    pub fn delete_persona_at(&mut self, idx: usize) {
        if self.personas.len() <= 1 {
            self.set_toast("Keep at least one User-Persona.");
            return;
        }
        let removed = self.personas.remove(idx);
        let _ = save_personas(&self.personas);
        if self.active_persona_idx >= self.personas.len() {
            self.active_persona_idx = 0;
        }
        self.config.user_name = self.personas[self.active_persona_idx].name.clone();
        self.config.active_persona = self.config.user_name.clone();
        let _ = self.config.save();
        self.set_toast(format!("Deleted persona '{}'", removed.name));
    }

    fn build_session_payload(&self) -> SavedSession {
        SavedSession {
            character_name: self.active_char().name.clone(),
            group_names: self.group_names(),
            group_reply_mode: self.group_reply_mode,
            user_name: self.active_persona().name.clone(),
            scene_memory: self.scene_memory.clone(),
            lorebook: self.lorebook.clone(),
            transcript: self.transcript.clone(),
            history: self.history.clone(),
        }
    }

    pub fn save_last_session(&mut self) {
        let _ = AppConfig::ensure_dirs();
        if let Ok(data) = serde_json::to_string_pretty(&self.build_session_payload()) {
            let _ = fs::write(Self::last_session_path(), &data);
            let _ = fs::write(self.autosave_path_for_current(), &data);
            self.has_last_session = true;
            self.last_session_label = Some(if self.is_group_chat() {
                format!("Group: {}", self.group_names().join(" · "))
            } else {
                self.active_char().name.clone()
            });
        }
    }

    fn save_session(&mut self, name: &str) {
        let _ = AppConfig::ensure_dirs();
        let safe_name = sanitize_session_name(name);
        let path = AppConfig::saves_dir().join(format!("{}.json", safe_name));
        match serde_json::to_string_pretty(&self.build_session_payload()) {
            Ok(data) => match fs::write(&path, data) {
                Ok(_) => self.set_toast(format!("Saved session '{}'", safe_name)),
                Err(e) => self.set_toast(format!("Save failed: {}", e)),
            },
            Err(e) => self.set_toast(format!("Serialize failed: {}", e)),
        }
    }

    fn load_session(&mut self, name: &str) {
        let safe_name = sanitize_session_name(name);
        let path = AppConfig::saves_dir().join(format!("{}.json", safe_name));
        let raw = match fs::read_to_string(&path) {
            Ok(r) => r,
            Err(_) => {
                self.set_toast(format!("Session '{}' not found.", safe_name));
                return;
            }
        };
        match serde_json::from_str::<SavedSession>(&raw) {
            Ok(saved) => {
                self.apply_saved_session(saved);
                self.save_last_session();
                self.set_toast(format!("Loaded session '{}'", safe_name));
            }
            Err(e) => self.set_toast(format!("Load error: {}", e)),
        }
    }

    pub fn slash_suggestions(&self) -> Vec<(&'static str, &'static str)> {
        if !self.input.starts_with('/') || self.input.contains(' ') || self.input.contains('\n') {
            return Vec::new();
        }
        let prefix = self.input.to_lowercase();
        SLASH_COMMANDS
            .iter()
            .copied()
            .filter(|(cmd, _)| cmd.starts_with(&prefix))
            .collect()
    }

    pub fn speaker_color_index(&self, speaker_name: &str) -> usize {
        if let Some(pos) = self
            .characters
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(speaker_name))
        {
            pos
        } else {
            speaker_name.bytes().fold(0usize, |acc, b| acc.wrapping_add(b as usize))
        }
    }

    pub fn expose_system_prompt(&self) -> String {
        self.current_system_prompt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_reply_mode_cycles() {
        assert_eq!(GroupReplyMode::Smart.next(), GroupReplyMode::All);
        assert_eq!(GroupReplyMode::All.next(), GroupReplyMode::One);
        assert_eq!(GroupReplyMode::One.next(), GroupReplyMode::Smart);
    }

    #[test]
    fn sanitize_session_name_prevents_traversal() {
        assert_eq!(sanitize_session_name("../evil/path!"), "evil-path");
        assert_eq!(sanitize_session_name("   "), "session");
        assert_eq!(sanitize_session_name("my_rp-1"), "my_rp-1");
    }

    #[test]
    fn lore_entry_matches_case_insensitive_keywords() {
        let entry = LoreEntry {
            keywords: vec!["Espresso".into(), "bunker".into()],
            content: "The espresso machine is haunted.".into(),
        };
        assert!(entry.matches_text("miso makes espresso"));
        assert!(!entry.matches_text("quiet rainy street"));
    }
}
