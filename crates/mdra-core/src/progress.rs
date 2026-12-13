// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! Completion percentage from the nine required fields and six phase flags.
//!
//! `pct = min(100, round((filled / 9) * 40 + (completed / 6) * 60))`.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::catalog::REQUIRED_FIELDS;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Progress {
    pub pct: u32,
    pub status: &'static str,
    #[serde(rename = "className")]
    pub class_name: &'static str,
}

pub fn filled_count(fields: &BTreeMap<String, String>) -> usize {
    REQUIRED_FIELDS
        .iter()
        .filter(|id| {
            fields
                .get(**id)
                .map(|value| !value.trim().is_empty())
                .unwrap_or(false)
        })
        .count()
}

pub fn filled_count_values(values: &[String]) -> usize {
    values
        .iter()
        .filter(|value| !value.trim().is_empty())
        .count()
}

pub fn completed_count(phase_complete: &BTreeMap<String, bool>) -> usize {
    phase_complete.values().filter(|done| **done).count()
}

pub fn progress(filled: usize, completed: usize) -> Progress {
    let raw = (filled as f64 / 9.0) * 40.0 + (completed as f64 / 6.0) * 60.0;
    let pct = js_round_nonneg(raw).min(100);
    let (status, class_name) = if pct == 100 {
        ("COMPLETE", "badge badge-green")
    } else if pct > 0 {
        ("IN PROGRESS", "badge badge-amber")
    } else {
        ("NOT STARTED", "badge badge-blue")
    };
    Progress {
        pct,
        status,
        class_name,
    }
}

/// `Math.round` for a non-negative number.
fn js_round_nonneg(value: f64) -> u32 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        (value + 0.5).floor() as u32
    }
}
