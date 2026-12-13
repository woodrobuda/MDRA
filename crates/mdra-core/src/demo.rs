// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! The dashboard's `loadDemo` object, captured from the published file.

use crate::state::Assessment;

const DEMO_JSON: &str = include_str!("../../../tests/goldens/demo-source.json");

pub fn demo_state_json() -> &'static str {
    DEMO_JSON
}

pub fn demo_state() -> Assessment {
    Assessment::parse(DEMO_JSON).expect("published demo JSON")
}
