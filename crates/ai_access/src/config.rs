// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! Runtime configuration. The API key is never included in Debug output.
//!
//! `MDRA_AI` defaults to off. `off` always wins, including over a config file.

use std::fs;
use std::path::{Path, PathBuf};

use crate::backend::endpoint_allowed;
use crate::error::{msg_err, AiError};

#[derive(Clone)]
pub struct AiConfig {
    pub enabled: bool,
    pub base_url: String,
    pub model: String,
    api_key: Option<String>,
    pub allow_remote: bool,
    pub audit_path: PathBuf,
    pub http_bind: String,
    pub http_token: Option<String>,
}

impl std::fmt::Debug for AiConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AiConfig")
            .field("enabled", &self.enabled)
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("api_key", &self.api_key.as_ref().map(|_| "[REDACTED]"))
            .field("allow_remote", &self.allow_remote)
            .field("audit_path", &self.audit_path)
            .field("http_bind", &self.http_bind)
            .field(
                "http_token",
                &self.http_token.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

impl AiConfig {
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            base_url: String::new(),
            model: String::new(),
            api_key: None,
            allow_remote: false,
            audit_path: PathBuf::from("mdra-ai-audit.jsonl"),
            http_bind: "127.0.0.1:8766".into(),
            http_token: None,
        }
    }

    /// `MDRA_AI=off` (or unset) disables the layer. `on` enables it.
    /// A key, if any, comes from `MDRA_AI_API_KEY` or `MDRA_AI_API_KEY_FILE`.
    pub fn from_env() -> Result<Self, AiError> {
        let flag = std::env::var("MDRA_AI").unwrap_or_default();
        if flag == "off" {
            return Ok(Self::disabled());
        }
        if let Ok(path) = std::env::var("MDRA_AI_CONFIG") {
            if flag.is_empty() || flag_enabled(&flag) {
                return Self::from_file(Path::new(&path));
            }
        }
        if !flag_enabled(&flag) {
            return Ok(Self::disabled());
        }
        Self::enabled_from_env()
    }

    fn enabled_from_env() -> Result<Self, AiError> {
        let base_url = std::env::var("MDRA_AI_BASE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:11434/v1".into());
        let model = std::env::var("MDRA_AI_MODEL").unwrap_or_else(|_| "local".into());
        let allow_remote = flag_enabled(&std::env::var("MDRA_AI_ALLOW_REMOTE").unwrap_or_default());
        let api_key = load_key_from_env()?;
        let audit_path = std::env::var("MDRA_AI_AUDIT")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("mdra-ai-audit.jsonl"));
        let http_bind =
            std::env::var("MDRA_AI_HTTP_BIND").unwrap_or_else(|_| "127.0.0.1:8766".into());
        let http_token = std::env::var("MDRA_AI_HTTP_TOKEN")
            .ok()
            .filter(|value| !value.is_empty());
        let cfg = Self {
            enabled: true,
            base_url,
            model,
            api_key,
            allow_remote,
            audit_path,
            http_bind,
            http_token,
        };
        cfg.validate()?;
        Ok(cfg)
    }

    pub fn from_file(path: &Path) -> Result<Self, AiError> {
        if std::env::var("MDRA_AI").ok().as_deref() == Some("off") {
            return Ok(Self::disabled());
        }
        let text = fs::read_to_string(path).map_err(|err| msg_err(err.to_string()))?;
        let value: serde_json::Value =
            serde_json::from_str(&text).map_err(|err| msg_err(err.to_string()))?;
        let enabled = value
            .get("enabled")
            .and_then(|item| item.as_bool())
            .unwrap_or(false);
        if !enabled {
            return Ok(Self::disabled());
        }
        let base_url = value
            .get("base_url")
            .and_then(|item| item.as_str())
            .unwrap_or("http://127.0.0.1:11434/v1")
            .to_string();
        let model = value
            .get("model")
            .and_then(|item| item.as_str())
            .unwrap_or("local")
            .to_string();
        let allow_remote = value
            .get("allow_remote")
            .and_then(|item| item.as_bool())
            .unwrap_or(false);
        let api_key = if let Some(file) = value.get("api_key_file").and_then(|item| item.as_str()) {
            Some(read_key_file(Path::new(file))?)
        } else {
            load_key_from_env()?
        };
        let audit_path = value
            .get("audit_log")
            .and_then(|item| item.as_str())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("mdra-ai-audit.jsonl"));
        let http_bind = value
            .get("http_bind")
            .and_then(|item| item.as_str())
            .unwrap_or("127.0.0.1:8766")
            .to_string();
        let cfg = Self {
            enabled: true,
            base_url,
            model,
            api_key,
            allow_remote,
            audit_path,
            http_bind,
            http_token: std::env::var("MDRA_AI_HTTP_TOKEN")
                .ok()
                .filter(|value| !value.is_empty()),
        };
        cfg.validate()?;
        Ok(cfg)
    }

    pub fn validate(&self) -> Result<(), AiError> {
        if !self.enabled {
            return Ok(());
        }
        endpoint_allowed(&self.base_url, self.allow_remote)?;
        if !is_loopback_bind(&self.http_bind) {
            return Err(msg_err(
                "AI HTTP server binds to loopback only; refusing a non-loopback address",
            ));
        }
        Ok(())
    }

    pub fn api_key(&self) -> Option<&str> {
        self.api_key.as_deref()
    }

    pub fn secrets(&self) -> Vec<String> {
        let mut secrets = Vec::new();
        if let Some(key) = &self.api_key {
            if !key.is_empty() {
                secrets.push(key.clone());
            }
        }
        if let Some(token) = &self.http_token {
            if !token.is_empty() {
                secrets.push(token.clone());
            }
        }
        secrets
    }
}

