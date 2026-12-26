use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackendKind {
    Ollama,
    LlamaCppServer,
    LlamaCppCli,
    LmStudio,
    KoboldCpp,
    OpenAiCompat,
    Cloud,
}

impl BackendKind {
    pub fn label(&self) -> &'static str {
        match self {
            BackendKind::Ollama => "Ollama",
            BackendKind::LlamaCppServer => "llama-server",
            BackendKind::LlamaCppCli => "llama-cli",
            BackendKind::LmStudio => "LM Studio",
            BackendKind::KoboldCpp => "KoboldCpp",
            BackendKind::OpenAiCompat => "OpenAI-Local",
            BackendKind::Cloud => "Cloud API",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalModel {
    pub id: String,
    pub name: String,
    pub backend: BackendKind,
    pub endpoint: String,
    pub size_display: String,
    pub detail: String,
}

#[derive(Debug, Clone, Copy)]
pub struct InstallableModel {
    pub id: &'static str,
    pub size: &'static str,
    pub desc: &'static str,
}

pub const INSTALLABLE_OLLAMA_MODELS: &[InstallableModel] = &[
    InstallableModel {
        id: "llama3.2:3b",
        size: "~2.0 GB",
        desc: "Fast, expressive, great on low-RAM laptops",
    },
    InstallableModel {
        id: "qwen2.5:3b",
        size: "~1.9 GB",
        desc: "Sharp banter & strong instruction following",
    },
    InstallableModel {
        id: "gemma2:2b",
        size: "~1.6 GB",
        desc: "Lightest & snappy for quick RP scenes",
    },
    InstallableModel {
        id: "mistral:7b",
        size: "~4.1 GB",
        desc: "Classic creative RP tone & strong voice",
    },
    InstallableModel {
        id: "qwen2.5:7b",
        size: "~4.7 GB",
        desc: "High coherence, great memory for long scenes",
    },
    InstallableModel {
        id: "llama3.1:8b",
        size: "~4.9 GB",
        desc: "Rich, natural prose & strong roleplay style",
    },
];

#[derive(Debug, Clone, Default)]
pub struct ScanReport {
    pub installed_tools: Vec<String>,
    pub models: Vec<LocalModel>,
    pub warnings: Vec<String>,
    pub ollama_installed: bool,
}

fn fast_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_millis(250))
        .timeout_read(Duration::from_millis(900))
        .timeout_write(Duration::from_millis(500))
        .build()
}

pub fn command_exists(bin: &str) -> bool {
    let path_var = match std::env::var_os("PATH") {
        Some(p) => p,
        None => return false,
    };
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(bin);
        if candidate.is_file() {
            return true;
        }
        #[cfg(windows)]
        {
            let exe = dir.join(format!("{}.exe", bin));
            if exe.is_file() {
                return true;
            }
        }
    }
    false
}

fn format_bytes(bytes: u64) -> String {
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    if bytes as f64 >= GIB {
        format!("{:.1} GB", bytes as f64 / GIB)
    } else if bytes as f64 >= MIB {
        format!("{:.0} MB", bytes as f64 / MIB)
    } else if bytes > 0 {
        format!("{} B", bytes)
    } else {
        "—".to_string()
    }
}

fn find_llama_cli_bin() -> Option<String> {
    for bin in ["llama-cli", "llama-completion", "main"] {
        if command_exists(bin) {
            return Some(bin.to_string());
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let candidates = [
            format!("{}/llama.cpp/build/bin/llama-cli", home),
            format!("{}/llama.cpp/llama-cli", home),
            format!("{}/llama.cpp/build/bin/main", home),
            format!("{}/llama.cpp/main", home),
        ];
        for c in candidates {
            if Path::new(&c).is_file() {
                return Some(c);
            }
        }
    }
    None
}

fn collect_gguf_files(dir: &Path, depth: usize, max_depth: usize, out: &mut Vec<PathBuf>) {
    if depth > max_depth || !dir.is_dir() {
        return;
    }
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            if name == ".git" || name == "target" || name == "node_modules" {
                continue;
            }
            collect_gguf_files(&path, depth + 1, max_depth, out);
        } else if path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.eq_ignore_ascii_case("gguf"))
            .unwrap_or(false)
        {
            out.push(path);
        }
    }
}

