// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! MDRA advisory features.
//!
//! Facts come from the assessment JSON. The model may draft prose. It does not
//! edit the assessment, and every proposal stays unapplied until a person
//! decides. With the companion disabled, these entry points are not started.

#![forbid(unsafe_code)]

use ai_access::backend::ChatBackend;
use ai_access::chat::run_chat;
use ai_access::error::AiError;
use ai_access::proposal::Proposal;
use ai_access::tools::{Tool, ToolRegistry};
use mdra_core::catalog::{domain_item, flag_label};
use mdra_core::dateutil::ymd_to_utc_ms;
use mdra_core::findings::is_overdue;
use mdra_core::risk::{compute_risk, flag_count};
use mdra_core::Assessment;
use serde_json::{json, Value};

pub const SYSTEM_PROMPT: &str = "\
You draft text for a human reviewer of a medical device risk assessment. \
MDRA is educational decision-support. It is not a regulatory determination, \
not a certification, and not clinical, privacy, or legal advice. \
Use only the supplied facts. Do not invent scores, dates, names, or findings. \
Do not say the device is authorized, safe, or compliant. \
A person approves, edits, or discards the draft before it is used. \
End with: Draft for human approval. Not a regulatory determination.";

pub fn risk_facts(state: &Assessment) -> Value {
    let flags = flag_count(&state.checks);
    let risk = compute_risk(
        state.field("confImpact"),
        state.field("integImpact"),
        state.field("availImpact"),
        flags,
    );
    json!({
        "assessmentId": state.assessment_id,
        "confidentiality": state.field("confImpact"),
        "integrity": state.field("integImpact"),
        "availability": state.field("availImpact"),
        "checkedFlags": raised_flags(state),
        "flagCount": flags,
        "computedRisk": risk.label,
        "matrixRow": risk.row,
        "matrixColumn": risk.col,
        "rule": "Highest of Low, Moderate, and High CIA impact selects the matrix row (High uses row 0, Moderate uses row 2, Low uses row 3). Checked risk-flag count selects the column: 0 flags column 0, 1 flag column 1, 2-3 flags column 2, 4-5 flags column 3, 6 or more flags column 4.",
        "disclaimer": mdra_core::DISCLAIMER,
    })
}

pub fn gap_facts(state: &Assessment) -> Value {
    let mut no_answers = Vec::new();
    for (key, value) in &state.sec_domains {
        if value == "no" {
            if let Some((domain, item)) = domain_item(key) {
                no_answers.push(json!({"key": key, "domain": domain, "item": item}));
            }
        }
    }
    json!({
        "assessmentId": state.assessment_id,
        "questionnaireStatus": state.field("qStatus"),
        "vendorResponseGap": vendor_response_gap(state.field("qStatus")),
        "questionnaireNotes": state.field("qNotes"),
        "noAnswers": no_answers,
        "raisedFlags": raised_flags(state),
        "disclaimer": mdra_core::DISCLAIMER,
    })
}

pub fn narrative_facts(state: &Assessment, kind: &str) -> Result<Value, AiError> {
    let audience = match kind {
        "board" => "board summary",
        "clinical" => "clinical impact note for biomed and clinical engineering",
        "compliance" => "compliance package note",
        "soc" => "SOC view of monitoring and incidents",
        _ => {
            return Err(ai_access::msg_err(
                "narrative kind must be board, clinical, compliance, or soc",
            ))
        }
    };
    let mut facts = risk_facts(state);
    if let Some(object) = facts.as_object_mut() {
        object.insert("audience".into(), json!(audience));
        object.insert("organization".into(), json!(state.field("orgName")));
        object.insert("device".into(), json!(state.field("deviceName")));
        object.insert(
            "authorizationStatus".into(),
            json!(state.field("authStatus")),
        );
        object.insert("authorizationType".into(), json!(state.field("authType")));
        object.insert(
            "residualJustification".into(),
            json!(state.field("residualJustification")),
        );
        object.insert("findings".into(), json!(findings_brief(state)));
        object.insert("incidents".into(), json!(incidents_brief(state)));
        object.insert(
            "reassessmentDate".into(),
            json!(state.field("reassessDate")),
        );
    }
    Ok(facts)
}