fn flag_enabled(flag: &str) -> bool {
    matches!(flag, "on" | "1" | "true" | "TRUE")
}

fn load_key_from_env() -> Result<Option<String>, AiError> {
    if let Ok(key) = std::env::var("MDRA_AI_API_KEY") {
        if !key.is_empty() {
            return Ok(Some(key));
        }
    }
    if let Ok(path) = std::env::var("MDRA_AI_API_KEY_FILE") {
        return Ok(Some(read_key_file(Path::new(&path))?));
    }
    Ok(None)
}

fn read_key_file(path: &Path) -> Result<String, AiError> {
    let key = fs::read_to_string(path).map_err(|err| msg_err(err.to_string()))?;
    Ok(key.trim().to_string())
}

pub fn is_loopback_bind(addr: &str) -> bool {
    let host = addr.rsplit_once(':').map(|(host, _)| host).unwrap_or(addr);
    let host = host.trim_matches(['[', ']']);
    matches!(host, "127.0.0.1" | "localhost" | "::1")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_redacts_key() {
        let cfg = AiConfig {
            enabled: true,
            base_url: "http://127.0.0.1:11434/v1".into(),
            model: "local".into(),
            api_key: Some("sk-test-secret".into()),
            allow_remote: false,
            audit_path: PathBuf::from("a.jsonl"),
            http_bind: "127.0.0.1:9".into(),
            http_token: Some("tok-secret".into()),
        };
        let text = format!("{cfg:?}");
        assert!(!text.contains("sk-test-secret"));
        assert!(!text.contains("tok-secret"));
        assert!(text.contains("[REDACTED]"));
    }

    #[test]
    fn refuses_non_loopback_bind() {
        let mut cfg = AiConfig::disabled();
        cfg.enabled = true;
        cfg.base_url = "http://127.0.0.1:11434/v1".into();
        cfg.http_bind = "0.0.0.0:9".into();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn unset_flag_is_off() {
        let previous = std::env::var("MDRA_AI").ok();
        std::env::remove_var("MDRA_AI");
        std::env::remove_var("MDRA_AI_CONFIG");
        let cfg = AiConfig::from_env().unwrap();
        assert!(!cfg.enabled);
        if let Some(value) = previous {
            std::env::set_var("MDRA_AI", value);
        }
    }
}
