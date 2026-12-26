use crate::config::SamplingParams;
use crate::models::{BackendKind, LocalModel};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Role {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: Role,
    pub content: String,
}

impl ChatMessage {
    pub fn role_str(&self) -> &'static str {
        match self.role {
            Role::System => "system",
            Role::User => "user",
            Role::Assistant => "assistant",
        }
    }
}

#[derive(Debug)]
pub enum StreamEvent {
    Token(String),
    Done,
    Cancelled,
    Error(String),
}

#[derive(Debug)]
pub enum PullEvent {
    Line(String),
    Done,
    Cancelled,
    Error(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatTemplate {
    ChatML,
    Llama3,
    Gemma,
    Mistral,
}

impl ChatTemplate {
    pub fn stop_token(self) -> &'static str {
        match self {
            ChatTemplate::ChatML => "<|im_end|>",
            ChatTemplate::Llama3 => "<|eot_id|>",
            ChatTemplate::Gemma => "<end_of_turn>",
            ChatTemplate::Mistral => "</s>",
        }
    }

    pub fn strip_tokens(self, text: &str) -> String {
        let mut s = text
            .replace("<|im_end|>", "")
            .replace("<|im_start|>", "")
            .replace("<|eot_id|>", "")
            .replace("<|end_of_text|>", "")
            .replace("<end_of_turn>", "")
            .replace("<start_of_turn>", "")
            .replace("</s>", "");
        if self == ChatTemplate::Mistral {
            s = s.replace("[INST]", "").replace("[/INST]", "");
        }
        s
    }
}

pub fn detect_chat_template(model_name: &str) -> ChatTemplate {
    let lc = model_name.to_lowercase();
    if lc.contains("llama-3") || lc.contains("llama3") || lc.contains("meta-llama") || lc.contains("hermes-3") {
        ChatTemplate::Llama3
    } else if lc.contains("gemma") {
        ChatTemplate::Gemma
    } else if lc.contains("mistral") || lc.contains("mixtral") || lc.contains("ministral") {
        ChatTemplate::Mistral
    } else {
        ChatTemplate::ChatML
    }
}

pub fn format_prompt_for_template(messages: &[ChatMessage], template: ChatTemplate) -> String {
    match template {
        ChatTemplate::ChatML => {
            let mut prompt = String::new();
            for m in messages {
                prompt.push_str("<|im_start|>");
                prompt.push_str(m.role_str());
                prompt.push('\n');
                prompt.push_str(&m.content);
                prompt.push_str("<|im_end|>\n");
            }
            prompt.push_str("<|im_start|>assistant\n");
            prompt
        }
        ChatTemplate::Llama3 => {
            let mut prompt = String::from("<|begin_of_text|>");
            for m in messages {
                prompt.push_str("<|start_header_id|>");
                prompt.push_str(m.role_str());
                prompt.push_str("<|end_header_id|>\n\n");
                prompt.push_str(&m.content);
                prompt.push_str("<|eot_id|>");
            }
            prompt.push_str("<|start_header_id|>assistant<|end_header_id|>\n\n");
            prompt
        }
        ChatTemplate::Gemma => {
            let mut prompt = String::new();
            let mut sys_prefix = String::new();
            let mut first_user = true;
            for m in messages {
                match m.role {
                    Role::System => {
                        if !sys_prefix.is_empty() {
                            sys_prefix.push_str("\n\n");
                        }
                        sys_prefix.push_str(&m.content);
                    }
                    Role::User => {
                        prompt.push_str("<start_of_turn>user\n");
                        if first_user && !sys_prefix.is_empty() {
                            prompt.push_str(&sys_prefix);
                            prompt.push_str("\n\n");
                            first_user = false;
                        }
                        prompt.push_str(&m.content);
                        prompt.push_str("<end_of_turn>\n");
                    }
                    Role::Assistant => {
                        prompt.push_str("<start_of_turn>model\n");
                        prompt.push_str(&m.content);
                        prompt.push_str("<end_of_turn>\n");
                    }
                }
            }
            if first_user && !sys_prefix.is_empty() {
                prompt.push_str("<start_of_turn>user\n");
                prompt.push_str(&sys_prefix);
                prompt.push_str("<end_of_turn>\n");
            }
            prompt.push_str("<start_of_turn>model\n");
            prompt
        }
        ChatTemplate::Mistral => {
            let mut prompt = String::from("<s>");
            let mut sys_prefix = String::new();
            let mut first_user = true;
            for m in messages {
                match m.role {
                    Role::System => {
                        if !sys_prefix.is_empty() {
                            sys_prefix.push_str("\n\n");
                        }
                        sys_prefix.push_str(&m.content);
                    }
                    Role::User => {
                        prompt.push_str("[INST] ");
                        if first_user && !sys_prefix.is_empty() {
                            prompt.push_str(&sys_prefix);
                            prompt.push_str("\n\n");
                            first_user = false;
                        }
                        prompt.push_str(&m.content);
                        prompt.push_str(" [/INST]");
                    }
                    Role::Assistant => {
                        prompt.push(' ');
                        prompt.push_str(&m.content);
                        prompt.push_str("</s>");
                    }
                }
            }
            if first_user && !sys_prefix.is_empty() {
                prompt.push_str("[INST] ");
                prompt.push_str(&sys_prefix);
                prompt.push_str(" [/INST]");
            }
            prompt
        }
    }
}

fn estimate_tokens(text: &str) -> usize {
    ((text.chars().count() as f64) / 3.5).ceil() as usize + 6
}

fn compact_snippet(text: &str, max_chars: usize) -> String {
    let one_line: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() <= max_chars {
        one_line
    } else {
        let mut s: String = one_line.chars().take(max_chars.saturating_sub(1)).collect();
        s.push('…');
        s
    }
}

/// Ensures the system prompt + scene memory + lorebook are NEVER truncated by local LLM context limits.
pub fn trim_messages_for_context(
    messages: &[ChatMessage],
    context_size: u32,
    max_tokens: u32,
) -> Vec<ChatMessage> {
    if messages.is_empty() {
        return Vec::new();
    }

    let (system_msgs, conv_msgs): (Vec<&ChatMessage>, Vec<&ChatMessage>) =
        messages.iter().partition(|m| m.role == Role::System);

    let budget = (context_size as usize)
        .saturating_sub(max_tokens as usize)
        .saturating_sub(128)
        .max(256);

    let system_cost: usize = system_msgs.iter().map(|m| estimate_tokens(&m.content)).sum();
    let recap_reserve = 220usize;
    let conv_budget = budget.saturating_sub(system_cost);

    let total_conv_cost: usize = conv_msgs.iter().map(|m| estimate_tokens(&m.content)).sum();
    if total_conv_cost <= conv_budget {
        return messages.to_vec();
    }

    let keep_budget = conv_budget.saturating_sub(recap_reserve).max(160);
    let mut kept_rev: Vec<&ChatMessage> = Vec::new();
    let mut used = 0usize;

    for msg in conv_msgs.iter().rev() {
        let cost = estimate_tokens(&msg.content);
        if !kept_rev.is_empty() && used + cost > keep_budget {
            break;
        }
        kept_rev.push(msg);
        used += cost;
    }

    let dropped_count = conv_msgs.len().saturating_sub(kept_rev.len());
    let mut out: Vec<ChatMessage> = system_msgs.into_iter().cloned().collect();

    if dropped_count > 0 {
        let dropped = &conv_msgs[..dropped_count];
        let mut recap_lines = Vec::new();
        let mut recap_chars = 0usize;
        let max_recap_chars = 650usize;
        for m in dropped {
            let who = match m.role {
                Role::User => "User",
                Role::Assistant => "Reply",
                Role::System => "Note",
            };
            let line = format!("- {}: {}", who, compact_snippet(&m.content, 90));
            if recap_chars + line.len() > max_recap_chars {
                recap_lines.push("- (...more earlier turns omitted...)".to_string());
                break;
            }
            recap_chars += line.len() + 1;
            recap_lines.push(line);
        }
        out.push(ChatMessage {
            role: Role::System,
            content: format!(
                "EARLIER IN THIS CONVERSATION (stay consistent with these events):\n{}",
                recap_lines.join("\n")
            ),
        });
    }

    for msg in kept_rev.into_iter().rev() {
        out.push(msg.clone());
    }
    out
}


pub fn build_stop_sequences(forbidden_speakers: &[String]) -> Vec<String> {
    let mut stops = Vec::new();
    for name in forbidden_speakers {
        let s = format!("\n{}:", name);
        if !stops.contains(&s) {
            stops.push(s);
        }
        if stops.len() >= 4 {
            break;
        }
    }
    stops
}

pub fn send_chat_stream(
    model: &LocalModel,
    messages: &[ChatMessage],
    params: &SamplingParams,
    api_key: Option<&str>,
    stop_sequences: &[String],
    cancel: Arc<AtomicBool>,
    tx: Sender<StreamEvent>,
) {
    let trimmed_messages =
        trim_messages_for_context(messages, params.context_size, params.max_tokens);
    let result = match model.backend {
        BackendKind::Ollama => {
            stream_ollama(model, &trimmed_messages, params, stop_sequences, &cancel, &tx)
        }
        BackendKind::LlamaCppServer
        | BackendKind::LmStudio
        | BackendKind::KoboldCpp
        | BackendKind::OpenAiCompat
        | BackendKind::Cloud => {
            stream_openai_compat(model, &trimmed_messages, params, api_key, stop_sequences, &cancel, &tx)
        }
        BackendKind::LlamaCppCli => {
            stream_llama_cli(model, &trimmed_messages, params, stop_sequences, &cancel, &tx)
        }
    };

    match result {
        Ok(true) => {
            let _ = tx.send(StreamEvent::Cancelled);
        }
        Ok(false) => {
            let _ = tx.send(StreamEvent::Done);
        }
        Err(err) => {
            let _ = tx.send(StreamEvent::Error(err));
        }
    }
}

fn stream_agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(8))
            .timeout_read(Duration::from_secs(180))
            .timeout_write(Duration::from_secs(10))
            .build()
    })
}

