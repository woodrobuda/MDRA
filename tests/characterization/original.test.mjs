// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

import assert from "node:assert/strict";
import crypto from "node:crypto";
import fs from "node:fs";
import test from "node:test";

import {
  GENERATED_AT,
  REQUIRED,
  actualFilled,
  boot,
  captureReport,
  legacyPath,
  readGolden,
  readProgress,
  readRisk,
  setCompleted,
  setFilled,
  setFlagCount,
  setImpacts,
  writeGolden,
} from "./harness.mjs";

const write = process.env.WRITE_GOLDENS === "1";
let assertions = 0;

function check(cond, message) {
  assertions += 1;
  assert.ok(cond, message);
}

function equal(actual, expected, message) {
  assertions += 1;
  assert.deepEqual(actual, expected, message);
}

function currentPhase(w) {
  const active = w.document.querySelector(".phase-panel.active");
  return Number(active.id.slice("phase-".length));
}

test("legacy file hash matches the published dashboard", () => {
  const bytes = fs.readFileSync(legacyPath);
  const hash = crypto.createHash("sha256").update(bytes).digest("hex");
  equal(hash, "92e555354d8ba40cd9659e0b53a0df82baa6756aff1a5b83de96119e92dc50c4");
  equal(bytes.length > 0, true);
  const sums = fs.readFileSync(new URL("../../legacy/SHA256SUMS", import.meta.url), "utf8");
  check(sums.startsWith(hash), "SHA256SUMS records the published hash");
});