fn probe_ollama_http(agent: &ureq::Agent, out: &mut Vec<LocalModel>) -> bool {
    let url = "http://127.0.0.1:11434/api/tags";
    let resp = match agent.get(url).call() {
        Ok(r) => r,
        Err(_) => return false,
    };
    let json: serde_json::Value = match resp.into_json() {
        Ok(v) => v,
        Err(_) => return false,
    };
    if let Some(arr) = json.get("models").and_then(|v| v.as_array()) {
        for item in arr {
            let name = match item.get("name").and_then(|v| v.as_str()) {
                Some(n) => n.to_string(),
                None => continue,
            };
            let size = item.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
            let quant = item
                .pointer("/details/quantization_level")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let param = item
                .pointer("/details/parameter_size")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let detail = [param, quant]
                .iter()
                .filter(|s| !s.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(" · ");
            out.push(LocalModel {
                id: format!("ollama:{}", name),
                name,
                backend: BackendKind::Ollama,
                endpoint: "http://127.0.0.1:11434".to_string(),
                size_display: format_bytes(size),
                detail: if detail.is_empty() {
                    "HTTP ready".to_string()
                } else {
                    detail
                },
            });
        }
    }
    true
}

fn probe_ollama_cli(out: &mut Vec<LocalModel>, warnings: &mut Vec<String>) {
    let output = match Command::new("ollama").arg("list").output() {
        Ok(o) => o,
        Err(_) => return,
    };
    if !output.status.success() {
        warnings.push("Ollama is installed, but `ollama serve` does not appear to be running.".to_string());
        return;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.is_empty() {
            continue;
        }
        let name = cols[0].to_string();
        let size = if cols.len() >= 4 {
            format!("{} {}", cols[2], cols[3])
        } else {
            "—".to_string()
        };
        out.push(LocalModel {
            id: format!("ollama:{}", name),
            name,
            backend: BackendKind::Ollama,
            endpoint: "http://127.0.0.1:11434".to_string(),
            size_display: size,
            detail: "via CLI".to_string(),
        });
    }
}

fn probe_openai_compat(
    agent: &ureq::Agent,
    base_url: &str,
    backend: BackendKind,
    out: &mut Vec<LocalModel>,
) -> bool {
    let trimmed = base_url.trim_end_matches('/');
    let url = format!("{}/v1/models", trimmed);
    let resp = match agent.get(&url).call() {
        Ok(r) => r,
        Err(_) => return false,
    };
    let json: serde_json::Value = match resp.into_json() {
        Ok(v) => v,
        Err(_) => return false,
    };
    let mut found_any = false;
    if let Some(arr) = json.get("data").and_then(|v| v.as_array()) {
        for item in arr {
            let model_id = match item.get("id").and_then(|v| v.as_str()) {
                Some(s) => s.to_string(),
                None => continue,
            };
            found_any = true;
            let short_name = Path::new(&model_id)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(&model_id)
                .to_string();
            out.push(LocalModel {
                id: format!("{}:{}@{}", backend.label().to_lowercase(), short_name, trimmed),
                name: short_name,
                backend: backend.clone(),
                endpoint: trimmed.to_string(),
                size_display: "loaded".to_string(),
                detail: trimmed.to_string(),
            });
        }
    }
    found_any
}

pub fn scan_local_models(extra_dirs: &[String], custom_endpoints: &[String]) -> ScanReport {
    let mut report = ScanReport::default();
    let agent = fast_agent();
    let mut seen_ids = HashSet::new();

    // 1. Check installed CLI tools
    let ollama_installed = command_exists("ollama");
    report.ollama_installed = ollama_installed;
    if ollama_installed {
        report.installed_tools.push("ollama".to_string());
    }
    let llama_cli = find_llama_cli_bin();
    if llama_cli.is_some() {
        report.installed_tools.push("llama-cli".to_string());
    }
    if command_exists("llama-server") {
        report.installed_tools.push("llama-server".to_string());
    }
    if command_exists("lms") {
        report.installed_tools.push("lm-studio (lms)".to_string());
    }
    if command_exists("koboldcpp") {
        report.installed_tools.push("koboldcpp".to_string());
    }
    if command_exists("llmfit") {
        report.installed_tools.push("llmfit".to_string());
    }

    // 2 & 3. Probe Ollama + OpenAI-compatible local servers in parallel
    let default_servers: [(&str, BackendKind); 6] = [
        ("http://127.0.0.1:8080", BackendKind::LlamaCppServer),
        ("http://127.0.0.1:1234", BackendKind::LmStudio),
        ("http://127.0.0.1:5001", BackendKind::KoboldCpp),
        ("http://127.0.0.1:8000", BackendKind::OpenAiCompat),
        ("http://127.0.0.1:5000", BackendKind::OpenAiCompat),
        ("http://127.0.0.1:1337", BackendKind::OpenAiCompat),
    ];

    let (ollama_http_ok, mut ollama_models, server_results, custom_results) = std::thread::scope(|s| {
        let ollama_handle = s.spawn(|| {
            let mut found = Vec::new();
            let ok = probe_ollama_http(&agent, &mut found);
            (ok, found)
        });
        let default_handles: Vec<_> = default_servers
            .iter()
            .map(|(url, kind)| {
                let agent_ref = &agent;
                let url = *url;
                let kind = kind.clone();
                s.spawn(move || {
                    let mut found = Vec::new();
                    probe_openai_compat(agent_ref, url, kind, &mut found);
                    found
                })
            })
            .collect();
        let custom_handles: Vec<_> = custom_endpoints
            .iter()
            .map(|url| {
                let agent_ref = &agent;
                let url = url.as_str();
                s.spawn(move || {
                    let mut found = Vec::new();
                    probe_openai_compat(agent_ref, url, BackendKind::OpenAiCompat, &mut found);
                    found
                })
            })
            .collect();

        let (ok, om) = ollama_handle.join().unwrap_or((false, Vec::new()));
        let sr: Vec<Vec<LocalModel>> = default_handles
            .into_iter()
            .map(|h| h.join().unwrap_or_default())
            .collect();
        let cr: Vec<Vec<LocalModel>> = custom_handles
            .into_iter()
            .map(|h| h.join().unwrap_or_default())
            .collect();
        (ok, om, sr, cr)
    });

    if !ollama_http_ok && ollama_installed {
        probe_ollama_cli(&mut ollama_models, &mut report.warnings);
    }
    for m in ollama_models {
        if seen_ids.insert(m.id.clone()) {
            report.models.push(m);
        }
    }
    for found in server_results.into_iter().chain(custom_results) {
        for m in found {
            if seen_ids.insert(m.id.clone()) {
                report.models.push(m);
            }
        }
    }

    // 4. Scan local directories for .gguf files (for llama-cli direct execution)
    let mut search_dirs: Vec<PathBuf> = Vec::new();
    if let Ok(home) = std::env::var("HOME") {
        let h = PathBuf::from(home);
        search_dirs.push(h.join("models"));
        search_dirs.push(h.join("llama.cpp").join("models"));
        search_dirs.push(h.join(".cache").join("llama.cpp"));
        search_dirs.push(h.join(".cache").join("lm-studio").join("models"));
        search_dirs.push(h.join("Downloads"));
        search_dirs.push(h.join("llama.cpp"));
    }
    for d in extra_dirs {
        search_dirs.push(PathBuf::from(d));
    }

    let mut gguf_paths = Vec::new();
    let mut seen_paths = HashSet::new();
    for dir in search_dirs {
        let mut found = Vec::new();
        collect_gguf_files(&dir, 0, 3, &mut found);
        for p in found {
            let canon = fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
            if seen_paths.insert(canon.clone()) {
                gguf_paths.push(canon);
            }
        }
    }

    let cli_ref = llama_cli.clone().unwrap_or_else(|| "llama-cli".to_string());
    for path in gguf_paths {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("model.gguf")
            .to_string();
        let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let detail = if llama_cli.is_some() {
            "GGUF · ready".to_string()
        } else {
            "GGUF · needs llama-cli".to_string()
        };
        let m = LocalModel {
            id: format!("gguf:{}", path.display()),
            name,
            backend: BackendKind::LlamaCppCli,
            endpoint: format!("{}::{}", cli_ref, path.display()),
            size_display: format_bytes(size),
            detail,
        };
        if seen_ids.insert(m.id.clone()) {
            report.models.push(m);
        }
    }

    if report.models.is_empty() && report.warnings.is_empty() {
        report.warnings.push(
            "No running local model servers or .gguf files found yet. Start Ollama / llama-server or add a model folder."
                .to_string(),
        );
    }

    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes_cleanly() {
        assert_eq!(format_bytes(0), "—");
        assert_eq!(format_bytes(5 * 1024 * 1024), "5 MB");
        assert_eq!(format_bytes(2 * 1024 * 1024 * 1024), "2.0 GB");
    }

    #[test]
    fn scan_runs_without_panic() {
        let report = scan_local_models(&[], &[]);
        let _ = report.installed_tools.len();
    }
}
