// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

// Loads the published dashboard and drives its functions. Characterization
// tests observe this page; they do not reimplement it.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { JSDOM } from "jsdom";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
export const legacyPath = path.join(root, "legacy/mdra-dashboard.html");
export const goldenDir = path.join(root, "tests/goldens");

export const FROZEN_UTC = Date.UTC(2026, 5, 1, 15, 4, 5);
export const GENERATED_AT = "6/1/2026, 3:04:05 PM";
export const REQUIRED = [
  "deviceName",
  "manufacturer",
  "facility",
  "connectivity",
  "dataSensitivity",
  "qRequestDate",
  "qStatus",
  "authType",
  "authStatus",
];

export function loadLegacy() {
  const html = fs.readFileSync(legacyPath);
  return html;
}

export function boot() {
  const html = fs.readFileSync(legacyPath, "utf8");
  const dom = new JSDOM(html, {
    runScripts: "dangerously",
    url: "http://127.0.0.1/",
    pretendToBeVisual: true,
  });
  const w = dom.window;
  w.scrollTo = () => {};
  const Native = w.Date;
  const Fixed = class extends Native {
    constructor(...args) {
      if (args.length === 0) super(FROZEN_UTC);
      else super(...args);
    }
  };
  Fixed.now = () => FROZEN_UTC;
  Fixed.parse = Native.parse;
  Fixed.UTC = Native.UTC;
  w.Date = Fixed;
  w.Date.prototype.toLocaleString = function toLocaleString() {
    return GENERATED_AT;
  };
  w.onload();
  return w;
}

export function readProgress(w) {
  const status = w.document.getElementById("overallStatus");
  return {
    pct: Number.parseInt(w.document.getElementById("progressPct").textContent, 10),
    status: status.textContent,
    className: status.className,
  };
}

export function readRisk(w) {
  const el = w.document.getElementById("computedRisk");
  const cell = w.document.querySelector(".matrix-cell.computed");
  return {
    label: el.textContent,
    className: el.className,
    row: cell ? Number(cell.dataset.row) : null,
    col: cell ? Number(cell.dataset.col) : null,
  };
}

export function setImpacts(w, conf, integ, avail) {
  w.document.getElementById("confImpact").value = conf;
  w.document.getElementById("integImpact").value = integ;
  w.document.getElementById("availImpact").value = avail;
}

export function setFlagCount(w, n) {
  const boxes = [...w.document.querySelectorAll("#cl-flags input")];
  boxes.forEach((cb, i) => {
    cb.checked = i < n;
    w.checklistUpdate(cb);
  });
  return boxes.length;
}

const VALID = {
  deviceName: "Device",
  manufacturer: "Maker",
  facility: "Campus",
  connectivity: "Networked – Wired (Ethernet)",
  dataSensitivity: "HIGH – PHI Stored & Transmitted",
  qRequestDate: "2026-06-01",
  qStatus: "Received – Complete",
  authType: "Full Authorization (≥12 months)",
  authStatus: "Pending – Under Review",
};

export function setFilled(w, n, value) {
  REQUIRED.forEach((id, i) => {
    const el = w.document.getElementById(id);
    if (i < n) el.value = value === undefined ? VALID[id] : value;
    else el.value = "";
  });
}

export function actualFilled(w) {
  return REQUIRED.filter((id) => {
    const el = w.document.getElementById(id);
    return el && el.value && el.value.trim() !== "";
  }).length;
}

export function setCompleted(w, n) {
  for (let i = 1; i <= 6; i += 1) {
    if (i <= n) w.markPhaseComplete(i);
    else w.clearPhase(i);
  }
}

export function captureReport(w) {
  const writes = [];
  w.open = () => ({
    document: {
      write: (html) => writes.push(html),
      close() {},
    },
  });
  w.exportReport();
  return writes[0];
}

export function writeGolden(name, data) {
  fs.mkdirSync(goldenDir, { recursive: true });
  const file = path.join(goldenDir, name);
  if (typeof data === "string") fs.writeFileSync(file, data);
  else fs.writeFileSync(file, `${JSON.stringify(data, null, 2)}\n`);
}

export function readGolden(name) {
  const file = path.join(goldenDir, name);
  const text = fs.readFileSync(file, "utf8");
  if (name.endsWith(".html")) return text;
  return JSON.parse(text);
}
