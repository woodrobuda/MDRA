// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! Append-only audit log. Entries are redacted before they are written.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use crate::error::{msg_err, AiError};
use crate::redact::redact;

pub struct AuditLog {
    path: std::path::PathBuf,
    secrets: Vec<String>,
}

impl AuditLog {
    pub fn new(path: impl AsRef<Path>, secrets: Vec<String>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
            secrets,
        }
    }

    pub fn record(&self, event: &str, fields: Value) -> Result<(), AiError> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|err| msg_err(err.to_string()))?;
            }
        }
        let preview = fields.to_string();
        let redacted = redact(&preview, &self.secrets);
        let line = json!({
            "ts": rfc3339_now(),
            "event": event,
            "redacted": serde_json::from_str::<Value>(&redacted).unwrap_or(Value::String(redacted)),
        });
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|err| msg_err(err.to_string()))?;
        writeln!(file, "{line}").map_err(|err| msg_err(err.to_string()))?;
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

fn rfc3339_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let time = secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        time / 3600,
        (time % 3600) / 60,
        time % 60
    )
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    (year as i32, month as u32, day as u32)
}
