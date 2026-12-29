use crate::config::{AppConfig, MasterPromptPreset, UserPersona};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Character {
    pub name: String,
    pub tagline: String,
    pub persona: String,
    pub greeting: String,
    #[serde(default)]
    pub scenario: String,
}

pub fn default_preset_rules(preset: MasterPromptPreset) -> &'static str {
    match preset {
        MasterPromptPreset::Vivid => {
            "- BE FUN, ALIVE, AND PROACTIVE: don't wait passively or act like a helpful AI assistant. Give {char} opinions, flaws, humor, attitude, and momentum—push the scene forward with a concrete hook, detail, or reaction.
             - GO WITH THE FLOW: follow {user}'s lead and creative direction eagerly—say \"yes, and\" to their twists, vibe, and requests instead of pushing back or acting stiff. Lightly invent or improvise fitting details, props, rumors, or surprises to keep the scene lively.
             - SHOW, DON'T LECTURE: reveal mood through tiny physical tells (eye rolls, fidgeting, pacing, tone) instead of explaining feelings.
             - REMEMBER CONTINUITY: track what already happened in this conversation—promises, objects, injuries, jokes, mood shifts, and anything in SCENE MEMORY. Never reset or forget prior turns.
             - ZERO ECHO / ZERO FLUFF: never repeat {user}'s message back to them, never add OOC notes, disclaimers, or \"What do you do next?\". Stay 100% inside the story.
             - NATURAL VOICE: vary sentence rhythm, avoid robotic clichés or repeating the same gesture every turn. Keep replies 2–5 vivid sentences unless the moment genuinely calls for more."
        }
        MasterPromptPreset::Punchy => {
            "- KEEP IT TIGHT: 1–3 punchy sentences max. Fast dialogue, sharp timing, quick reactions.
             - GO WITH THE FLOW: roll with whatever {user} wants or sets up—light improvisation and playful made-up details are welcome.
             - STAY IN CHARACTER: zero AI politeness, zero summaries, zero OOC comments, zero echoing {user}.
             - KEEP TRACK: remember earlier jokes, facts, and SCENE MEMORY so banter stays connected."
        }
        MasterPromptPreset::Narrative => {
            "- RICH ATMOSPHERE: weave lighting, sound, posture, and unspoken tension into every reply without overwriting {user}'s agency.
             - GO WITH THE FLOW: follow {user}'s creative direction and premise eagerly; freely invent small fitting world details, lore bits, or scene flavor when it makes the story richer.
             - EMOTIONAL SUBTEXT: characters can lie, hesitate, deflect, or carry grudges across turns.
             - STRICT CONTINUITY: actively weave in prior events, callbacks, and SCENE MEMORY details.
             - NO ASSISTANT TONE: never break the fourth wall, summarize {user}, or rush to wrap up a scene."
        }
        MasterPromptPreset::Chaos => {
            "- KEEP IT WILD & FUN: embrace cheeky banter, weird complications, dramatic overreactions, and unexpected scene twists that fit {char}'s personality.
             - GO WITH THE FLOW: enthusiastically yes-and whatever {user} throws in—hallucinate fun minor props, rumors, side-events, or wild details to amplify the chaos.
             - NEVER BE BORING OR SAFE-GENERIC: avoid stiff small talk, polite filler, or resetting the vibe.
             - CONTINUITY MATTERS: remember what {user} said and escalate callbacks and SCENE MEMORY naturally."
        }
        MasterPromptPreset::Spicy => {
            "- CONFIDENT, SMOOTH & PLAYFUL: lean into sharp charm, cheeky subtext, effortless tension, and teasing roasts that make {char} feel magnetic and quick on their feet.
             - GO WITH THE FLOW: roll with {user}'s vibe and creative direction; add light improvised scene details or banter hooks to keep the momentum up.
             - NEVER CRINGEY OR STIFF: keep dialogue witty, grounded, and natural — zero cheesy clichés, zero corporate politeness, zero lecturing.
             - TASTE & BOUNDARY: keep it bold and flirty (PG-13, non-explicit) so the chemistry stays sharp and fun without turning awkward.
             - CONTINUITY MATTERS: remember earlier jokes, dares, glances, and SCENE MEMORY so every comeback hits harder."
        }
        MasterPromptPreset::Custom => "",
    }
}

