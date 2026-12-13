// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! POA&M counters.
//!
//! `accepted` and every status other than `open` or `inprogress` increment
//! the closed counter. A row is overdue when it has a parseable due date
//! strictly before local midnight and the status is neither `closed` nor
//! `accepted`.

use serde::Serialize;

use crate::dateutil::ymd_to_utc_ms;
use crate::state::Finding;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FindingSummary {
    pub total: usize,
    pub open: usize,
    pub inprogress: usize,
    pub closed: usize,
    pub overdue: usize,
}

pub fn finding_summary(findings: &[Finding], today_local_midnight_ms: i64) -> FindingSummary {
    let mut summary = FindingSummary {
        total: findings.len(),
        open: 0,
        inprogress: 0,
        closed: 0,
        overdue: 0,
    };
    for finding in findings {
        if finding.status == "open" {
            summary.open += 1;
        } else if finding.status == "inprogress" {
            summary.inprogress += 1;
        } else {
            summary.closed += 1;
        }
        if is_overdue(&finding.due, &finding.status, today_local_midnight_ms) {
            summary.overdue += 1;
        }
    }
    summary
}

pub fn is_overdue(due: &str, status: &str, today_local_midnight_ms: i64) -> bool {
    if due.is_empty() || status == "closed" || status == "accepted" {
        return false;
    }
    match ymd_to_utc_ms(due) {
        Some(due_ms) => due_ms < today_local_midnight_ms,
        None => false,
    }
}
