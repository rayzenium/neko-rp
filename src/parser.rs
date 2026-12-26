#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RpSegment {
    Speaker(String),
    Dialogue(String),
    Action(String),
    Plain(String),
}

/// Incremental O(1)-per-chunk filter that strips `<think>...</think>` reasoning blocks
/// during live streaming without re-scanning the entire message buffer on every frame.
#[derive(Debug, Default)]
pub struct StreamThinkFilter {
    in_think: bool,
    tag_buf: String,
    started: bool,
}

impl StreamThinkFilter {
    pub fn reset(&mut self) {
        self.in_think = false;
        self.tag_buf.clear();
        self.started = false;
    }

    pub fn push_chunk(&mut self, chunk: &str, enabled: bool) -> String {
        if !enabled {
            return chunk
                .replace("<|im_end|>", "")
                .replace("<|im_start|>", "");
        }
        let mut out = String::with_capacity(chunk.len());
        let cleaned = chunk.replace("<|im_end|>", "").replace("<|im_start|>", "");

        for ch in cleaned.chars() {
            if self.tag_buf.is_empty() && ch != '<' {
                if !self.in_think {
                    if !self.started && ch == '\n' {
                        continue;
                    }
                    self.started = true;
                    out.push(ch);
                }
                continue;
            }

            self.tag_buf.push(ch);
            if self.in_think {
                if "</think>".starts_with(&self.tag_buf) {
                    if self.tag_buf == "</think>" {
                        self.in_think = false;
                        self.tag_buf.clear();
                    }
                } else {
                    self.tag_buf.clear();
                    if ch == '<' {
                        self.tag_buf.push(ch);
                    }
                }
            } else if "<think>".starts_with(&self.tag_buf) {
                if self.tag_buf == "<think>" {
                    self.in_think = true;
                    self.tag_buf.clear();
                }
            } else {
                // Not a <think> tag — flush literal chars
                if !self.started {
                    let trimmed = self.tag_buf.trim_start_matches('\n');
                    if !trimmed.is_empty() {
                        self.started = true;
                        out.push_str(trimmed);
                    }
                } else {
                    out.push_str(&self.tag_buf);
                }
                self.tag_buf.clear();
            }
        }
        out
    }

    pub fn flush(&mut self) -> String {
        if self.in_think || self.tag_buf.is_empty() {
            self.tag_buf.clear();
            return String::new();
        }
        std::mem::take(&mut self.tag_buf)
    }
}

