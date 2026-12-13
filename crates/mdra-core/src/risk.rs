// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! Likelihood × impact matrix and the CIA auto-score.
//!
//! The published script computes an impact column and does not use it.
//! The matrix column is the flag-count likelihood. The row comes from the
//! highest CIA impact: High → row 0, Moderate → row 2, Low → row 3.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::state::SelectedRisk;

pub const RISK_DEFS: [[&str; 5]; 5] = [
    ["risk-lm", "risk-med", "risk-high", "risk-crit", "risk-crit"],
    ["risk-low", "risk-lm", "risk-med", "risk-high", "risk-crit"],
    ["risk-vl", "risk-low", "risk-lm", "risk-med", "risk-high"],
    ["risk-vl", "risk-vl", "risk-low", "risk-lm", "risk-med"],
    ["risk-vl", "risk-vl", "risk-vl", "risk-low", "risk-lm"],
];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Risk {
    pub label: &'static str,
    #[serde(rename = "className")]
    pub class_name: &'static str,
    pub row: Option<usize>,
    pub col: Option<usize>,
}

pub fn risk_meta(class: &str) -> (&'static str, &'static str) {
    match class {
        "risk-vl" => ("V.LOW", "badge badge-teal"),
        "risk-low" => ("LOW", "badge badge-green"),
        "risk-lm" => ("L-MOD", "badge badge-blue"),
        "risk-med" => ("MODERATE", "badge badge-amber"),
        "risk-high" => ("HIGH", "badge badge-red"),
        "risk-crit" => ("CRITICAL", "badge badge-red"),
        _ => ("\u{2014}", "badge badge-blue"),
    }
}

pub fn label_at(row: usize, col: usize) -> Option<&'static str> {
    let class = RISK_DEFS.get(row)?.get(col)?;
    Some(risk_meta(class).0)
}

fn impact_index(value: &str) -> Option<i32> {
    match value {
        "Low" => Some(0),
        "Moderate" => Some(1),
        "High" => Some(2),
        _ => None,
    }
}

pub fn compute_risk(conf: &str, integ: &str, avail: &str, flags: usize) -> Risk {
    let mut values = [conf, integ, avail].into_iter().filter_map(impact_index);
    let Some(mut max_impact) = values.next() else {
        return Risk {
            label: "\u{2014}",
            class_name: "badge badge-blue",
            row: None,
            col: None,
        };
    };
    for value in values {
        if value > max_impact {
            max_impact = value;
        }
    }
    let likelihood = if flags >= 6 {
        4
    } else if flags >= 4 {
        3
    } else if flags >= 2 {
        2
    } else if flags >= 1 {
        1
    } else {
        0
    };
    let impact_row_val = if max_impact == 2 {
        4
    } else if max_impact == 1 {
        2
    } else {
        1
    };
    let row = (4 - impact_row_val) as usize;
    let class = RISK_DEFS[row][likelihood];
    let (label, class_name) = risk_meta(class);
    Risk {
        label,
        class_name,
        row: Some(row),
        col: Some(likelihood),
    }
}

pub fn flag_count(checks: &BTreeMap<String, bool>) -> usize {
    checks
        .iter()
        .filter(|(key, value)| key.starts_with("cl-flags") && **value)
        .count()
}

pub fn selected_label(selected: Option<&SelectedRisk>) -> &'static str {
    let Some(selected) = selected else {
        return "NOT SET";
    };
    if selected.row < 0 || selected.col < 0 {
        return "NOT SET";
    }
    label_at(selected.row as usize, selected.col as usize).unwrap_or("NOT SET")
}

pub fn matrix_json() -> serde_json::Value {
    let rows: Vec<Vec<serde_json::Value>> = RISK_DEFS
        .iter()
        .map(|row| {
            row.iter()
                .map(|class| {
                    let (label, badge) = risk_meta(class);
                    serde_json::json!({ "class": class, "label": label, "badge": badge })
                })
                .collect()
        })
        .collect();
    serde_json::json!({ "rows": rows })
}
