<!-- Copyright 2026 Roy Woods -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# MDRA user manual

Medical Device Risk Assessment (MDRA) is a browser workflow for one device assessment. It keeps inventory, a vendor questionnaire, a risk score, an approval chain, remediation items, and a monitoring log in a single session. You can save that session as JSON and export an HTML report.

MDRA is educational decision-support. It is not a regulatory determination, not a certification, and not a substitute for review by qualified security, clinical, privacy, or legal personnel. The footer on the dashboard and on the report still says the original line: for internal use only, with the HIPAA, NIST, and FDA citations the published page carries.

Demo organizations, people, and devices are fictitious. Do not put real patient data in an assessment file.

## Open the dashboard

The page is `web/mdra.html`. It is one file. The scoring rules are inside it as WebAssembly. Serve it over HTTP so the browser can load the file:

```bash
python3 -m http.server --directory web 8765
```

Then open `http://127.0.0.1:8765/mdra.html`. The page does not send the assessment anywhere. The only network request in the page itself is the Google Fonts stylesheet, which the published dashboard already used.

With the optional companion off, which is the default, the page behaves as the published dashboard: the same six phases, the same fields, the same demo, the same save, load, and report actions.

## The six phases

1. **Inventory and classification.** Device identity, organization, connectivity, and PHI exposure.
2. **Security questionnaire.** Vendor response status and a Yes / No / N/A matrix across six security domains, plus a risk-flag checklist.
3. **Risk assessment.** Confidentiality, integrity, and availability impact, a clickable 5×5 matrix, threat vectors, and compensating controls.
4. **Authorization and governance.** Authorization type, status, dates, and the approval chain.
5. **Remediation tracking.** POA&M rows: finding, owner, due date, severity, and status.
6. **Continuous monitoring.** SIEM and IoMT settings, reassessment date, a monitoring checklist, and an incident log.

You can open any phase at any time. Marking a phase complete does not lock the others, and clearing a phase flag does not erase the fields.

## Progress and the computed risk

Nine fields count toward progress: device name, manufacturer, facility, connectivity, data sensitivity, questionnaire request date, questionnaire status, authorization type, and authorization status. A value counts when it is not blank after trimming. Each completed phase flag also counts. The percentage is:

`round((filled / 9) × 40 + (completed / 6) × 60)`, capped at 100.

The status reads NOT STARTED at 0%, IN PROGRESS above that, and COMPLETE at 100%.

The computed risk uses the highest CIA impact and the number of checked risk flags. High impact uses matrix row 0, Moderate uses row 2, and Low uses row 3. Flag counts map to columns: 0, 1, 2–3, 4–5, and 6 or more. The dashed cell on the matrix is that computed cell. The cell you click is the selected risk and can differ from the computed one. Both appear on the report. If no CIA impact is Low, Moderate, or High, the computed risk stays an em dash.

On the POA&M, a row is overdue when it has a due date strictly before today and the status is neither Closed nor Risk Accepted. Risk Accepted increments the closed counter, which is how the published page counts it.

## Save, load, and the report

**Save** downloads the session as JSON. **Load** reads a JSON file produced by Save. **Report** opens an HTML report in a new tab. Use the browser print dialog if you want a PDF. **Clear** wipes the session and issues a new assessment id. **Load Demo Data** fills a fictitious in-progress infusion-pump assessment.

Incident lines are inserted at the top of the log. Saving and loading once reverses their order, and a second save and load restores it. That is the published behavior.

## Role-based use

### Assessor

The assessor runs the session from intake through the risk matrix. Start on phase 1, record the device and the facility, classify connectivity and data sensitivity, and send the questionnaire date. On phase 2, record the vendor response and mark each security-domain row Yes, No, or N/A. Check a risk flag only when that condition is true for this device. On phase 3, set the three CIA impacts, click the selected risk if the team has chosen a cell, and list threat vectors and compensating controls. Save the JSON when you hand the package to someone else. The assessor does not treat the computed label as an authorization.

### Biomed / clinical engineering

Clinical engineering owns device identity, software and firmware versions, the end-of-support date, the network segment, and the downtime windows for patches. Those fields live on phases 1, 5, and 6. When a finding needs a biomed owner, add a POA&M row with that owner and a due date. The clinical impact of an unsupported operating system or a shared login is written in the finding text and, if the team uses the companion, reviewed as a draft. Biomed does not mark the authorization complete; that is the approval chain on phase 4.

### CISO / SOC