/// Normalizes pasted text from terminal bracketed paste so newlines never trigger
/// accidental submits or garbled `\r` characters, and strips stray control bytes.
pub fn normalize_pasted_text(raw: &str, allow_newlines: bool) -> String {
    let unified = raw.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = String::with_capacity(unified.len());
    for ch in unified.chars() {
        match ch {
            '\n' => {
                if allow_newlines {
                    out.push('\n');
                } else if !out.ends_with(' ') && !out.is_empty() {
                    out.push(' ');
                }
            }
            '\t' => out.push_str("  "),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    if allow_newlines {
        out
    } else {
        out.trim().to_string()
    }
}

/// Strips `<think>...</think>` reasoning blocks (including unclosed trailing `<think>`).

/// Builds the list of speaker names the AI is never allowed to write turns for
/// (the user's raw & bracket-stripped name, generic user aliases, and other group members).
pub fn build_forbidden_speakers(user_name: &str, other_chars: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut push_unique = |raw: &str| {
        let t = raw.trim();
        if t.is_empty() {
            return;
        }
        if !out.iter().any(|existing: &String| existing.eq_ignore_ascii_case(t)) {
            out.push(t.to_string());
        }
    };

    let strip_brackets = |s: &str| -> String {
        s.chars()
            .filter(|c| !matches!(c, '<' | '>' | '[' | ']' | '(' | ')'))
            .collect::<String>()
            .trim()
            .to_string()
    };

    push_unique(user_name);
    let clean_user = strip_brackets(user_name);
    push_unique(&clean_user);

    for other in other_chars {
        push_unique(other);
        let clean_other = strip_brackets(other);
        push_unique(&clean_other);
    }

    push_unique("User");
    push_unique("You");
    out
}

/// Scans `text` for a new line where the model starts writing a turn as one of
/// `forbidden_speakers` (e.g. `\nRayzen:`, `\n<Rayzen>:`, `\n**Rayzen:**`, `\nYou:`).
/// Returns the byte index where the output should be truncated (right before the newline).
pub fn find_impersonation_cut(text: &str, forbidden_speakers: &[String]) -> Option<usize> {
    if forbidden_speakers.is_empty() {
        return None;
    }

    let mut pos = 0usize;
    let mut first_line = true;
    for raw_line in text.split('\n') {
        let line_start = pos;
        pos += raw_line.len() + 1;

        if first_line {
            first_line = false;
            continue;
        }

        let trimmed = raw_line
            .trim_start_matches(|c: char| c.is_whitespace() || c == '│' || c == '>' || c == '-' || c == '•');
        // Strip optional bold/angle wrapper before speaker label
        let candidate = trimmed
            .trim_start_matches('*')
            .trim_start_matches('<')
            .trim_start_matches('[');

        for name in forbidden_speakers {
            if candidate.len() <= name.len() {
                continue;
            }
            let prefix = match candidate.get(..name.len()) {
                Some(p) => p,
                None => continue,
            };
            if !prefix.eq_ignore_ascii_case(name) {
                continue;
            }
            let after = candidate[name.len()..]
                .trim_start_matches('>')
                .trim_start_matches(']')
                .trim_start_matches('*')
                .trim_start_matches(' ');
            if after.starts_with(':') {
                // Cut right before the impersonation line, stripping trailing whitespace/newlines
                let cut = text[..line_start].trim_end().len();
                return Some(cut);
            }
        }
    }
    None
}

/// Truncates any impersonated follow-up turn from a model reply.
pub fn truncate_impersonation(text: &str, forbidden_speakers: &[String]) -> String {
    if let Some(cut) = find_impersonation_cut(text, forbidden_speakers) {
        text[..cut].to_string()
    } else {
        text.to_string()
    }
}

#[cfg(test)]
pub fn strip_think_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find("<think>") {
        out.push_str(&rest[..start]);
        let after_start = &rest[start + "<think>".len()..];
        if let Some(end) = after_start.find("</think>") {
            rest = &after_start[end + "</think>".len()..];
        } else {
            return out.trim_start().to_string();
        }
    }
    out.push_str(rest);
    out.replace("<|im_end|>", "")
        .replace("<|im_start|>", "")
        .trim_start_matches('\n')
        .to_string()
}

/// Parses a roleplay line into styled segments.
pub fn parse_rp_segments(input: &str, expected_speaker: Option<&str>) -> Vec<RpSegment> {
    let mut segments = Vec::new();
    let trimmed = input.trim_start();
    let mut rest = trimmed;

    if let Some(colon_idx) = trimmed.find(':') {
        let candidate = trimmed[..colon_idx].trim();
        let is_reasonable_name = !candidate.is_empty()
            && candidate.len() <= 32
            && !candidate.contains('*')
            && !candidate.contains('"')
            && !candidate.contains('\n');
        let matches_expected = expected_speaker
            .map(|s| s.eq_ignore_ascii_case(candidate))
            .unwrap_or(false);
        if is_reasonable_name && (matches_expected || candidate.split_whitespace().count() <= 3) {
            segments.push(RpSegment::Speaker(format!("{}:", candidate)));
            rest = trimmed[colon_idx + 1..].trim_start();
            if !rest.is_empty() {
                segments.push(RpSegment::Plain(" ".to_string()));
            }
        }
    }

    let mut chars = rest.char_indices().peekable();
    let mut buf = String::new();
    let mut in_action = false;
    let mut in_quote = false;

    while let Some((_i, ch)) = chars.next() {
        if ch == '*' && !in_quote {
            if in_action {
                buf.push('*');
                segments.push(RpSegment::Action(std::mem::take(&mut buf)));
                in_action = false;
            } else {
                if !buf.is_empty() {
                    segments.push(RpSegment::Plain(std::mem::take(&mut buf)));
                }
                buf.push('*');
                in_action = true;
            }
        } else if ch == '"' && !in_action {
            if in_quote {
                buf.push('"');
                segments.push(RpSegment::Dialogue(std::mem::take(&mut buf)));
                in_quote = false;
            } else {
                if !buf.is_empty() {
                    segments.push(RpSegment::Plain(std::mem::take(&mut buf)));
                }
                buf.push('"');
                in_quote = true;
            }
        } else {
            buf.push(ch);
        }
    }

    if !buf.is_empty() {
        if in_action {
            segments.push(RpSegment::Action(buf));
        } else if in_quote {
            segments.push(RpSegment::Dialogue(buf));
        } else {
            segments.push(RpSegment::Plain(buf));
        }
    }

    segments
}

/// Ensures displayed assistant replies have the `{character_name}: ` prefix.
pub fn ensure_speaker_prefix(text: &str, character_name: &str) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let expected = format!("{}:", character_name);
    if trimmed
        .to_lowercase()
        .starts_with(&expected.to_lowercase())
    {
        trimmed.to_string()
    } else {
        format!("{}: {}", character_name, trimmed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_speaker_dialogue_and_action() {
        let segs = parse_rp_segments(
            "Miso: \"Hey there.\" *waves a tiny flag*",
            Some("Miso"),
        );
        assert_eq!(segs[0], RpSegment::Speaker("Miso:".into()));
        assert!(segs.contains(&RpSegment::Dialogue("\"Hey there.\"".into())));
        assert!(segs.contains(&RpSegment::Action("*waves a tiny flag*".into())));
    }

    #[test]
    fn ensures_prefix_when_missing() {
        assert_eq!(
            ensure_speaker_prefix("\"Hi!\" *smiles*", "Miso"),
            "Miso: \"Hi!\" *smiles*"
        );
        assert_eq!(
            ensure_speaker_prefix("Miso: \"Hi!\" *smiles*", "Miso"),
            "Miso: \"Hi!\" *smiles*"
        );
    }

    #[test]
    fn normalizes_pasted_newlines_and_control_chars() {
        assert_eq!(
            normalize_pasted_text("line1\r\nline2\rline3\x07\tend", true),
            "line1\nline2\nline3  end"
        );
        assert_eq!(
            normalize_pasted_text("hello\r\nworld\n", false),
            "hello world"
        );
    }

    #[test]
    fn strips_think_tags_cleanly() {
        assert_eq!(
            strip_think_tags("<think>hmm let me plan</think>\nMiso: \"Boo!\""),
            "Miso: \"Boo!\""
        );
        assert_eq!(strip_think_tags("<think>still thinking..."), "");
    }

    #[test]
    fn stream_think_filter_handles_split_tags_incrementally() {
        let mut f = StreamThinkFilter::default();
        let mut out = String::new();
        for chunk in ["<thi", "nk>secret plan", "</thi", "nk>\nMiso: \"Yo!\" <3"] {
            out.push_str(&f.push_chunk(chunk, true));
        }
        out.push_str(&f.flush());
        assert_eq!(out, "Miso: \"Yo!\" <3");
    }

    #[test]
    fn detects_and_cuts_user_impersonation_with_or_without_brackets() {
        let forbidden = build_forbidden_speakers("<Rayzen>", &[]);
        let raw = "Therapist: \"Take your time.\"\n\nRayzen: *Stares at hands* I feel anxious.\n\nTherapist: \"Valid.\"";
        let cut = truncate_impersonation(raw, &forbidden);
        assert_eq!(cut, "Therapist: \"Take your time.\"");

        let raw_angled = "Therapist: \"Good point.\"\n<Rayzen>: \"Yeah, maybe.\"";
        assert_eq!(
            truncate_impersonation(raw_angled, &forbidden),
            "Therapist: \"Good point.\""
        );

        let raw_bold = "Therapist: \"Go for it.\"\n**Rayzen:** \"Okay.\"";
        assert_eq!(
            truncate_impersonation(raw_bold, &forbidden),
            "Therapist: \"Go for it.\""
        );
    }

    #[test]
    fn does_not_cut_when_user_is_merely_mentioned() {
        let forbidden = build_forbidden_speakers("Rayzen", &[]);
        let raw = "Therapist: \"Rayzen, take a breath.\"\n*smiles warmly at Rayzen*";
        assert_eq!(truncate_impersonation(raw, &forbidden), raw);
    }
}
