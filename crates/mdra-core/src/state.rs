// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! Saved-assessment JSON. Field names match `gatherState` in the dashboard.

use std::collections::BTreeMap;

use serde::de::{self, Deserializer};
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Assessment {
    #[serde(default, rename = "assessmentId")]
    pub assessment_id: String,
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
    #[serde(default)]
    pub checks: BTreeMap<String, bool>,
    #[serde(default, rename = "secDomains")]
    pub sec_domains: BTreeMap<String, String>,
    #[serde(default)]
    pub frameworks: Vec<String>,
    #[serde(default)]
    pub threats: Vec<String>,
    #[serde(default, rename = "selectedRisk")]
    pub selected_risk: Option<SelectedRisk>,
    #[serde(default)]
    pub findings: Vec<Finding>,
    #[serde(default)]
    pub incidents: Vec<Incident>,
    #[serde(default, rename = "phaseComplete")]
    pub phase_complete: BTreeMap<String, bool>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SelectedRisk {
    pub row: i64,
    pub col: i64,
}

impl<'de> Deserialize<'de> for SelectedRisk {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        let row =
            flex_i64(value.get("row")).ok_or_else(|| de::Error::custom("selectedRisk.row"))?;
        let col =
            flex_i64(value.get("col")).ok_or_else(|| de::Error::custom("selectedRisk.col"))?;
        Ok(Self { row, col })
    }
}

impl Serialize for SelectedRisk {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(2))?;
        map.serialize_entry("row", &self.row)?;
        map.serialize_entry("col", &self.col)?;
        map.end()
    }
}

fn flex_i64(value: Option<&Value>) -> Option<i64> {
    match value? {
        Value::Number(number) => number.as_i64(),
        Value::String(text) => text.parse().ok(),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub desc: String,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub due: String,
    #[serde(default)]
    pub sev: String,
    #[serde(default)]
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Incident {
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub event: String,
}

impl Assessment {
    pub fn field(&self, key: &str) -> &str {
        self.fields.get(key).map(String::as_str).unwrap_or("")
    }

    pub fn parse(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}