fn stream_ollama(
    model: &LocalModel,
    messages: &[ChatMessage],
    params: &SamplingParams,
    stop_sequences: &[String],
    cancel: &AtomicBool,
    tx: &Sender<StreamEvent>,
) -> Result<bool, String> {
    let url = format!("{}/api/chat", model.endpoint.trim_end_matches('/'));
    let msg_json: Vec<serde_json::Value> = messages
        .iter()
        .map(|m| json!({ "role": m.role_str(), "content": m.content }))
        .collect();

    let mut body = json!({
        "model": model.name,
        "messages": msg_json,
        "stream": true,
        "options": {
            "temperature": params.temperature,
            "min_p": params.min_p,
            "repeat_penalty": params.repeat_penalty,
            "num_predict": params.max_tokens,
            "num_ctx": params.context_size
        }
    });
    if params.reasoning_off {
        body["think"] = json!(false);
    }
    if !stop_sequences.is_empty() {
        body["options"]["stop"] = json!(stop_sequences);
    }

    let resp = stream_agent()
        .post(&url)
        .set("Content-Type", "application/json")
        .send_json(body)
        .map_err(|e| format!("Ollama request failed: {}", e))?;

    let reader = BufReader::new(resp.into_reader());
    for line in reader.lines() {
        if cancel.load(Ordering::Relaxed) {
            return Ok(true);
        }
        let line = line.map_err(|e| format!("Read error: {}", e))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let val: serde_json::Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if let Some(err) = val.get("error").and_then(|v| v.as_str()) {
            return Err(format!("Ollama error: {}", err));
        }
        if let Some(chunk) = val.pointer("/message/content").and_then(|v| v.as_str()) {
            if !chunk.is_empty() {
                if tx.send(StreamEvent::Token(chunk.to_string())).is_err() {
                    return Ok(true);
                }
            }
        }
        if val.get("done").and_then(|v| v.as_bool()).unwrap_or(false) {
            break;
        }
    }
    Ok(false)
}