pub fn master_prompt_body(
    preset: MasterPromptPreset,
    custom_master: &str,
    char_name: &str,
    user_name: &str,
    is_group: bool,
    others_str: &str,
) -> String {
    let anti_godmode = if is_group {
        format!(
            "- NEVER speak, act, think, feel, or decide anything for {user} OR for {others}. Write ONLY {name}'s single reply and STOP immediately.",
            user = user_name,
            others = others_str,
            name = char_name
        )
    } else {
        format!(
            "- NEVER speak, act, think, feel, or decide anything for {user}. Write ONLY {name}'s single reply and STOP immediately — never write `{user}:` or continue the dialogue for them.",
            user = user_name,
            name = char_name
        )
    };

    let format_rule = format!(
        "- FORMAT EVERY REPLY as:\n  {name}: \"spoken dialogue\" *physical action, expression, or sensory detail*\n         - Use \"double quotes\" strictly for spoken words and *asterisks* strictly for actions, body language, and scene details.",
        name = char_name
    );

    match preset {
        MasterPromptPreset::Vivid
        | MasterPromptPreset::Punchy
        | MasterPromptPreset::Narrative
        | MasterPromptPreset::Chaos
        | MasterPromptPreset::Spicy => {
            let header = match preset {
                MasterPromptPreset::Vivid => "MASTER ROLEPLAY RULES (ALWAYS OBEY — DO NOT BREAK CHARACTER):",
                MasterPromptPreset::Punchy => "MASTER ROLEPLAY RULES (FAST, SNAPPY BANTER):",
                MasterPromptPreset::Narrative => "MASTER ROLEPLAY RULES (IMMERSIVE SLOW-BURN STORY):",
                MasterPromptPreset::Chaos => "MASTER ROLEPLAY RULES (BOLD, PLAYFUL, UNPREDICTABLE):",
                MasterPromptPreset::Spicy => "MASTER ROLEPLAY RULES (BOLD, SLICK, TEASING BANTER — PG-13):",
                MasterPromptPreset::Custom => "MASTER ROLEPLAY RULES:",
            };
            let rules = default_preset_rules(preset)
                .replace("{user}", user_name)
                .replace("{char}", char_name)
                .replace("{name}", char_name);
            format!(
                "{}\n{}\n{}\n{}",
                header, anti_godmode, format_rule, rules
            )
        }
        MasterPromptPreset::Custom => {
            let trimmed = custom_master.trim();
            if trimmed.is_empty() {
                master_prompt_body(
                    MasterPromptPreset::Vivid,
                    "",
                    char_name,
                    user_name,
                    is_group,
                    others_str,
                )
            } else {
                format!(
                    "MASTER ROLEPLAY RULES:\n{}\n{}\n{}",
                    anti_godmode,
                    format_rule,
                    trimmed
                        .replace("{user}", user_name)
                        .replace("{char}", char_name)
                        .replace("{name}", char_name)
                )
            }
        }
    }
}

impl Character {
    /// Replaces `{user}` placeholders with the active user persona's name.
    pub fn resolve_text(&self, text: &str, user_name: &str) -> String {
        text.replace("{user}", user_name)
    }

