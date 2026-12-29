use crate::theme::ThemeKind;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SamplingParams {
    pub temperature: f32,
    pub min_p: f32,
    pub repeat_penalty: f32,
    pub dry_multiplier: f32,
    pub max_tokens: u32,
    pub context_size: u32,
    pub reasoning_off: bool,
}

impl Default for SamplingParams {
    fn default() -> Self {
        Self {
            temperature: 0.9,
            min_p: 0.05,
            repeat_penalty: 1.05,
            dry_multiplier: 0.8,
            max_tokens: 512,
            context_size: 4096,
            reasoning_off: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LoreEntry {
    pub keywords: Vec<String>,
    pub content: String,
}

impl LoreEntry {
    pub fn matches_text(&self, haystack_lc: &str) -> bool {
        self.keywords.iter().any(|k| {
            let kl = k.trim().to_lowercase();
            !kl.is_empty() && haystack_lc.contains(&kl)
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PetKind {
    #[default]
    Cat,
    Bunny,
    Fox,
    Frog,
    Owl,
    Ghost,
    Shiba,
    Axolotl,
    Penguin,
    Bat,
    Dragon,
    Slime,
    Duck,
    Hamster,
    Capybara,
    RedPanda,
    Jellyfish,
    Boba,
    Corgi,
    Seal,
    Hedgehog,
    Koala,
    Cardinal,
    Otter,
    Phoenix,
    Unicorn,
    Mimic,
    Mushroom,
    Star,
    Moth,
    Dino,
    Crab,
    Raccoon,
    Snail,
    Bee,
    Vampire,
    Pufferfish,
    Chameleon,
    Turtle,
    Cloud,
    Robot,
    Dumpling,
    Ferret,
    Deer,
    Butterfly,
    PenguinEmperor,
    Koi,
    Yeti,
}

impl PetKind {
    pub const ALL: &'static [PetKind] = &[
        PetKind::Cat,
        PetKind::Bunny,
        PetKind::Fox,
        PetKind::Frog,
        PetKind::Owl,
        PetKind::Ghost,
        PetKind::Shiba,
        PetKind::Axolotl,
        PetKind::Penguin,
        PetKind::Bat,
        PetKind::Dragon,
        PetKind::Slime,
        PetKind::Duck,
        PetKind::Hamster,
        PetKind::Capybara,
        PetKind::RedPanda,
        PetKind::Jellyfish,
        PetKind::Boba,
        PetKind::Corgi,
        PetKind::Seal,
        PetKind::Hedgehog,
        PetKind::Koala,
        PetKind::Cardinal,
        PetKind::Otter,
        PetKind::Phoenix,
        PetKind::Unicorn,
        PetKind::Mimic,
        PetKind::Mushroom,
        PetKind::Star,
        PetKind::Moth,
        PetKind::Dino,
        PetKind::Crab,
        PetKind::Raccoon,
        PetKind::Snail,
        PetKind::Bee,
        PetKind::Vampire,
        PetKind::Pufferfish,
        PetKind::Chameleon,
        PetKind::Turtle,
        PetKind::Cloud,
        PetKind::Robot,
        PetKind::Dumpling,
        PetKind::Ferret,
        PetKind::Deer,
        PetKind::Butterfly,
        PetKind::PenguinEmperor,
        PetKind::Koi,
        PetKind::Yeti,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PetKind::Cat => "Cat",
            PetKind::Bunny => "Bunny",
            PetKind::Fox => "Fox",
            PetKind::Frog => "Frog",
            PetKind::Owl => "Owl",
            PetKind::Ghost => "Ghost",
            PetKind::Shiba => "Shiba",
            PetKind::Axolotl => "Axolotl",
            PetKind::Penguin => "Penguin",
            PetKind::Bat => "Bat",
            PetKind::Dragon => "Dragon",
            PetKind::Slime => "Slime",
            PetKind::Duck => "Duck",
            PetKind::Hamster => "Hamster",
            PetKind::Capybara => "Capybara",
            PetKind::RedPanda => "RedPanda",
            PetKind::Jellyfish => "Jelly",
            PetKind::Boba => "Boba",
            PetKind::Corgi => "Corgi",
            PetKind::Seal => "Seal",
            PetKind::Hedgehog => "Hedgehog",
            PetKind::Koala => "Koala",
            PetKind::Cardinal => "Cardinal",
            PetKind::Otter => "Otter",
            PetKind::Phoenix => "Phoenix",
            PetKind::Unicorn => "Unicorn",
            PetKind::Mimic => "Mimic",
            PetKind::Mushroom => "Mushroom",
            PetKind::Star => "Star",
            PetKind::Moth => "Moth",
            PetKind::Dino => "Dino",
            PetKind::Crab => "Crab",
            PetKind::Raccoon => "Raccoon",
            PetKind::Snail => "Snail",
            PetKind::Bee => "Bee",
            PetKind::Vampire => "Vampire",
            PetKind::Pufferfish => "Pufferfish",
            PetKind::Chameleon => "Chameleon",
            PetKind::Turtle => "Turtle",
            PetKind::Cloud => "Cloud",
            PetKind::Robot => "Robot",
            PetKind::Dumpling => "Dumpling",
            PetKind::Ferret => "Ferret",
            PetKind::Deer => "Deer",
            PetKind::Butterfly => "Butterfly",
            PetKind::PenguinEmperor => "Penguin Emperor",
            PetKind::Koi => "Koi",
            PetKind::Yeti => "Yeti",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            PetKind::Cat => "Classic watchful neko",
            PetKind::Bunny => "Long-eared curious bunny",
            PetKind::Fox => "Sly little night fox",
            PetKind::Frog => "Unbothered cozy frog",
            PetKind::Owl => "Quiet wide-eyed owl",
            PetKind::Ghost => "Friendly floating sheet ghost",
            PetKind::Shiba => "Bouncy floppy-eared shiba",
            PetKind::Axolotl => "Frilly-gilled pond goblin",
            PetKind::Penguin => "Waddling tuxedo penguin",
            PetKind::Bat => "Tiny sleepy fruit bat",
            PetKind::Dragon => "Smug pocket ember dragon",
            PetKind::Slime => "Squishy translucent blob",
            PetKind::Duck => "Smug little pond duck",
            PetKind::Hamster => "Round cheek-stuffed hammy",
            PetKind::Capybara => "Maximum chill capybara",
            PetKind::RedPanda => "Fluffy striped red panda",
            PetKind::Jellyfish => "Drifting glowing jellyfish",
            PetKind::Boba => "Sentient iced boba cup",
            PetKind::Corgi => "Tiny legs, maximum confidence",
            PetKind::Seal => "Round aquatic potato",
            PetKind::Hedgehog => "Spiky little introvert",
            PetKind::Koala => "Professional nap specialist",
            PetKind::Cardinal => "Tiny musical visitor",
            PetKind::Otter => "Floating troublemaker",
            PetKind::Phoenix => "Tiny eternal flame",
            PetKind::Unicorn => "Sparkly and dramatic",
            PetKind::Mimic => "Definitely not suspicious",
            PetKind::Mushroom => "Forest-dwelling creature",
            PetKind::Star => "Little cosmic companion",
            PetKind::Moth => "Attracted to your monitor",
            PetKind::Dino => "Pocket prehistoric menace",
            PetKind::Crab => "Sideways walking champion",
            PetKind::Raccoon => "Midnight garbage inspector",
            PetKind::Snail => "Permanently unhurried",
            PetKind::Bee => "Tiny productivity manager",
            PetKind::Vampire => "Sleep schedule destroyed",
            PetKind::Pufferfish => "Inflates when startled",
            PetKind::Chameleon => "Changes colors occasionally",
            PetKind::Turtle => "Slow-blinking sleepy friend",
            PetKind::Cloud => "Floats and makes tiny droplets",
            PetKind::Robot => "Mechanical blinking eyes",
            PetKind::Dumpling => "Wobbly little food creature",
            PetKind::Ferret => "Curious noodle-shaped companion",
            PetKind::Deer => "Gentle forest wanderer",
            PetKind::Butterfly => "Delicate fluttering visitor",
            PetKind::PenguinEmperor => "Regal little waddler",
            PetKind::Koi => "Floating aquatic companion",
            PetKind::Yeti => "Fluffy snow-dwelling creature",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MasterPromptPreset {
    #[default]
    Vivid,
    Punchy,
    Narrative,
    Chaos,
    Spicy,
    Custom,
}

impl MasterPromptPreset {
    pub const ALL: &'static [MasterPromptPreset] = &[
        MasterPromptPreset::Vivid,
        MasterPromptPreset::Punchy,
        MasterPromptPreset::Narrative,
        MasterPromptPreset::Chaos,
        MasterPromptPreset::Spicy,
        MasterPromptPreset::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MasterPromptPreset::Vivid => "Fun & Vivid",
            MasterPromptPreset::Punchy => "Short & Punchy",
            MasterPromptPreset::Narrative => "Slow-Burn Story",
            MasterPromptPreset::Chaos => "Wild & Playful",
            MasterPromptPreset::Spicy => "Spicy (Smooth)",
            MasterPromptPreset::Custom => "Custom",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            MasterPromptPreset::Vivid => "Balanced banter, vivid actions, zero godmoding (default)",
            MasterPromptPreset::Punchy => "Fast 1–3 sentence replies, snappy back-and-forth",
            MasterPromptPreset::Narrative => "Atmospheric, descriptive prose with richer detail",
            MasterPromptPreset::Chaos => "Bold twists, playful tension, unpredictable energy",
            MasterPromptPreset::Spicy => "Bold, slick, teasing/flirty charm & banter (PG-13)",
            MasterPromptPreset::Custom => "Use your own saved master prompt text",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CloudProvider {
    #[default]
    OpenAi,
    Gemini,
    OpenRouter,
    Custom,
}

impl CloudProvider {
    pub fn next(self) -> Self {
        match self {
            CloudProvider::OpenAi => CloudProvider::Gemini,
            CloudProvider::Gemini => CloudProvider::OpenRouter,
            CloudProvider::OpenRouter => CloudProvider::Custom,
            CloudProvider::Custom => CloudProvider::OpenAi,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CloudProvider::OpenAi => "OpenAI",
            CloudProvider::Gemini => "Gemini",
            CloudProvider::OpenRouter => "OpenRouter",
            CloudProvider::Custom => "Custom",
        }
    }

    pub fn default_base_url(self) -> &'static str {
        match self {
            CloudProvider::OpenAi => "https://api.openai.com",
            CloudProvider::Gemini => "https://generativelanguage.googleapis.com/v1beta/openai",
            CloudProvider::OpenRouter => "https://openrouter.ai/api",
            CloudProvider::Custom => "https://api.openai.com",
        }
    }

    pub fn default_model(self) -> &'static str {
        match self {
            CloudProvider::OpenAi => "gpt-4o-mini",
            CloudProvider::Gemini => "gemini-2.5-flash",
            CloudProvider::OpenRouter => "meta-llama/llama-3.3-70b-instruct",
            CloudProvider::Custom => "gpt-4o-mini",
        }
    }

    pub fn env_var(self) -> &'static str {
        match self {
            CloudProvider::OpenAi => "OPENAI_API_KEY",
            CloudProvider::Gemini => "GEMINI_API_KEY",
            CloudProvider::OpenRouter => "OPENROUTER_API_KEY",
            CloudProvider::Custom => "OPENAI_API_KEY",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CloudConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub provider: CloudProvider,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub api_key: String,
}

impl CloudConfig {
    pub fn resolved_base_url(&self) -> String {
        let trimmed = self.base_url.trim();
        if trimmed.is_empty() {
            self.provider.default_base_url().to_string()
        } else {
            trimmed.trim_end_matches('/').to_string()
        }
    }

    pub fn resolved_model(&self) -> String {
        let trimmed = self.model.trim();
        if trimmed.is_empty() {
            self.provider.default_model().to_string()
        } else {
            trimmed.to_string()
        }
    }

    pub fn resolved_api_key(&self) -> Option<String> {
        let trimmed = self.api_key.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
        std::env::var(self.provider.env_var())
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPersona {
    pub name: String,
    #[serde(default)]
    pub pronouns: String,
    #[serde(default)]
    pub description: String,
}

impl Default for UserPersona {
    fn default() -> Self {
        Self {
            name: "You".to_string(),
            pronouns: String::new(),
            description: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub user_name: String,
    #[serde(default)]
    pub active_persona: String,
    #[serde(default)]
    pub pet: PetKind,
    #[serde(default)]
    pub theme: ThemeKind,
    #[serde(default)]
    pub prompt_preset: MasterPromptPreset,
    #[serde(default)]
    pub custom_master_prompt: String,
    #[serde(default)]
    pub prompt_overrides: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub cloud: CloudConfig,
    pub last_character: String,
    pub last_model_id: Option<String>,
    #[serde(default)]
    pub extra_model_dirs: Vec<String>,
    #[serde(default)]
    pub custom_endpoints: Vec<String>,
    #[serde(default)]
    pub params: SamplingParams,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            user_name: "You".to_string(),
            active_persona: "You".to_string(),
            pet: PetKind::Cat,
            theme: ThemeKind::WarmDark,
            prompt_preset: MasterPromptPreset::Vivid,
            custom_master_prompt: String::new(),
            prompt_overrides: std::collections::BTreeMap::new(),
            cloud: CloudConfig::default(),
            last_character: "Miso".to_string(),
            last_model_id: None,
            extra_model_dirs: Vec::new(),
            custom_endpoints: Vec::new(),
            params: SamplingParams::default(),
        }
    }
}

impl AppConfig {
    pub fn effective_prompt_override(&self, preset: MasterPromptPreset) -> &str {
        if preset == MasterPromptPreset::Custom {
            return self.custom_master_prompt.as_str();
        }
        self.prompt_overrides
            .get(preset.label())
            .map(|s| s.as_str())
            .unwrap_or("")
    }

    pub fn has_prompt_override(&self, preset: MasterPromptPreset) -> bool {
        preset != MasterPromptPreset::Custom
            && self
                .prompt_overrides
                .get(preset.label())
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false)
    }

    pub fn config_dir() -> PathBuf {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            PathBuf::from(xdg).join("neko-rp")
        } else if let Ok(home) = std::env::var("HOME") {
            PathBuf::from(home).join(".config").join("neko-rp")
        } else if let Ok(appdata) = std::env::var("APPDATA") {
            PathBuf::from(appdata).join("neko-rp")
        } else {
            PathBuf::from(".neko-rp")
        }
    }

    pub fn characters_dir() -> PathBuf {
        Self::config_dir().join("characters")
    }

    pub fn saves_dir() -> PathBuf {
        Self::config_dir().join("saves")
    }

    pub fn autosaves_dir() -> PathBuf {
        Self::config_dir().join("autosaves")
    }

    pub fn config_path() -> PathBuf {
        Self::config_dir().join("config.json")
    }

    pub fn personas_path() -> PathBuf {
        Self::config_dir().join("personas.json")
    }

    pub fn ensure_dirs() -> std::io::Result<()> {
        fs::create_dir_all(Self::config_dir())?;
        fs::create_dir_all(Self::characters_dir())?;
        fs::create_dir_all(Self::saves_dir())?;
        fs::create_dir_all(Self::autosaves_dir())?;
        Ok(())
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {
                if cfg.active_persona.trim().is_empty() {
                    cfg.active_persona = cfg.user_name.clone();
                }
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        Self::ensure_dirs()?;
        let data = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        fs::write(Self::config_path(), data)
    }
}

pub fn load_personas(fallback_name: &str) -> Vec<UserPersona> {
    let _ = AppConfig::ensure_dirs();
    let path = AppConfig::personas_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(list) = serde_json::from_str::<Vec<UserPersona>>(&raw) {
            if !list.is_empty() {
                return list;
            }
        }
    }
    let default_list = vec![UserPersona {
        name: if fallback_name.trim().is_empty() {
            "You".to_string()
        } else {
            fallback_name.to_string()
        },
        pronouns: String::new(),
        description: String::new(),
    }];
    let _ = save_personas(&default_list);
    default_list
}

pub fn save_personas(personas: &[UserPersona]) -> std::io::Result<()> {
    AppConfig::ensure_dirs()?;
    let data = serde_json::to_string_pretty(personas)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    fs::write(AppConfig::personas_path(), data)
}