Information security reviews the questionnaire gaps, the checked risk flags, the CIA impacts, and the computed cell. The CISO name and the ISO name sit on the phase 4 approval chain. The SOC view is phase 6: SIEM platform, log forwarding, the IoMT tool, the last scan, and the incident log. Log an incident with the Log button. The log is a narrative list, not a ticket system. The companion's SOC draft, when someone starts it, restates the monitoring facts and does not open or close an incident.

### Compliance

Compliance checks the questionnaire format, the BAA field, the framework tags, the authorization package checklist, and the report's regulatory footer. The report cites HIPAA 45 CFR §164.308(a)(1), NIST SP 800-30, NIST CSF 2.0, and FDA post-market cybersecurity guidance, and it says the package is for internal use only. MDRA does not decide whether those citations are satisfied. A compliance reviewer reads the saved JSON and the HTML report and records the decision outside the tool.

### Approver

The approver is the authorizing official, often named in the CIO field, with the CISO, clinical engineering director, department chief, legal or compliance review, and privacy officer on the same chain. Phase 4 holds the authorization type, the GRC ticket, the decision date, the expiration, and the conditions. The approver sets the status, for example Pending, Authorized, Conditionally Authorized, or Denied. Conditional authorization is recorded in the conditions text and tracked with POA&M due dates. The tool does not collect a cryptographic signature and it does not file the package with a regulator.

## Workflow-based use

### New device, from intake to a decision

1. Clear the page or open a fresh one and note the assessment id.
2. Complete inventory and classification, including who owns the device clinically and who owns it in clinical engineering and information security.
3. Record the questionnaire request. When the response arrives, fill phase 2, including every domain row you can answer.
4. Set CIA impacts and review the computed cell. Click a selected risk if the review meeting chose one. Write residual-risk text if the team is accepting anything.
5. Enter the authorization type and status. Collect the approval-chain names and dates in the text fields.
6. Add a POA&M row for each finding that still needs an owner.
7. Set the reassessment date and the review frequency.
8. Save the JSON and export the report. The report is the package people read. The JSON is what you load next time.

### Conditional authorization

Use authorization type "Conditional Authorization" for 90 days or 6 months, status Conditionally Authorized or Pending, and put the conditions in the notes. Each condition that has a date becomes a POA&M row. The progress percentage does not by itself mean the conditions are met. COMPLETE means the nine fields are filled and all six phase flags are marked, not that a hospital has accepted the risk.

### Monitoring and incidents

After authorization, phase 6 is the living page. Update the last scan date and the finding count, keep the reassessment date current, and log events in the incident list. Overdue POA&M rows show in the red counter. A due date equal to today is not overdue. Closed and Risk Accepted rows are not overdue.

### Reassessment

When the reassessment date arrives, load the JSON, clear the phase flags you intend to redo, update versions and CVEs, recompute the risk by changing CIA impacts or flags, and export a new report. The assessment id stays whatever was saved unless you clear the session.

### Optional advisory companion

The companion is off by default. The dashboard does not change when it is off, and it does not call a model.

Someone who wants drafts starts a separate local process:

```bash
export MDRA_AI=on
export MDRA_AI_HTTP_TOKEN='choose-a-local-token'
export MDRA_AI_BASE_URL='http://127.0.0.1:11434/v1'   # or another OpenAI-compatible base
export MDRA_AI_MODEL='local'
# optional: export MDRA_AI_API_KEY='...'  or MDRA_AI_API_KEY_FILE=/path/to/key
cargo run -p mdra-ai -- serve --assessment assessment.json --today 2026-06-01
```

The server binds to loopback only (`127.0.0.1:8766` unless `MDRA_AI_HTTP_BIND` says otherwise). Open that address, paste the token, and use the buttons for a risk explanation, a gap summary, a board draft, a clinical draft, a compliance draft, a SOC draft, or a POA&M review. Every answer is a draft. `applied` is false. A person copies anything they want to keep. The process never writes the assessment file.

The same drafts are available without the web page:

```bash
cargo run -p mdra-ai -- draft --assessment assessment.json --kind risk --today 2026-06-01
```

Kinds are `risk`, `gaps`, `board`, `clinical`, `compliance`, `soc`, and `poam`. A remote model host requires HTTPS and `MDRA_AI_ALLOW_REMOTE=on`. The key is read from the environment or from a file path in the environment. It is not stored in the repository and it is redacted from the audit log.

`MDRA_AI=off`, or leaving the variable unset, refuses to start. That is the complete off switch.

## What the numbers are not

The computed label is a worksheet result of the published formula. It is not a CVSS score, not a HIPAA determination, and not permission to connect a device. The selected cell is whatever a person clicked. The report repeats both so a reader can see if they differ.