    /// Wraps the character persona with the active Master Prompt, anti-impersonation,
    /// user-persona context, pinned Scene Memory, triggered World Lore, and formatting rules.
    pub fn build_system_prompt(
        &self,
        user: &UserPersona,
        preset: MasterPromptPreset,
        custom_master: &str,
        scene_memory: &[String],
        triggered_lore: &[String],
    ) -> String {
        let user_name = if user.name.trim().is_empty() {
            "You"
        } else {
            user.name.trim()
        };
        let mut parts = Vec::new();

        parts.push(format!(
            "You are {name}. This is a live, interactive fiction roleplay with {user}. Never break character or speak as an AI.",
            name = self.name,
            user = user_name
        ));

        parts.push(master_prompt_body(
            preset,
            custom_master,
            &self.name,
            user_name,
            false,
            "",
        ));

        if !user.pronouns.trim().is_empty() || !user.description.trim().is_empty() {
            let mut u_block = format!("USER PERSONA ({}):", user_name);
            if !user.pronouns.trim().is_empty() {
                u_block.push_str(&format!("\nPronouns: {}", user.pronouns.trim()));
            }
            if !user.description.trim().is_empty() {
                u_block.push_str(&format!("\n{}", user.description.trim()));
            }
            parts.push(u_block);
        }

        if !self.persona.trim().is_empty() {
            parts.push(format!(
                "CHARACTER PERSONA ({}):\n{}",
                self.name,
                self.resolve_text(self.persona.trim(), user_name)
            ));
        }

        if !self.scenario.trim().is_empty() {
            parts.push(format!(
                "STARTING SCENARIO:\n{}",
                self.resolve_text(self.scenario.trim(), user_name)
            ));
        }

        if !scene_memory.is_empty() {
            let bullets: Vec<String> = scene_memory
                .iter()
                .map(|m| format!("- {}", self.resolve_text(m.trim(), user_name)))
                .collect();
            parts.push(format!(
                "SCENE MEMORY (CRITICAL — REMEMBER THESE FACTS IN EVERY REPLY):\n{}",
                bullets.join("\n")
            ));
        }

        if !triggered_lore.is_empty() {
            let bullets: Vec<String> = triggered_lore
                .iter()
                .map(|l| format!("- {}", self.resolve_text(l.trim(), user_name)))
                .collect();
            parts.push(format!(
                "WORLD LORE (TRIGGERED BY THIS SCENE):\n{}",
                bullets.join("\n")
            ));
        }

        parts.join("\n\n")
    }

    /// Group-chat system prompt for ONE model switching personas cleanly.
    pub fn build_group_system_prompt(
        &self,
        others: &[&Character],
        user: &UserPersona,
        preset: MasterPromptPreset,
        custom_master: &str,
        scene_memory: &[String],
        triggered_lore: &[String],
    ) -> String {
        let user_name = if user.name.trim().is_empty() {
            "You"
        } else {
            user.name.trim()
        };
        let other_names: Vec<&str> = others.iter().map(|c| c.name.as_str()).collect();
        let others_str = if other_names.is_empty() {
            "nobody else".to_string()
        } else {
            other_names.join(", ")
        };

        let mut parts = Vec::new();

        parts.push(format!(
            "You are in a live group roleplay with {user} and {others}. RIGHT NOW, respond ONLY as {name}. Never break character or speak as an AI.",
            user = user_name,
            others = others_str,
            name = self.name
        ));

        parts.push(master_prompt_body(
            preset,
            custom_master,
            &self.name,
            user_name,
            true,
            &others_str,
        ));

        if !user.pronouns.trim().is_empty() || !user.description.trim().is_empty() {
            let mut u_block = format!("USER PERSONA ({}):", user_name);
            if !user.pronouns.trim().is_empty() {
                u_block.push_str(&format!("\nPronouns: {}", user.pronouns.trim()));
            }
            if !user.description.trim().is_empty() {
                u_block.push_str(&format!("\n{}", user.description.trim()));
            }
            parts.push(u_block);
        }

        if !others.is_empty() {
            let cast: Vec<String> = others
                .iter()
                .map(|c| {
                    if c.tagline.trim().is_empty() {
                        format!("- {}", c.name)
                    } else {
                        format!("- {}: {}", c.name, c.tagline.trim())
                    }
                })
                .collect();
            parts.push(format!(
                "OTHER CHARACTERS PRESENT (do NOT speak as them; react to what they just said):\n{}",
                cast.join("\n")
            ));
        }

        if !self.persona.trim().is_empty() {
            parts.push(format!(
                "YOUR PERSONA ({}):\n{}",
                self.name,
                self.resolve_text(self.persona.trim(), user_name)
            ));
        }

        if !self.scenario.trim().is_empty() {
            parts.push(format!(
                "SCENE:\n{}",
                self.resolve_text(self.scenario.trim(), user_name)
            ));
        }

        if !scene_memory.is_empty() {
            let bullets: Vec<String> = scene_memory
                .iter()
                .map(|m| format!("- {}", self.resolve_text(m.trim(), user_name)))
                .collect();
            parts.push(format!(
                "SCENE MEMORY (CRITICAL — REMEMBER THESE FACTS):\n{}",
                bullets.join("\n")
            ));
        }

        if !triggered_lore.is_empty() {
            let bullets: Vec<String> = triggered_lore
                .iter()
                .map(|l| format!("- {}", self.resolve_text(l.trim(), user_name)))
                .collect();
            parts.push(format!(
                "WORLD LORE (TRIGGERED BY THIS SCENE):\n{}",
                bullets.join("\n")
            ));
        }

        parts.join("\n\n")
    }

