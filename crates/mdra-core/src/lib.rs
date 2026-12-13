// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! Rules copied from the published MDRA dashboard.
//!
//! Thresholds, labels, and the report template match `legacy/mdra-dashboard.html`.
//! This crate does not decide whether a device may be used. It is educational
//! decision-support, not a regulatory determination.

#![forbid(unsafe_code)]

pub mod catalog;
pub mod dateutil;
pub mod demo;
pub mod findings;
pub mod progress;
pub mod report;
pub mod risk;
pub mod state;

pub use demo::{demo_state, demo_state_json};
pub use findings::{finding_summary, FindingSummary};
pub use progress::{filled_count, progress, Progress};
pub use report::render_report;
pub use risk::{compute_risk, flag_count, selected_label, Risk};
pub use state::Assessment;

pub const DISCLAIMER: &str = "\
MDRA is educational decision-support for a device cybersecurity workflow. \
It is not a regulatory determination, not a certification, and not a substitute \
for review by qualified security, clinical, privacy, or legal personnel. \
For internal use only.";

/// Move one phase forward. Phase 6 stays on phase 6.
pub fn next_phase(current: u8) -> u8 {
    if current < 6 {
        current + 1
    } else {
        current
    }
}

/// Move one phase back. Phase 1 stays on phase 1.
pub fn prev_phase(current: u8) -> u8 {
    if current > 1 {
        current - 1
    } else {
        current
    }
}
