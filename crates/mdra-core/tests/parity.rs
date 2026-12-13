// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! Rust output against goldens captured from legacy/mdra-dashboard.html.

use std::fs;
use std::path::PathBuf;

use mdra_core::dateutil::ymd_to_utc_ms;
use mdra_core::findings::finding_summary;
use mdra_core::progress::progress;
use mdra_core::risk::compute_risk;
use mdra_core::state::{Assessment, Finding};
use mdra_core::{demo_state, next_phase, prev_phase, render_report};
use serde_json::Value;

fn golden(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("tests/goldens")
        .join(name)
}

fn read(name: &str) -> String {
    fs::read_to_string(golden(name)).unwrap_or_else(|err| panic!("read {name}: {err}"))
}

fn json(name: &str) -> Value {
    serde_json::from_str(&read(name)).unwrap_or_else(|err| panic!("parse {name}: {err}"))
}

#[test]
fn progress_table_matches() {
    let rows = json("progress.json");
    for row in rows.as_array().unwrap() {
        let filled = row["filled"].as_u64().unwrap() as usize;
        let completed = row["completed"].as_u64().unwrap() as usize;
        let got = progress(filled, completed);
        assert_eq!(got.pct, row["pct"].as_u64().unwrap() as u32, "{row}");
        assert_eq!(got.status, row["status"].as_str().unwrap(), "{row}");
        assert_eq!(got.class_name, row["className"].as_str().unwrap(), "{row}");
    }
}

#[test]
fn risk_table_matches() {
    let rows = json("risk.json");
    assert!(rows.as_array().unwrap().len() >= 500);
    for row in rows.as_array().unwrap() {
        let got = compute_risk(
            row["conf"].as_str().unwrap(),
            row["integ"].as_str().unwrap(),
            row["avail"].as_str().unwrap(),
            row["flags"].as_u64().unwrap() as usize,
        );
        assert_eq!(got.label, row["label"].as_str().unwrap(), "{row}");
        assert_eq!(got.class_name, row["className"].as_str().unwrap(), "{row}");
        assert_eq!(opt_usize(&row["row"]), got.row, "{row}");
        assert_eq!(opt_usize(&row["col"]), got.col, "{row}");
    }
    let unknown = json("risk-unknown.json");
    let got = compute_risk(
        unknown["conf"].as_str().unwrap(),
        unknown["integ"].as_str().unwrap(),
        unknown["avail"].as_str().unwrap(),
        unknown["flags"].as_u64().unwrap() as usize,
    );
    assert_eq!(got.label, "\u{2014}");
    assert!(got.row.is_none());
}

#[test]
fn finding_boundaries_match() {
    let today = ymd_to_utc_ms("2026-06-01").unwrap();
    let cases = json("findings.json");
    for case in cases.as_array().unwrap() {
        let findings: Vec<Finding> = case["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| Finding {
                id: row["id"].as_str().unwrap().into(),
                desc: row["desc"].as_str().unwrap().into(),
                owner: row["owner"].as_str().unwrap_or("").into(),
                due: row["due"].as_str().unwrap().into(),
                sev: row["sev"].as_str().unwrap().into(),
                status: row["status"].as_str().unwrap().into(),
            })
            .collect();
        let got = finding_summary(&findings, today);
        assert_eq!(got.total.to_string(), case["total"].as_str().unwrap());
        assert_eq!(got.open.to_string(), case["open"].as_str().unwrap());
        assert_eq!(
            got.inprogress.to_string(),
            case["inprogress"].as_str().unwrap()
        );
        assert_eq!(got.closed.to_string(), case["closed"].as_str().unwrap());
        assert_eq!(got.overdue.to_string(), case["overdue"].as_str().unwrap());
    }
}

#[test]
fn reports_match_byte_for_byte() {
    let generated_at = json("meta.json")["generatedAt"]
        .as_str()
        .unwrap()
        .to_string();
    let demo: Assessment = serde_json::from_str(&read("demo-saved.json")).unwrap();
    let report = render_report(&demo, &generated_at);
    assert_eq!(report, read("demo-report.html"));
    let empty: Assessment = serde_json::from_str(&read("empty-saved.json")).unwrap();
    let empty_report = render_report(&empty, &generated_at);
    assert_eq!(empty_report, read("empty-report.html"));
}

#[test]
fn demo_object_parses_and_phase_gates_match() {
    let demo = demo_state();
    assert_eq!(demo.assessment_id, "MDRA-2026-4471");
    assert_eq!(demo.field("deviceName"), "Alaris System 8015 PC Unit");
    assert_eq!(demo.findings.len(), 9);
    let phase = json("phase.json");
    let next: Vec<u8> = phase["nextStopsAt6"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_u64().unwrap() as u8)
        .collect();
    let mut cursor = 1_u8;
    let mut seen = Vec::new();
    for _ in 0..next.len() {
        seen.push(cursor);
        cursor = next_phase(cursor);
    }
    assert_eq!(seen, next);
    let prev: Vec<u8> = phase["prevStopsAt1"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_u64().unwrap() as u8)
        .collect();
    cursor = 6;
    seen.clear();
    for _ in 0..prev.len() {
        seen.push(cursor);
        cursor = prev_phase(cursor);
    }
    assert_eq!(seen, prev);
    assert!(phase["completionDoesNotBlockNavigation"].as_bool().unwrap());
    assert!(phase["clearPhaseDoesNotWipeFields"].as_bool().unwrap());
}

fn opt_usize(value: &Value) -> Option<usize> {
    value.as_u64().map(|number| number as usize)
}
