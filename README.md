```text
   /\_____/\
  /  o   o  \
 ( ==  ω  == )
  \  (♡)    /
   (")___(") ~
```

# neko-rp
<img width="1881" height="1070" alt="Screenshot_20261226_142330" src="https://github.com/user-attachments/assets/d8a0c597-5e63-4137-adbf-914df6b6bb91" />

**Offline-first solo & group roleplay TUI built in pure Rust.**
Works with Ollama, llama.cpp, LM Studio, KoboldCpp, or optional Cloud APIs. Fast, single binary, zero browser bloat.

<a href="https://github.com/rayzenium/neko-rp/actions/workflows/ci.yml"><img src="https://github.com/rayzenium/neko-rp/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
<a href="https://github.com/rayzenium/neko-rp/actions/workflows/release.yml"><img src="https://github.com/rayzenium/neko-rp/actions/workflows/release.yml/badge.svg" alt="Release"></a>
<a href="https://github.com/rayzenium/neko-rp/releases"><img src="https://img.shields.io/github/v/release/rayzenium/neko-rp?label=release" alt="Latest release"></a>

<a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
<a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-stable-orange?logo=rust&logoColor=white" alt="Rust"></a>
<a href="#quick-start"><img src="https://img.shields.io/badge/platform-Linux%20x86__64-262D3A?logo=linux&logoColor=white" alt="Platform: Linux"></a>
<a href="#pets--themes"><img src="https://img.shields.io/badge/corner%20pets-48-ff79c6" alt="Pets"></a>
<a href="#pets--themes"><img src="https://img.shields.io/badge/themes-24-bd93f9" alt="Themes"></a>
<a href="#testing"><img src="https://img.shields.io/badge/tests-26%20passing-50fa7b" alt="Tests"></a>

> [!NOTE]
> **Currently Linux-focused (`x86_64`).** macOS and Windows release binaries may come later if the project grows—for now, `install.sh` grabs prebuilt Linux binaries automatically and falls back to building from source with Cargo.

## Contents

