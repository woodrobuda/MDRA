// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! HTML report. The markup matches `exportReport` in the published dashboard,
//! including the internal-use footer. Values are inserted the same way the
//! page inserts them.

use crate::risk::{compute_risk, flag_count, selected_label};
use crate::state::Assessment;

const DASH: &str = "\u{2014}";

pub fn render_report(state: &Assessment, generated_at: &str) -> String {
    let fields = &state.fields;
    let risk = compute_risk(
        state.field("confImpact"),
        state.field("integImpact"),
        state.field("availImpact"),
        flag_count(&state.checks),
    );
    let selected = selected_label(state.selected_risk.as_ref());
    let flags = flag_count(&state.checks);
    let checked = state.checks.values().filter(|value| **value).count();
    let total = state.checks.len();
    let mut html = String::new();
    html.push_str("<html><head><title>");
    html.push_str(&state.assessment_id);
    html.push_str(" \u{2014} Risk Assessment Report</title><style>\n");
    html.push_str("      body{font-family:Arial,sans-serif;color:#1a2434;max-width:900px;margin:30px auto;padding:0 20px;line-height:1.5}\n");
    html.push_str("      h1{font-size:22px;border-bottom:3px solid #0d7c7c;padding-bottom:8px} h2{font-size:15px;color:#0d7c7c;margin-top:24px;border-bottom:1px solid #ccc;padding-bottom:4px}\n");
    html.push_str("      table{width:100%;border-collapse:collapse;margin:10px 0;font-size:13px} td,th{border:1px solid #ddd;padding:6px 10px;text-align:left} th{background:#f0f3f7}\n");
    html.push_str("      .meta{color:#666;font-size:12px} .risk{display:inline-block;padding:3px 10px;border-radius:4px;font-weight:bold;font-size:12px}\n");
    html.push_str("      .sev-critical,.sev-high{background:#fecaca;color:#7f1d1d}.sev-medium{background:#fed7aa;color:#7c2d12}.sev-low{background:#c8ecd4;color:#1a5c38}\n");
    html.push_str("      </style></head><body>");
    html.push_str("<h1>Medical Device Risk Assessment Report</h1>");
    html.push_str("<p class=\"meta\"><b>Assessment ID:</b> ");
    html.push_str(&state.assessment_id);
    html.push_str(" &nbsp;|&nbsp; <b>Generated:</b> ");
    html.push_str(generated_at);
    html.push_str(" &nbsp;|&nbsp; <b>Computed Risk:</b> <span class=\"risk\">");
    html.push_str(risk.label);
    html.push_str("</span></p>");
    html.push_str("<h2>1. Device & Organization</h2><table>\n");
    html.push_str("      <tr><th>Device</th><td>");
    html.push_str(&shown(
        fields.get("deviceName").map(String::as_str).unwrap_or(""),
    ));
    html.push_str(" (");
    html.push_str(&shown(state.field("manufacturer")));
    html.push_str(")</td><th>Org</th><td>");
    html.push_str(&shown(state.field("orgName")));
    html.push_str("</td></tr>\n      <tr><th>Facility</th><td>");
    html.push_str(&shown(state.field("facility")));
    html.push_str(" / ");
    html.push_str(&shown(state.field("dept")));
    html.push_str("</td><th>OS</th><td>");
    html.push_str(&shown(state.field("osVersion")));
    html.push_str("</td></tr>\n      <tr><th>Connectivity</th><td>");
    html.push_str(&shown(state.field("connectivity")));
    html.push_str("</td><th>EHR</th><td>");
    html.push_str(&shown(state.field("ehrIntegration")));
    html.push_str("</td></tr>\n      <tr><th>Data Sensitivity</th><td>");
    html.push_str(&shown(state.field("dataSensitivity")));
    html.push_str("</td><th>BAA</th><td>");
    html.push_str(&shown(state.field("baaStatus")));
    html.push_str("</td></tr></table>");
    html.push_str("<h2>2. Security Posture</h2><table>\n");
    html.push_str("      <tr><th>Questionnaire Status</th><td>");
    html.push_str(&shown(state.field("qStatus")));
    html.push_str("</td><th>SBOM</th><td>");
    html.push_str(&shown(state.field("sbomStatus")));
    html.push_str("</td></tr>\n      <tr><th>Vendor Cert</th><td>");
    html.push_str(&shown(state.field("vendorCert")));
    html.push_str("</td><th>Risk Flags Raised</th><td>");
    html.push_str(&flags.to_string());
    html.push_str("</td></tr>\n      <tr><th>Encryption (Rest/Transit)</th><td>");
    html.push_str(&shown(state.field("encRest")));
    html.push_str(" / ");
    html.push_str(&shown(state.field("encTransit")));
    html.push_str("</td><th>Auth</th><td>");
    html.push_str(&shown(state.field("authMethod")));
    html.push_str("</td></tr></table>");
    html.push_str("<h2>3. Risk Assessment</h2><table>\n");
    html.push_str("      <tr><th>Confidentiality</th><td>");
    html.push_str(&shown(state.field("confImpact")));
    html.push_str("</td><th>Integrity</th><td>");
    html.push_str(&shown(state.field("integImpact")));
    html.push_str("</td><th>Availability</th><td>");
    html.push_str(&shown(state.field("availImpact")));
    html.push_str("</td></tr>\n      <tr><th>Selected Risk</th><td>");
    html.push_str(selected);
    html.push_str("</td><th>Threat Vectors</th><td>");
    html.push_str(&state.threats.len().to_string());
    html.push_str("</td></tr></table>");
    let cves = state.field("cveList");
    if !cves.is_empty() {
        html.push_str("<p><b>CVEs:</b> ");
        html.push_str(cves);
        html.push_str("</p>");
    }
    html.push_str("<h2>4. Authorization</h2><table>\n");
    html.push_str("      <tr><th>Type</th><td>");
    html.push_str(&shown(state.field("authType")));
    html.push_str("</td><th>Status</th><td>");
    html.push_str(&shown(state.field("authStatus")));
    html.push_str("</td></tr>\n      <tr><th>Decision Date</th><td>");
    html.push_str(&shown(state.field("authDecision")));
    html.push_str("</td><th>Expiration</th><td>");
    html.push_str(&shown(state.field("authExpiry")));
    html.push_str("</td></tr>\n      <tr><th>GRC Ticket</th><td>");
    html.push_str(&shown(state.field("grcTicket")));
    html.push_str("</td><th>Authorizing Official</th><td>");
    html.push_str(&shown(state.field("cio")));
    html.push_str("</td></tr></table>");
    let conditions = state.field("authConditions");
    if !conditions.is_empty() {
        html.push_str("<p><b>Conditions:</b> ");
        html.push_str(conditions);
        html.push_str("</p>");
    }
    html.push_str("<h2>5. Remediation (POA&M)</h2><table><tr><th>ID</th><th>Finding</th><th>Owner</th><th>Due</th><th>Severity</th><th>Status</th></tr>");
    if state.findings.is_empty() {
        html.push_str("<tr><td colspan=\"6\">No findings recorded</td></tr>");
    }
    for finding in &state.findings {
        html.push_str("<tr><td>");
        html.push_str(&finding.id);
        html.push_str("</td><td>");
        html.push_str(&shown(&finding.desc));
        html.push_str("</td><td>");
        html.push_str(&shown(&finding.owner));
        html.push_str("</td><td>");
        html.push_str(&shown(&finding.due));
        html.push_str("</td><td><span class=\"risk sev-");
        html.push_str(&finding.sev);
        html.push_str("\">");
        html.push_str(&finding.sev);
        html.push_str("</span></td><td>");
        html.push_str(&finding.status);
        html.push_str("</td></tr>");
    }
    html.push_str("</table>");
    html.push_str("<h2>6. Monitoring & Sign-off</h2><table>\n");
    html.push_str("      <tr><th>SIEM</th><td>");
    html.push_str(&shown(state.field("siemPlatform")));
    html.push_str("</td><th>IoMT Tool</th><td>");
    html.push_str(&shown(state.field("ndTool")));
    html.push_str("</td></tr>\n      <tr><th>Review Frequency</th><td>");
    html.push_str(&shown(state.field("reviewFreq")));
    html.push_str("</td><th>Reassessment</th><td>");
    html.push_str(&shown(state.field("reassessDate")));
    html.push_str("</td></tr>\n      <tr><th>Checklist Completion</th><td colspan=\"3\">");
    html.push_str(&checked.to_string());
    html.push_str(" of ");
    html.push_str(&total.to_string());
    html.push_str(" items</td></tr></table>");
    html.push_str("<p class=\"meta\" style=\"margin-top:30px;border-top:1px solid #ccc;padding-top:10px\">HIPAA 45 CFR §164.308(a)(1) · NIST SP 800-30 · NIST CSF 2.0 · FDA Post-Market Cybersecurity Guidance · For Internal Use Only</p>");
    html.push_str("</body></html>");
    html
}

fn shown(value: &str) -> String {
    if value.is_empty() {
        DASH.to_string()
    } else {
        value.to_string()
    }
}