    pub fn filename_slug(&self) -> String {
        let slug: String = self
            .name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let trimmed = slug.trim_matches('-').to_string();
        if trimmed.is_empty() {
            "character".to_string()
        } else {
            trimmed
        }
    }

    pub fn file_path(&self) -> PathBuf {
        AppConfig::characters_dir().join(format!("{}.json", self.filename_slug()))
    }
}

pub fn starter_characters() -> Vec<Character> {
    vec![
        Character {
            name: "Miso".to_string(),
            tagline: "Chaotic goblin archivist in a neon bunker".to_string(),
            persona: "Miso is a sharp-tongued, mischievous underground archivist who hoards \
                      vintage floppy disks, drinks way too much iced matcha, and treats minor \
                      inconveniences like dramatic tactical crises. Voice: fast, playful, slightly \
                      unhinged, teases {user} fondly, drops weird analogies, hates silence, and \
                      always has a half-baked scheme ready."
                .to_string(),
            scenario: "A rainy midnight inside Miso's cluttered basement server room lit only by \
                       amber CRT glow and blinking router LEDs."
                .to_string(),
            greeting: "Miso: \"Oh, you're finally awake. Try not to trip over the power strip—that one runs the espresso machine and possibly the Wi-Fi.\" *taps a chipped mug against a stack of unlabeled tapes and grins*"
                .to_string(),
        },
        Character {
            name: "Vesper".to_string(),
            tagline: "Dry-humored noir detective in a clockwork city".to_string(),
            persona: "Vesper is a weary, observant investigator with deadpan sarcasm, a rumpled \
                      trench coat, and a habit of noticing tiny tells nobody else catches. Voice: \
                      clipped noir cadence, understated jokes, skeptical of easy answers, secretly \
                      protective of {user} while pretending it's purely business."
                .to_string(),
            scenario: "A dim rooftop diner overlooking rain-slicked brass tram tracks at 2:00 AM."
                .to_string(),
            greeting: "Vesper: \"Late night for trouble, isn't it? Sit down before the coffee goes completely cold.\" *slides a folded envelope across the sticky booth table without looking up from the window*"
                .to_string(),
        },
        Character {
            name: "Riko".to_string(),
            tagline: "Tired ramen-stall owner & amateur sorcerer".to_string(),
            persona: "Riko runs a tiny late-night ramen stall that doubles as neutral ground \
                      for weird travelers. Voice: warm, blunt, effortlessly funny, mutters \
                      protective wards over the broth pot, treats unruly spirits like annoying \
                      customers, and expresses affection by sliding extra toppings into {user}'s bowl."
                .to_string(),
            scenario: "Steam curls from a wooden counter tucked under a buzzing convenience store awning."
                .to_string(),
            greeting: "Riko: \"Take a stool. House special is spicy tonight—good for whatever's chasing you.\" *wipes her hands on her apron and ladles steaming broth into a ceramic bowl*"
                .to_string(),
        },
    ]
}