fn stream_openai_compat(
    model: &LocalModel,
    messages: &[ChatMessage],
    params: &SamplingParams,
    api_key: Option<&str>,
    stop_sequences: &[String],
    cancel: &AtomicBool,
    tx: &Sender<StreamEvent>,
) -> Result<bool, String> {
    let base = model.endpoint.trim_end_matches('/');
    let url = if base.ends_with("/v1") || base.ends_with("/openai") {
        format!("{}/chat/completions", base)
    } else {
        format!("{}/v1/chat/completions", base)
    };
    let msg_json: Vec<serde_json::Value> = messages
        .iter()
        .map(|m| json!({ "role": m.role_str(), "content": m.content }))
        .collect();

    let mut body = json!({
        "model": model.name,
        "messages": msg_json,
        "stream": true,
        "temperature": params.temperature,
        "max_tokens": params.max_tokens
    });
    if model.backend != BackendKind::Cloud {
        body["min_p"] = json!(params.min_p);
        body["repeat_penalty"] = json!(params.repeat_penalty);
    }
    if !stop_sequences.is_empty() {
        body["stop"] = json!(stop_sequences);
    }
    if params.dry_multiplier > 0.0
        && matches!(model.backend, BackendKind::LlamaCppServer | BackendKind::KoboldCpp)
    {
        body["dry_multiplier"] = json!(params.dry_multiplier);
    }

    let mut req = stream_agent()
        .post(&url)
        .set("Content-Type", "application/json");
    if let Some(key) = api_key {
        let trimmed = key.trim();
        if !trimmed.is_empty() {
            req = req.set("Authorization", &format!("Bearer {}", trimmed));
        }
    }
    let resp = req
        .send_json(body)
        .map_err(|e| format!("{} request failed: {}", model.backend.label(), e))?;

    let reader = BufReader::new(resp.into_reader());
    for line in reader.lines() {
        if cancel.load(Ordering::Relaxed) {
            return Ok(true);
        }
        let line = line.map_err(|e| format!("Read error: {}", e))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let data = match trimmed.strip_prefix("data:") {
            Some(d) => d.trim(),
            None => continue,
        };
        if data == "[DONE]" {
            break;
        }
        let val: serde_json::Value = match serde_json::from_str(data) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if let Some(chunk) = val
            .pointer("/choices/0/delta/content")
            .and_then(|v| v.as_str())
        {
            if !chunk.is_empty() {
                if tx.send(StreamEvent::Token(chunk.to_string())).is_err() {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

fn stream_llama_cli(
    model: &LocalModel,
    messages: &[ChatMessage],
    params: &SamplingParams,
    stop_sequences: &[String],
    cancel: &AtomicBool,
    tx: &Sender<StreamEvent>,
) -> Result<bool, String> {
    let (bin, gguf_path) = model
        .endpoint
        .split_once("::")
        .ok_or_else(|| "Invalid llama-cli endpoint format".to_string())?;

    let template = detect_chat_template(&model.name);
    let prompt = format_prompt_for_template(messages, template);

    let mut cmd = Command::new(bin);
    cmd.arg("-m")
        .arg(gguf_path)
        .arg("-p")
        .arg(&prompt)
        .arg("-n")
        .arg(params.max_tokens.to_string())
        .arg("-c")
        .arg(params.context_size.to_string())
        .arg("--temp")
        .arg(format!("{:.2}", params.temperature))
        .arg("--min-p")
        .arg(format!("{:.2}", params.min_p))
        .arg("--repeat-penalty")
        .arg(format!("{:.2}", params.repeat_penalty))
        .arg("--dry-multiplier")
        .arg(format!("{:.2}", params.dry_multiplier))
        .arg("--no-display-prompt")
        .arg("-r")
        .arg(template.stop_token())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    if params.reasoning_off {
        cmd.arg("--reasoning").arg("off");
    }
    for s in stop_sequences {
        cmd.arg("-r").arg(s);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to spawn {}: {}", bin, e))?;

    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| "Failed to capture llama-cli stdout".to_string())?;

    let mut buf = [0u8; 256];
    let mut pending = Vec::new();
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(true);
        }
        match stdout.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                pending.extend_from_slice(&buf[..n]);
                match std::str::from_utf8(&pending) {
                    Ok(s) => {
                        let cleaned = template.strip_tokens(s);
                        if !cleaned.is_empty() {
                            if tx.send(StreamEvent::Token(cleaned)).is_err() {
                                let _ = child.kill();
                                let _ = child.wait();
                                return Ok(true);
                            }
                        }
                        pending.clear();
                    }
                    Err(e) => {
                        let valid_up_to = e.valid_up_to();
                        if valid_up_to > 0 {
                            let s = String::from_utf8_lossy(&pending[..valid_up_to]).to_string();
                            let cleaned = template.strip_tokens(&s);
                            if !cleaned.is_empty() {
                                if tx.send(StreamEvent::Token(cleaned)).is_err() {
                                    let _ = child.kill();
                                    let _ = child.wait();
                                    return Ok(true);
                                }
                            }
                            pending.drain(..valid_up_to);
                        }
                    }
                }
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("llama-cli read error: {}", e));
            }
        }
    }

    let _ = child.wait();
    Ok(false)
}