- [Why neko-rp](#why-neko-rp)
- [Features](#features)
- [Quick start](#quick-start)
- [Supported backends](#supported-backends)
- [Commands & keybindings](#commands--keybindings)
- [Architecture](#architecture)
- [Pets & themes](#pets--themes)
- [Testing](#testing)
- [FAQ](#faq)
- [License](#license)

## Why neko-rp

Most roleplay frontends either need a heavy browser/Electron stack or break the second you paste a multi-line prompt into a terminal. `neko-rp` keeps everything inside one fast Rust binary with real RP guardrails built in:

- **Offline first.** Your chats, characters, personas, scene memory, and lorebooks stay in `~/.config/neko-rp/` on your machine.
- **No more babysitting models.** Master Prompt presets, pinned scene memory, keyword lorebooks, and automatic context-window trimming keep local models coherent.
- **Hard anti-impersonation.** Stop sequences + live stream truncation stop the AI from hijacking your turn or writing dialogue for you.
- **Paste-safe composer.** Bracketed paste support means multi-line prompts paste cleanly without accidentally sending early or mangling newlines.
- **Actually fun to look at.** 48 animated ASCII corner pets that react to your cursor and generation state, plus 24 live-previewable themes.

## Features

Legend: ✅ shipped · 🚧 planned later

| Area | Status | What you get |
| ----- | ----- | ----- |
| Live token streaming | ✅ | Smooth token-by-token streaming with `Esc` / `Ctrl+X` cancellation and O(1) incremental `<think>` stripping. |
| Anti-impersonation guard | ✅ | Backend `stop` sequences + live stream truncation on `\n<user>:`, `\n<user_without_brackets>:`, `\nYou:`, and other group members. |
| Solo & Group Chat | ✅ | Run one-on-one scenes or multi-character group chats (`Smart`, `All`, `One` rotation) on a single local model. |
| Master Prompt presets | ✅ | `Fun & Vivid`, `Short & Punchy`, `Slow-Burn Story`, `Wild & Playful`, `Spicy (Smooth)`, or editable `Custom`. |
| Scene Memory (`/pin`) | ✅ | Pin facts into the system prompt so the bot never forgets key plot details across long chats. |
| Keyword Lorebook (`/lore`) | ✅ | Auto-injects world facts only when matching keywords appear in recent turns. |
| Smart context trimming | ✅ | Protects your system prompt, memory, and lorebook while summarizing dropped older turns. |
| Reply swipes | ✅ | `/retry` keeps previous takes—flip between them with `[` / `]` or `Alt+Left` / `Alt+Right`. |
| Per-character autosave | ✅ | Saves automatically to `~/.config/neko-rp/autosaves/` so you never lose a scene. |
| Paste-safe composer | ✅ | Bracketed paste, `Shift+Enter` newlines, `Ctrl+U`, `Ctrl+W`, `Ctrl+A`, `Ctrl+E`, and `Delete`. |
| In-app model installer | ✅ | Pull curated Ollama RP models right inside `/install` (or `[i]` in `/models`) with live progress and `Esc` cancel. |
| Optional Cloud API | ✅ | OpenAI, Gemini, OpenRouter, or Custom OpenAI-compatible endpoints via `/cloud` (with an honest reminder: *using online models will ruin the fun 😏*). |
| Pets & Themes | ✅ | 48 reactive ASCII corner pets (7 moods each) and 24 full-RGB themes with live preview. |
| macOS / Windows binaries | 🚧 | Works from source with Cargo; prebuilt releases are Linux `x86_64` for now. |

## Quick start

### One-line install (Linux `x86_64`)

Downloads the latest prebuilt binary straight into `~/.local/bin/neko-rp` (no Rust required). If no release exists yet, it falls back to building from source.

```bash
curl -fsSL https://raw.githubusercontent.com/rayzenium/neko-rp/main/install.sh | sh
```

### Build from source

```bash
git clone https://github.com/rayzenium/neko-rp.git
cd neko-rp
./install.sh
```

Or manually with Cargo:

```bash
cargo build --release
cp target/release/neko-rp ~/.local/bin/neko-rp
```

### Launch & CLI flags

| Command | What it does |
| ----- | ----- |
| `neko-rp` | Launch the main menu and interactive TUI |
| `neko-rp --scan` | Scan installed tools, running servers, and local `.gguf` files |
| `neko-rp --chars` | List saved characters |
| `neko-rp --version` | Print version |
| `neko-rp --help` | Show CLI usage |

## Supported backends

On startup, `neko-rp` probes local endpoints in parallel (`std::thread::scope`) and scans common model folders for `.gguf` files:

| Backend | Default detection | Notes |
| ----- | ----- | ----- |
| **Ollama** | `http://127.0.0.1:11434` / `ollama` CLI | Supports `/install` to pull models directly inside the TUI |
| **llama-server** | `http://127.0.0.1:8080` | Supports `dry_multiplier` |
| **LM Studio** | `http://127.0.0.1:1234` | OpenAI-compatible streaming |
| **KoboldCpp** | `http://127.0.0.1:5001` | Supports `dry_multiplier` |
| **llama-cli** | Local `.gguf` files (`~/models`, `~/Downloads`, etc.) | Auto-detects `ChatML`, `Llama3`, `Gemma`, and `Mistral` templates |
| **OpenAI-local** | Ports `8000`, `5000`, `1337` + custom endpoints | Works with any local OpenAI-compatible server |
| **Cloud API (optional)** | `/cloud` | OpenAI, Gemini, OpenRouter, or Custom (API key via config or env var) |

No local model yet? Run `/install` inside `neko-rp` to pull `llama3.2:3b`, `qwen2.5:3b`, `gemma2:2b`, `mistral:7b`, `qwen2.5:7b`, or `llama3.1:8b` via Ollama.

## Commands & keybindings

<details>
<summary><strong>Slash commands</strong></summary>

| Command | Description |
| ----- | ----- |
| `/menu` / `/home` | Back to main menu or character hub |
| `/group` | Open Group Chat builder |
| `/next [name]` | Have the next (or named) character chime in |
| `/pin <fact>` | Pin a fact to scene memory |
| `/memory` | View or remove pinned scene memory |
| `/lore` | Manage keyword lorebook (`/lore add k1,k2 :: fact`) |
| `/prompt` | Switch Master Prompt preset (or edit `Custom`) |
| `/theme` | Open the 24-theme picker with live preview |
| `/pet` | Open the 48-pet picker with live mood preview |
| `/models` | Pick active model (`[i]` install · `[c]` cloud · `[r]` rescan) |
| `/install` | Pull an offline Ollama RP model in-app |
| `/cloud` | Configure optional Cloud API |
| `/scan` | Rescan local servers and `.gguf` files |
| `/chars` / `/char new` | Manage characters |
| `/persona` | Manage your permanent User-Persona |
| `/sys` | Inspect the exact active system prompt |
| `/params` | View/tweak `temp`, `min_p`, `repeat`, `dry`, `max_tokens`, `ctx`, `reasoning` |
| `/retry` | Regenerate reply (keeps previous takes as swipes) |
| `/undo` | Remove the last message |
| `/save [name]` / `/load <name>` | Save or load a named session |
| `/clear` | Clear current chat, memory, and lore |
| `/help` / `/quit` | Show help or save and exit |

</details>

<details>
<summary><strong>Chat keybindings</strong></summary>

| Key | Action |
| ----- | ----- |
| `Enter` | Send message |
| `Shift+Enter` / `Alt+Enter` | Insert newline |
| `Esc` / `Ctrl+X` | Stop active generation (or return to menu when idle) |
| `[` / `]` (empty input) or `Alt+←` / `Alt+→` | Cycle reply swipes |
| `PageUp` / `PageDown` | Scroll transcript |
| `Tab` | Autocomplete slash commands |
| `Ctrl+U` / `Ctrl+W` | Clear to start / delete previous word |
| `Ctrl+A` / `Ctrl+E` | Jump cursor to start / end |
| `Ctrl+C` | Save session and quit |

</details>

## Architecture

```mermaid
flowchart LR
    UI["ratatui + crossterm UI<br/>(ui.rs, theme.rs, cat.rs)"] <--> APP["App state & loop<br/>(app.rs, main.rs)"]
    APP --> CHAR["Prompt builder<br/>(character.rs, config.rs)"]
    APP --> SCAN["Parallel scanner<br/>(models.rs)"]
    APP --> STREAM["Streaming client<br/>(client.rs)"]
    STREAM --> FILTER["StreamThinkFilter +<br/>Impersonation stopper (parser.rs)"]
    FILTER --> APP
    SCAN --> LOCAL["Ollama / llama.cpp /<br/>LM Studio / KoboldCpp"]
    STREAM --> LOCAL
    STREAM -. "optional" .-> CLOUD["Cloud API"]
```

<details>
<summary><strong>Repository layout</strong></summary>

| Path | Contents |
| ----- | ----- |
| `src/main.rs` | Entry point, CLI flags, panic-safe terminal setup, event/paste handling |
| `src/app.rs` | App state, slash commands, group turn logic, autosaves, pull/stream polling |
| `src/ui.rs` | TUI screens, modals, slash popup, word wrapping, cursor handling |
| `src/client.rs` | Reusable `ureq` client, SSE/NDJSON/CLI streaming, `stop` sequences, `ollama pull` |
| `src/models.rs` | Parallel localhost probing, `.gguf` discovery, installable model catalog |
| `src/parser.rs` | RP segment styling, paste normalization, `<think>` filter, impersonation cut |
| `src/character.rs` | Character cards, Master Prompt presets, solo/group system prompt assembly |
| `src/config.rs` | Config, sampling params, personas, lorebook, Cloud config, `PetKind` (48) |
| `src/cat.rs` | 7-mood animated ASCII art for all 48 pets + random menu cat logo generator |
| `src/theme.rs` | 24 full-RGB color palettes |
| `install.sh` | Linux prebuilt-first installer with source-build fallback |
| `.github/workflows/` | `ci.yml` (test/build) and `release.yml` (Linux `x86_64` tarball releases) |

</details>

## Pets & themes

<details>
<summary><strong>All 48 corner pets (<code>/pet</code>)</strong></summary>

Cat · Bunny · Fox · Frog · Owl · Ghost · Shiba · Axolotl · Penguin · Bat · Dragon · Slime · Duck · Hamster · Capybara · RedPanda · Jelly · Boba · Corgi · Seal · Hedgehog · Koala · Cardinal · Otter · Phoenix · Unicorn · Mimic · Mushroom · Star · Moth · Dino · Crab · Raccoon · Snail · Bee · Vampire · Pufferfish · Chameleon · Turtle · Cloud · Robot · Dumpling · Ferret · Deer · Butterfly · Penguin Emperor · Koi · Yeti

Every pet animates across 7 moods: **Idle** (with blinking), **Watching Left / Center / Right** (tracks your cursor while typing), **Thinking**, **Happy**, and **Sleepy**.

</details>

<details>
<summary><strong>All 24 themes (<code>/theme</code>)</strong></summary>

Warm Dark · Matcha · Sakura · Midnight · Amber CRT · Lavender · Gruvbox · Nord · Dracula · Tokyo Night · Catppuccin · Rose Pine · Everforest · Cyberpunk · Vaporwave · Espresso · Abyss · Autumn · Monochrome · Synthwave · Daydream · Dune · Terminal · Aurora

</details>

## Testing

```bash
cargo test
```

Runs 26 unit tests covering paste normalization, incremental `<think>` tag stripping, anti-impersonation detection (including bracket-stripped names), chat-template formatting, context-window trimming, all 48 pets × 7 moods, all 24 theme palettes, session name sanitization, and UI wrapping.

## FAQ

<details>
<summary><strong>Do I need an internet connection or API key?</strong></summary>

No. `neko-rp` is built for local offline models (Ollama, llama.cpp, LM Studio, KoboldCpp). Cloud API mode (`/cloud`) is completely optional.

</details>

<details>
<summary><strong>Where are my chats, characters, and settings stored?</strong></summary>

Everything lives locally in `~/.config/neko-rp/` (`config.json`, `personas.json`, `characters/`, `saves/`, and `autosaves/`).

</details>

<details>
<summary><strong>Why did the AI stop pretending to be me?</strong></summary>

`neko-rp` sends explicit backend `stop` sequences for your name (raw and stripped of brackets like `<>`), `You:`, and other group members—and also cuts the live stream immediately if a model ignores `stop`.

</details>

<details>
<summary><strong>Can I use my own custom Master Prompt rules?</strong></summary>

Yes. Open `/prompt`, select **Custom**, and press `e` to edit and save your own rules with `{user}` and `{char}` placeholders.

</details>

## License

`neko-rp` is licensed under the **MIT License**. See [LICENSE](LICENSE).