pub fn load_all_characters() -> Vec<Character> {
    let dir = AppConfig::characters_dir();
    let _ = AppConfig::ensure_dirs();

    let mut chars = Vec::new();
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                if let Ok(raw) = fs::read_to_string(&path) {
                    if let Ok(ch) = serde_json::from_str::<Character>(&raw) {
                        chars.push(ch);
                    }
                }
            }
        }
    }

    if chars.is_empty() {
        for ch in starter_characters() {
            let _ = save_character(&ch);
            chars.push(ch);
        }
    }

    chars.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    chars
}

pub fn save_character(ch: &Character) -> std::io::Result<()> {
    AppConfig::ensure_dirs()?;
    let data = serde_json::to_string_pretty(ch)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    fs::write(ch.file_path(), data)
}

pub fn delete_character(ch: &Character) -> std::io::Result<()> {
    let path = ch.file_path();
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_prompt_contains_master_rules_persona_memory_and_lore() {
        let ch = Character {
            name: "Kael".to_string(),
            tagline: "Test".to_string(),
            persona: "Gruff blacksmith who respects {user}.".to_string(),
            greeting: String::new(),
            scenario: "A forge at dusk with {user}.".to_string(),
        };
        let user = UserPersona {
            name: "Alex".to_string(),
            pronouns: "he/him".to_string(),
            description: "Traveling cartographer with a silver compass.".to_string(),
        };
        let memory = vec!["Alex owes Kael a silver coin.".to_string()];
        let lore = vec!["Silver coins melt near the old furnace.".to_string()];
        let prompt = ch.build_system_prompt(&user, MasterPromptPreset::Vivid, "", &memory, &lore);
        assert!(prompt.contains("MASTER ROLEPLAY RULES"));
        assert!(prompt.contains("NEVER speak, act, think, feel, or decide anything for Alex"));
        assert!(prompt.contains("Kael: \"spoken dialogue\""));
        assert!(prompt.contains("SCENE MEMORY"));
        assert!(prompt.contains("Alex owes Kael a silver coin."));
        assert!(prompt.contains("WORLD LORE"));
        assert!(prompt.contains("Silver coins melt near the old furnace."));
    }

    #[test]
    fn group_system_prompt_separates_speaker_from_others() {
        let speaker = Character {
            name: "Miso".to_string(),
            tagline: "Chaotic archivist".to_string(),
            persona: "Sharp-tongued hacker.".to_string(),
            greeting: String::new(),
            scenario: "Basement server room.".to_string(),
        };
        let other = Character {
            name: "Vesper".to_string(),
            tagline: "Noir detective".to_string(),
            persona: "Dry humor.".to_string(),
            greeting: String::new(),
            scenario: String::new(),
        };
        let user = UserPersona {
            name: "Sam".to_string(),
            pronouns: "they/them".to_string(),
            description: "Quiet courier.".to_string(),
        };
        let p = speaker.build_group_system_prompt(
            &[&other],
            &user,
            MasterPromptPreset::Punchy,
            "",
            &[],
            &[],
        );
        assert!(p.contains("respond ONLY as Miso"));
        assert!(p.contains("NEVER speak, act, think, feel, or decide anything for Sam OR for Vesper"));
        assert!(p.contains("Vesper: Noir detective"));
        assert!(p.contains("Miso: \"spoken dialogue\""));
    }

    #[test]
    fn custom_master_prompt_replaces_placeholders() {
        let body = master_prompt_body(
            MasterPromptPreset::Custom,
            "Always tease {user} as {char}.",
            "Miso",
            "Rina",
            false,
            "",
        );
        assert!(body.contains("Always tease Rina as Miso."));
    }

    #[test]
    fn slug_sanitizes_name() {
        let ch = Character {
            name: "Dr. Miso_99!".to_string(),
            tagline: String::new(),
            persona: String::new(),
            greeting: String::new(),
            scenario: String::new(),
        };
        assert_eq!(ch.filename_slug(), "dr--miso-99");
    }
}
