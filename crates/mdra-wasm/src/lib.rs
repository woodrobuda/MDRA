// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! Browser entry points. The page passes DOM values in and paints the JSON
//! or HTML these functions return. The rules live in `mdra-core`.

#![forbid(unsafe_code)]

use mdra_core::dateutil::ymd_to_utc_ms;
use mdra_core::findings::finding_summary;
use mdra_core::progress::{completed_count, filled_count, filled_count_values, progress};
use mdra_core::risk::{compute_risk, flag_count, matrix_json};
use mdra_core::state::{Assessment, Finding};
use mdra_core::{demo_state_json, render_report};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn compute_risk_json(conf: &str, integ: &str, avail: &str, flags: u32) -> String {
    serde_json::to_string(&compute_risk(conf, integ, avail, flags as usize))
        .unwrap_or_else(|_| "{}".into())
}

#[wasm_bindgen]
pub fn progress_json(values_json: &str, completed: u32) -> String {
    let values: Vec<String> = serde_json::from_str(values_json).unwrap_or_default();
    let filled = filled_count_values(&values);
    serde_json::to_string(&progress(filled, completed as usize)).unwrap_or_else(|_| "{}".into())
}

#[wasm_bindgen]
pub fn progress_counts_json(filled: u32, completed: u32) -> String {
    serde_json::to_string(&progress(filled as usize, completed as usize))
        .unwrap_or_else(|_| "{}".into())
}

#[wasm_bindgen]
pub fn finding_summary_json(findings_json: &str, today_ms: f64) -> String {
    let findings: Vec<Finding> = serde_json::from_str(findings_json).unwrap_or_default();
    #[allow(clippy::cast_possible_truncation)]
    let today = today_ms as i64;
    serde_json::to_string(&finding_summary(&findings, today)).unwrap_or_else(|_| "{}".into())
}

#[wasm_bindgen]
pub fn render_report_html(state_json: &str, generated_at: &str) -> String {
    match Assessment::parse(state_json) {
        Ok(state) => render_report(&state, generated_at),
        Err(err) => format!("<!-- invalid assessment: {err} -->"),
    }
}

#[wasm_bindgen]
pub fn demo_json() -> String {
    demo_state_json().to_string()
}

#[wasm_bindgen]
pub fn risk_matrix_json() -> String {
    matrix_json().to_string()
}

#[wasm_bindgen]
pub fn evaluate_json(state_json: &str, today_ymd: &str, generated_at: &str) -> String {
    let Ok(state) = Assessment::parse(state_json) else {
        return "{\"error\":\"invalid assessment\"}".into();
    };
    let today_ms = ymd_to_utc_ms(today_ymd).unwrap_or(0);
    let risk = compute_risk(
        state.field("confImpact"),
        state.field("integImpact"),
        state.field("availImpact"),
        flag_count(&state.checks),
    );
    let progress = progress(
        filled_count(&state.fields),
        completed_count(&state.phase_complete),
    );
    let findings = finding_summary(&state.findings, today_ms);
    serde_json::json!({
        "computedRisk": risk,
        "progress": progress,
        "findings": findings,
        "report": render_report(&state, generated_at),
    })
    .to_string()
}