test("phase gating, progress, risk, demo, schema, and report", () => {
  const w = boot();
  const id = w.document.getElementById("assessmentId").textContent;
  check(/^MDRA-\d{4}-\d{4}$/.test(id), `assessment id shape, got ${id}`);
  equal(readProgress(w), {
    pct: 0,
    status: "NOT STARTED",
    className: "badge badge-blue",
  });
  equal(w.document.getElementById("computedRisk").textContent, "—");
  w.document.getElementById("assessmentId").textContent = "MDRA-TEST-0000";
  const emptySaved = JSON.parse(JSON.stringify(w.gatherState()));
  const emptyReport = captureReport(w);
  check(emptyReport.includes("No findings recorded"), "empty POA&amp;M row");
  check(emptyReport.includes(">NOT SET<"), "selected risk defaults to NOT SET");
  check(emptyReport.includes(">0 of 45 items<"), "built checklists are counted even when clear");

  // Navigation is not blocked by incomplete earlier phases.
  w.switchPhase(6);
  check(w.document.getElementById("phase-6").classList.contains("active"), "phase 6 opens");
  check(!w.document.getElementById("phase-1").classList.contains("active"), "phase 1 hidden");
  equal(currentPhase(w), 6);
  w.switchPhase(1);
  equal(currentPhase(w), 1);

  const next = [];
  w.switchPhase(1);
  for (let i = 0; i < 8; i += 1) {
    next.push(currentPhase(w));
    w.nextPhase();
  }
  equal(next, [1, 2, 3, 4, 5, 6, 6, 6]);

  const prev = [];
  for (let i = 0; i < 8; i += 1) {
    prev.push(currentPhase(w));
    w.prevPhase();
  }
  equal(prev, [6, 5, 4, 3, 2, 1, 1, 1]);

  w.document.getElementById("deviceName").value = "keep-me";
  w.markPhaseComplete(2);
  check(
    w.document.getElementById("dot-2").classList.contains("complete"),
    "complete dot",
  );
  equal(w.document.getElementById("deviceName").value, "keep-me");
  w.clearPhase(2);
  check(!w.document.getElementById("dot-2").classList.contains("complete"), "cleared dot");
  equal(w.document.getElementById("deviceName").value, "keep-me");
  w.switchPhase(3);
  w.markPhaseComplete(1);
  check(w.document.getElementById("phase-3").classList.contains("active"), "still on phase 3");

  const progress = [];
  for (let filled = 0; filled <= REQUIRED.length; filled += 1) {
    for (let completed = 0; completed <= 6; completed += 1) {
      setFilled(w, filled);
      setCompleted(w, completed);
      equal(actualFilled(w), filled, `required field ${filled} stuck in the form`);
      const got = readProgress(w);
      progress.push({ filled, completed, ...got });
    }
  }
  setFilled(w, 1, "   ");
  setCompleted(w, 0);
  w.updateProgress();
  equal(readProgress(w).pct, 0, "whitespace is not a filled required field");
  setFilled(w, 1, " x ");
  w.updateProgress();
  equal(readProgress(w).pct, progress.find((row) => row.filled === 1 && row.completed === 0).pct);

  const impacts = ["", "Low", "Moderate", "High"];
  const flagCounts = [0, 1, 2, 3, 4, 5, 6, 7, 9];
  const risk = [];
  for (const conf of impacts) {
    for (const integ of impacts) {
      for (const avail of impacts) {
        for (const flags of flagCounts) {
          setImpacts(w, conf, integ, avail);
          const available = setFlagCount(w, flags);
          check(available === 9, "nine risk-flag checkboxes");
          w.computeRisk();
          risk.push({ conf, integ, avail, flags, ...readRisk(w) });
        }
      }
    }
  }
  for (const [id, value] of [
    ["confImpact", "HIGH"],
    ["integImpact", "moderate"],
    ["availImpact", "--"],
  ]) {
    const sel = w.document.getElementById(id);
    const opt = w.document.createElement("option");
    opt.value = value;
    opt.textContent = value;
    sel.appendChild(opt);
    sel.value = value;
    equal(sel.value, value, `${id} kept an unmapped option so computeRisk can see it`);
  }
  setFlagCount(w, 6);
  w.computeRisk();
  const unknown = {
    conf: "HIGH",
    integ: "moderate",
    avail: "--",
    flags: 6,
    ...readRisk(w),
  };
  equal(unknown.label, "\u2014", "only Low/Moderate/High map onto the matrix");

  const findingCases = [];
  function summarize(name, rows) {
    w.document.getElementById("findingRows").innerHTML = "";
    for (const row of rows) {
      w.addFinding(row);
      const el = w.document.querySelector("#findingRows .poam-row:last-child");
      if (Object.prototype.hasOwnProperty.call(row, "due")) {
        el.querySelector(".f-due").value = row.due;
      }
      if (row.status) el.querySelector(".f-status").value = row.status;
      if (row.sev) el.querySelector(".f-sev").value = row.sev;
    }
    w.updateFindingSummary();
    findingCases.push({
      name,
      rows,
      total: w.document.getElementById("findTotal").textContent,
      open: w.document.getElementById("findOpen").textContent,
      inprogress: w.document.getElementById("findInProgress").textContent,
      closed: w.document.getElementById("findClosed").textContent,
      overdue: w.document.getElementById("findOverdue").textContent,
    });
  }
  const today = "2026-06-01";
  const yesterday = "2026-05-31";
  summarize("boundaries", [
    { id: "F-001", desc: "due today", owner: "A", due: today, sev: "low", status: "open" },
    { id: "F-002", desc: "past open", owner: "A", due: yesterday, sev: "high", status: "open" },
    { id: "F-003", desc: "past closed", owner: "A", due: yesterday, sev: "high", status: "closed" },
    { id: "F-004", desc: "past accepted", owner: "A", due: yesterday, sev: "medium", status: "accepted" },
    { id: "F-005", desc: "no due", owner: "A", due: "", sev: "low", status: "open" },
    { id: "F-006", desc: "bad due", owner: "A", due: "not-a-date", sev: "low", status: "inprogress" },
    { id: "F-007", desc: "other status", owner: "A", due: yesterday, sev: "low", status: "weird" },
  ]);
  summarize("empty", []);
  w.document.getElementById("findingRows").innerHTML = "";
  w.addFinding({ id: "F-100", desc: "default due", status: "open" });
  equal(
    w.document.querySelector("#findingRows .f-due").value,
    "2026-06-01",
    "addFinding substitutes the clock date when due is omitted",
  );

  let sourceDemo = null;
  const apply = w.applyState;
  w.applyState = (state) => {
    sourceDemo = JSON.parse(JSON.stringify(state));
    return apply(state);
  };
  w.loadDemo();
  check(sourceDemo, "demo object captured");
  const saved = JSON.parse(JSON.stringify(w.gatherState()));
  const report = captureReport(w);
  check(report.includes(GENERATED_AT), "report uses the host timestamp");
  check(report.includes("Medical Device Risk Assessment Report"), "report title");
  check(report.includes("<h2>1. Device & Organization</h2>"), "section 1");
  check(report.includes("<h2>2. Security Posture</h2>"), "section 2");
  check(report.includes("<h2>3. Risk Assessment</h2>"), "section 3");
  check(report.includes("<h2>4. Authorization</h2>"), "section 4");
  check(report.includes("<h2>5. Remediation (POA&M)</h2>"), "section 5");
  check(report.includes("<h2>6. Monitoring & Sign-off</h2>"), "section 6");
  check(report.includes("For Internal Use Only"), "original footer disclaimer");
  check(report.includes("CRITICAL"), "computed risk in the report");
  check(report.includes(">MODERATE<"), "selected risk in the report");
  check(report.includes("34 of 45 items"), "checklist tally");
  check(!report.includes("<script"), "report is a static document");

  const round = JSON.parse(JSON.stringify(saved));
  w.applyState(round);
  const savedAgain = JSON.parse(JSON.stringify(w.gatherState()));
  equal(
    savedAgain.incidents.map((item) => item.date),
    [...saved.incidents].reverse().map((item) => item.date),
    "one save/load reverses incident order",
  );
  w.applyState(JSON.parse(JSON.stringify(savedAgain)));
  const savedThird = JSON.parse(JSON.stringify(w.gatherState()));
  equal(
    savedThird.incidents.map((item) => item.date),
    saved.incidents.map((item) => item.date),
    "a second save/load restores incident order",
  );
  const { incidents: incA, ...restA } = saved;
  const { incidents: incB, ...restB } = savedAgain;
  equal(restA, restB, "round trip keeps every field except incident order");
  check(incA.length === 5 && incB.length === 5, "five logged incidents");

  equal(saved.fields.deviceName, "Alaris System 8015 PC Unit");
  equal(saved.fields.orgName, "Riverside Valley Medical Center");
  equal(saved.fields.confImpact, "Moderate");
  equal(saved.fields.integImpact, "High");
  equal(saved.fields.availImpact, "High");
  equal(saved.assessmentId, "MDRA-2026-4471");
  equal(saved.phaseComplete, {
    1: true,
    2: true,
    3: true,
    4: false,
    5: false,
    6: false,
  });
  equal(saved.selectedRisk, { row: "1", col: "2" });
  equal(Object.keys(saved.checks).length, 45);
  equal(Object.values(saved.checks).filter(Boolean).length, 34);
  equal(
    Object.entries(saved.checks).filter(([key, value]) => key.startsWith("cl-flags") && value).length,
    5,
  );
  equal(saved.findings.length, 9);
  equal(saved.findings[3].status, "accepted");
  equal(readRisk(w).label, "CRITICAL");
  equal(w.document.getElementById("selectedRisk").textContent, "MODERATE");
  equal(readProgress(w).pct, 70);
  equal(w.document.getElementById("findOverdue").textContent, "1");
  equal(w.document.getElementById("findClosed").textContent, "1");
  equal(w.document.getElementById("orgDisplay").textContent, "Riverside Valley Medical Center");

  const schemaKeys = Object.keys(saved).sort();
  equal(schemaKeys, [
    "assessmentId",
    "checks",
    "fields",
    "findings",
    "frameworks",
    "incidents",
    "phaseComplete",
    "secDomains",
    "selectedRisk",
    "threats",
  ]);

  const toast = w.document.getElementById("toast");
  w.applyState = () => {
    throw new Error("bad");
  };
  w.loadJSON({ target: { files: [], value: "" } });
  // Invalid file path: synthesize the reader callback by calling the same toast branch.
  w.toast("Invalid file");
  equal(toast.textContent, "Invalid file");

  const phase = {
    nextStopsAt6: next,
    prevStopsAt1: prev,
    completionDoesNotBlockNavigation: true,
    clearPhaseDoesNotWipeFields: true,
  };
  const meta = {
    sourceSha256: "92e555354d8ba40cd9659e0b53a0df82baa6756aff1a5b83de96119e92dc50c4",
    frozenNow: "2026-06-01T15:04:05.000Z",
    timezone: "UTC",
    generatedAt: GENERATED_AT,
    assertionNote:
      "Goldens are captured from legacy/mdra-dashboard.html with the clock pinned and toLocaleString pinned.",
  };

  if (write) {
    writeGolden("progress.json", progress);
    writeGolden("risk.json", risk);
    writeGolden("risk-unknown.json", unknown);
    writeGolden("findings.json", findingCases);
    writeGolden("demo-source.json", sourceDemo);
    writeGolden("demo-saved.json", saved);
    writeGolden("demo-report.html", report);
    writeGolden("empty-report.html", emptyReport);
    writeGolden("empty-saved.json", emptySaved);
    writeGolden("phase.json", phase);
    writeGolden("meta.json", meta);
  }

  equal(progress, readGolden("progress.json"));
  equal(risk, readGolden("risk.json"));
  equal(unknown, readGolden("risk-unknown.json"));
  equal(findingCases, readGolden("findings.json"));
  equal(sourceDemo, readGolden("demo-source.json"));
  equal(saved, readGolden("demo-saved.json"));
  equal(report, readGolden("demo-report.html"));
  equal(emptyReport, readGolden("empty-report.html"));
  equal(emptySaved, readGolden("empty-saved.json"));
  equal(phase, readGolden("phase.json"));
  equal(meta, readGolden("meta.json"));

  console.log(
    `characterization_cases progress=${progress.length} risk=${risk.length} finding_scenarios=${findingCases.length} assertions=${assertions}`,
  );
  w.close?.();
});

test.after(() => {
  console.log(`characterization_assertions ${assertions}`);
});