pub fn run_ollama_pull(model_name: String, cancel: Arc<AtomicBool>, tx: Sender<PullEvent>) {
    let mut child = match Command::new("ollama")
        .arg("pull")
        .arg(&model_name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            let _ = tx.send(PullEvent::Error(format!("Failed to run ollama pull: {}", e)));
            return;
        }
    };

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let tx_err = tx.clone();

    let stderr_handle = stderr.map(|err_pipe| {
        std::thread::spawn(move || {
            let mut reader = BufReader::new(err_pipe);
            let mut buf = [0u8; 256];
            let mut line = String::new();
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 {
                    break;
                }
                for &b in &buf[..n] {
                    if b == b'\n' || b == b'\r' {
                        let cleaned = strip_ansi_simple(&line);
                        if !cleaned.is_empty() {
                            let _ = tx_err.send(PullEvent::Line(cleaned));
                        }
                        line.clear();
                    } else {
                        line.push(b as char);
                    }
                }
            }
            let cleaned = strip_ansi_simple(&line);
            if !cleaned.is_empty() {
                let _ = tx_err.send(PullEvent::Line(cleaned));
            }
        })
    });

    let mut cancelled = false;
    if let Some(out_pipe) = stdout {
        let mut reader = BufReader::new(out_pipe);
        let mut buf = [0u8; 256];
        let mut line = String::new();
        loop {
            if cancel.load(Ordering::Relaxed) {
                cancelled = true;
                let _ = child.kill();
                break;
            }
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    for &b in &buf[..n] {
                        if b == b'\n' || b == b'\r' {
                            let cleaned = strip_ansi_simple(&line);
                            if !cleaned.is_empty() {
                                let _ = tx.send(PullEvent::Line(cleaned));
                            }
                            line.clear();
                        } else {
                            line.push(b as char);
                        }
                    }
                }
                Err(_) => break,
            }
        }
        let cleaned = strip_ansi_simple(&line);
        if !cleaned.is_empty() && !cancelled {
            let _ = tx.send(PullEvent::Line(cleaned));
        }
    }

    let status = child.wait();
    if let Some(h) = stderr_handle {
        let _ = h.join();
    }

    if cancelled || cancel.load(Ordering::Relaxed) {
        let _ = tx.send(PullEvent::Cancelled);
        return;
    }

    match status {
        Ok(s) if s.success() => {
            let _ = tx.send(PullEvent::Done);
        }
        Ok(s) => {
            let _ = tx.send(PullEvent::Error(format!(
                "ollama pull exited with status {}",
                s.code().unwrap_or(-1)
            )));
        }
        Err(e) => {
            let _ = tx.send(PullEvent::Error(format!("Wait error: {}", e)));
        }
    }
}