pub fn poam_facts(state: &Assessment, today_ymd: &str) -> Value {
    let today_ms = ymd_to_utc_ms(today_ymd).unwrap_or(0);
    let justification = state.field("residualJustification").trim();
    let mut overdue = Vec::new();
    let mut accepted = Vec::new();
    for finding in &state.findings {
        let brief = json!({
            "id": finding.id,
            "desc": finding.desc,
            "owner": finding.owner,
            "due": finding.due,
            "severity": finding.sev,
            "status": finding.status,
        });
        if is_overdue(&finding.due, &finding.status, today_ms) {
            overdue.push(brief.clone());
        }
        if finding.status == "accepted" {
            accepted.push(brief);
        }
    }
    let missing = if justification.is_empty() {
        accepted.clone()
    } else {
        Vec::new()
    };
    let reassess = state.field("reassessDate");
    let days_until = days_between(today_ymd, reassess);
    json!({
        "assessmentId": state.assessment_id,
        "asOf": today_ymd,
        "overdueFindings": overdue,
        "riskAccepted": accepted,
        "residualJustificationPresent": !justification.is_empty(),
        "riskAcceptedMissingJustification": missing,
        "reassessmentDate": reassess,
        "daysUntilReassessment": days_until,
        "reassessmentUpcoming": days_until.is_some_and(|days| (0..=90).contains(&days)),
        "reassessmentPast": days_until.is_some_and(|days| days < 0),
        "reviewFrequency": state.field("reviewFreq"),
        "authorizationExpiration": state.field("authExpiry"),
        "disclaimer": mdra_core::DISCLAIMER,
    })
}

pub fn phase_facts(state: &Assessment) -> Value {
    json!({
        "assessmentId": state.assessment_id,
        "phaseComplete": state.phase_complete,
        "names": [
            "Inventory & Classification",
            "Security Questionnaire",
            "Risk Assessment",
            "Authorization & Governance",
            "Remediation Tracking",
            "Continuous Monitoring"
        ],
        "disclaimer": mdra_core::DISCLAIMER,
    })
}

pub fn explain_risk(
    state: &Assessment,
    backend: &dyn ChatBackend,
    model: &str,
) -> Result<Proposal, AiError> {
    draft("risk_explanation", risk_facts(state), backend, model)
}

pub fn gap_summary(
    state: &Assessment,
    backend: &dyn ChatBackend,
    model: &str,
) -> Result<Proposal, AiError> {
    draft("gap_summary", gap_facts(state), backend, model)
}

pub fn draft_narrative(
    state: &Assessment,
    kind: &str,
    backend: &dyn ChatBackend,
    model: &str,
) -> Result<Proposal, AiError> {
    let facts = narrative_facts(state, kind)?;
    draft(&format!("narrative_{kind}"), facts, backend, model)
}

pub fn poam_review(
    state: &Assessment,
    today_ymd: &str,
    backend: &dyn ChatBackend,
    model: &str,
) -> Result<Proposal, AiError> {
    draft("poam_review", poam_facts(state, today_ymd), backend, model)
}

pub fn registry_for(state: Assessment, today_ymd: impl Into<String>) -> ToolRegistry {
    let today_ymd = today_ymd.into();
    let mut registry = ToolRegistry::default();
    register(
        &mut registry,
        "mdra_phases",
        "List the six phases and which are marked complete. Read only.",
        {
            let state = state.clone();
            move |_| Ok(phase_facts(&state))
        },
    );
    register(
        &mut registry,
        "mdra_flags",
        "List checked risk flags. Read only.",
        {
            let state = state.clone();
            move |_| Ok(json!({"raisedFlags": raised_flags(&state)}))
        },
    );
    register(
        &mut registry,
        "mdra_risk",
        "Return the computed risk and the CIA inputs. Read only.",
        {
            let state = state.clone();
            move |_| Ok(risk_facts(&state))
        },
    );
    register(
        &mut registry,
        "mdra_findings",
        "List POA&M findings. Read only.",
        {
            let state = state.clone();
            move |_| Ok(json!({"findings": findings_brief(&state)}))
        },
    );
    register(
        &mut registry,
        "mdra_incidents",
        "List logged incidents. Read only.",
        {
            let state = state.clone();
            move |_| Ok(json!({"incidents": incidents_brief(&state)}))
        },
    );
    register(
        &mut registry,
        "mdra_gaps",
        "Summarize vendor-response gaps, No domain answers, and raised flags. Read only.",
        {
            let state = state.clone();
            move |_| Ok(gap_facts(&state))
        },
    );
    register(&mut registry, "mdra_poam_review", "List overdue findings, risk-accepted items, justification, and the reassessment date. Read only.", {
        let state = state.clone();
        let today_ymd = today_ymd.clone();
        move |_| Ok(poam_facts(&state, &today_ymd))
    });
    registry
}

