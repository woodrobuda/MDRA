// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

import assert from "node:assert/strict";
import { createRequire } from "node:module";
import fs from "node:fs";
import test from "node:test";

const require = createRequire(import.meta.url);
const mdra = require("../../web/pkg-node/mdra_wasm.cjs");

const root = new URL("../../", import.meta.url);

function golden(name) {
  return fs.readFileSync(new URL(`tests/goldens/${name}`, root), "utf8");
}

test("wasm evaluate matches the demo and empty report goldens", () => {
  const generatedAt = JSON.parse(golden("meta.json")).generatedAt;
  const demo = mdra.evaluate_json(golden("demo-saved.json"), "2026-06-01", generatedAt);
  const demoOut = JSON.parse(demo);
  assert.equal(demoOut.computedRisk.label, "CRITICAL");
  assert.equal(demoOut.progress.pct, 70);
  assert.equal(demoOut.findings.overdue, 1);
  assert.equal(demoOut.findings.open, 5);
  assert.equal(demoOut.findings.closed, 1);
  assert.equal(demoOut.report, golden("demo-report.html"));

  const empty = JSON.parse(mdra.evaluate_json(golden("empty-saved.json"), "2026-06-01", generatedAt));
  assert.equal(empty.report, golden("empty-report.html"));
  assert.equal(empty.computedRisk.label, "\u2014");
  assert.equal(empty.progress.pct, 0);
});

test("wasm risk and progress samples match the tables", () => {
  const risk = JSON.parse(golden("risk.json"));
  for (const row of risk) {
    const got = JSON.parse(mdra.compute_risk_json(row.conf, row.integ, row.avail, row.flags));
    assert.equal(got.label, row.label);
    assert.equal(got.className, row.className);
    assert.equal(got.row, row.row);
    assert.equal(got.col, row.col);
  }
  const progress = JSON.parse(golden("progress.json"));
  for (const row of progress) {
    const got = JSON.parse(mdra.progress_counts_json(row.filled, row.completed));
    assert.equal(got.pct, row.pct);
    assert.equal(got.status, row.status);
  }
});

test("the browser template calls wasm and does not keep the scoring formula", () => {
  const html = fs.readFileSync(new URL("../../web/mdra.template.html", import.meta.url), "utf8");
  assert.match(html, /mdra\.compute_risk_json/);
  assert.match(html, /mdra\.progress_json/);
  assert.match(html, /mdra\.finding_summary_json/);
  assert.match(html, /mdra\.render_report_html/);
  assert.match(html, /mdra\.demo_json/);
  assert.doesNotMatch(html, /flags >= 6 \? 4/);
  assert.doesNotMatch(html, /MDRA_AI/);
  assert.match(html, /Not a regulatory determination/);
});