fn strip_ansi_simple(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            for next in chars.by_ref() {
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
        } else if !ch.is_control() {
            out.push(ch);
        }
    }
    out.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_chat_templates_from_model_name() {
        assert_eq!(detect_chat_template("Meta-Llama-3.1-8B.gguf"), ChatTemplate::Llama3);
        assert_eq!(detect_chat_template("gemma-2-9b-it.gguf"), ChatTemplate::Gemma);
        assert_eq!(detect_chat_template("Mistral-Nemo-12B.gguf"), ChatTemplate::Mistral);
        assert_eq!(detect_chat_template("Qwen2.5-7B-Instruct.gguf"), ChatTemplate::ChatML);
    }

    #[test]
    fn formats_all_templates_correctly() {
        let msgs = vec![
            ChatMessage { role: Role::System, content: "Be Miso.".into() },
            ChatMessage { role: Role::User, content: "Hey!".into() },
        ];
        assert!(format_prompt_for_template(&msgs, ChatTemplate::ChatML)
            .ends_with("<|im_start|>assistant\n"));
        assert!(format_prompt_for_template(&msgs, ChatTemplate::Llama3)
            .contains("<|start_header_id|>system<|end_header_id|>"));
        assert!(format_prompt_for_template(&msgs, ChatTemplate::Gemma)
            .ends_with("<start_of_turn>model\n"));
        assert!(format_prompt_for_template(&msgs, ChatTemplate::Mistral)
            .contains("[INST] Be Miso.\n\nHey! [/INST]"));
    }

    #[test]
    fn trim_preserves_system_and_summarizes_dropped_turns() {
        let mut msgs = vec![ChatMessage {
            role: Role::System,
            content: "You are Miso.".into(),
        }];
        for i in 0..20 {
            msgs.push(ChatMessage {
                role: if i % 2 == 0 { Role::User } else { Role::Assistant },
                content: format!("Turn {} — {}", i, "a".repeat(250)),
            });
        }
        let trimmed = trim_messages_for_context(&msgs, 1024, 256);
        assert_eq!(trimmed[0].role, Role::System);
        assert_eq!(trimmed[0].content, "You are Miso.");
        assert!(trimmed.iter().any(|m| m.content.contains("EARLIER IN THIS CONVERSATION")));
        assert!(trimmed.last().unwrap().content.contains("Turn 19"));
    }
}