fn register(
    registry: &mut ToolRegistry,
    name: &str,
    description: &str,
    handler: impl Fn(Value) -> Result<Value, AiError> + Send + Sync + 'static,
) {
    registry
        .register(Tool::read_only(
            name,
            description,
            json!({"type": "object", "properties": {}}),
            handler,
        ))
        .expect("read-only tool");
}

fn draft(
    kind: &str,
    facts: Value,
    backend: &dyn ChatBackend,
    model: &str,
) -> Result<Proposal, AiError> {
    let user = format!(
        "Write a short draft for a {kind}. Use only these computed facts:\n{facts}\n\
         Do not invent numbers, dates, or findings. \
         Draft for human approval. Not a regulatory determination."
    );
    let registry = ToolRegistry::default();
    let turn = run_chat(
        backend,
        &registry,
        model,
        SYSTEM_PROMPT,
        &user,
        facts,
        kind,
        None,
        &[],
    )?;
    Ok(turn.proposal)
}

fn raised_flags(state: &Assessment) -> Vec<String> {
    let mut labels = Vec::new();
    for (key, checked) in &state.checks {
        if *checked {
            if let Some(label) = flag_label(key) {
                labels.push(label.to_string());
            }
        }
    }
    labels
}

fn findings_brief(state: &Assessment) -> Vec<Value> {
    state
        .findings
        .iter()
        .map(|finding| {
            json!({
                "id": finding.id,
                "desc": finding.desc,
                "due": finding.due,
                "severity": finding.sev,
                "status": finding.status,
            })
        })
        .collect()
}

fn incidents_brief(state: &Assessment) -> Vec<Value> {
    state
        .incidents
        .iter()
        .map(|incident| json!({"date": incident.date, "event": incident.event}))
        .collect()
}

fn vendor_response_gap(status: &str) -> Option<&'static str> {
    if status.is_empty() {
        return Some("questionnaire status not recorded");
    }
    if status.contains("Partial") || status.contains("Gaps") {
        return Some("partial response or documented gaps");
    }
    if status.contains("Pending") {
        return Some("awaiting vendor");
    }
    if status.contains("Overdue") {
        return Some("vendor response overdue");
    }
    if status.contains("Declined") {
        return Some("vendor declined to respond");
    }
    None
}

fn days_between(from: &str, to: &str) -> Option<i64> {
    let start = ymd_to_utc_ms(from)?;
    let end = ymd_to_utc_ms(to)?;
    Some((end - start) / 86_400_000)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ai_access::backend::MockBackend;
    use ai_access::mcp::handle_message;
    use mdra_core::demo_state;
    use serde_json::json;

    #[test]
    fn risk_explanation_quotes_cia_and_is_not_applied() {
        let state = demo_state();
        let before = serde_json::to_string(&state).unwrap();
        let backend = MockBackend::new(
            "The facts list Moderate confidentiality and High integrity. Draft for human approval. Not a regulatory determination.",
        );
        let proposal = explain_risk(&state, &backend, "mock").unwrap();
        assert!(proposal.requires_human_approval);
        assert!(!proposal.applied);
        assert!(proposal.model_used);
        assert_eq!(proposal.kind, "risk_explanation");
        let prompt = backend.calls.lock().unwrap()[0].clone();
        assert!(prompt.contains("Moderate"), "{prompt}");
        assert!(prompt.contains("High"), "{prompt}");
        assert!(prompt.contains("CRITICAL"), "{prompt}");
        assert!(prompt.contains("deprecated / EOL"), "{prompt}");
        assert_eq!(serde_json::to_string(&state).unwrap(), before);
    }

    #[test]
    fn gap_summary_lists_no_answers_and_partial_status() {
        let state = demo_state();
        let facts = gap_facts(&state);
        assert!(facts["vendorResponseGap"]
            .as_str()
            .unwrap()
            .contains("partial"));
        let nos = facts["noAnswers"].as_array().unwrap();
        assert!(nos.iter().any(|item| {
            item["item"].as_str().unwrap() == "Default credentials changeable by customer"
        }));
        let backend = MockBackend::new(
            "The questionnaire is partial and some domain answers are No. Draft for human approval. Not a regulatory determination.",
        );
        let proposal = gap_summary(&state, &backend, "mock").unwrap();
        assert!(!proposal.applied);
        let prompt = backend.calls.lock().unwrap().join("\n");
        assert!(prompt.contains("Default credentials changeable by customer"));
        assert!(prompt.contains("Partial"));
    }

    #[test]
    fn narratives_are_drafts_for_each_audience() {
        let state = demo_state();
        for kind in ["board", "clinical", "compliance", "soc"] {
            let backend =
                MockBackend::new("Draft for human approval. Not a regulatory determination.");
            let proposal = draft_narrative(&state, kind, &backend, "mock").unwrap();
            assert_eq!(proposal.kind, format!("narrative_{kind}"));
            assert!(proposal.requires_human_approval);
            assert!(!proposal.applied);
            let prompt = backend.calls.lock().unwrap()[0].clone();
            assert!(
                prompt.contains("Alaris System 8015 PC Unit"),
                "{kind} {prompt}"
            );
        }
        let backend = MockBackend::new("unused");
        assert!(draft_narrative(&state, "authorize", &backend, "mock").is_err());
        assert!(backend.calls.lock().unwrap().is_empty());
    }

    #[test]
    fn poam_review_flags_overdue_and_missing_justification() {
        let state = demo_state();
        let facts = poam_facts(&state, "2026-06-01");
        let overdue = facts["overdueFindings"].as_array().unwrap();
        assert!(overdue.iter().any(|item| item["id"] == "F-009"));
        assert!(facts["riskAccepted"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["id"] == "F-004"));
        assert!(facts["riskAcceptedMissingJustification"]
            .as_array()
            .unwrap()
            .is_empty());
        assert_eq!(facts["reassessmentDate"], "2026-11-20");
        assert_eq!(facts["reassessmentUpcoming"], false);

        let mut bare = state.clone();
        bare.fields
            .insert("residualJustification".into(), "  ".into());
        let missing = poam_facts(&bare, "2026-06-01");
        assert!(missing["riskAcceptedMissingJustification"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["id"] == "F-004"));

        let backend = MockBackend::new(
            "F-009 is overdue and the reassessment date is present. Draft for human approval. Not a regulatory determination.",
        );
        let proposal = poam_review(&state, "2026-06-01", &backend, "mock").unwrap();
        assert!(!proposal.applied);
        let prompt = backend.calls.lock().unwrap()[0].clone();
        assert!(prompt.contains("F-009"), "{prompt}");
        assert!(prompt.contains("2026-11-20"), "{prompt}");
    }

    #[test]
    fn mcp_tools_are_read_only_and_return_risk() {
        let registry = registry_for(demo_state(), "2026-06-01");
        let listed = handle_message(
            &registry,
            &json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
        )
        .unwrap();
        let names: Vec<&str> = listed["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|tool| tool["name"].as_str().unwrap())
            .collect();
        for required in [
            "mdra_phases",
            "mdra_flags",
            "mdra_risk",
            "mdra_findings",
            "mdra_incidents",
            "mdra_gaps",
            "mdra_poam_review",
        ] {
            assert!(names.contains(&required), "{names:?}");
        }
        assert!(names
            .iter()
            .all(|name| !name.contains("write") && !name.contains("save")));
        let risk = handle_message(
            &registry,
            &json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"mdra_risk","arguments":{}}}),
        )
        .unwrap();
        let text = risk["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("CRITICAL"), "{text}");
        assert_eq!(risk["result"]["isError"], false);
    }
}
