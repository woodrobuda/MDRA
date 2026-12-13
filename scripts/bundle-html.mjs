// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

// Inline the wasm glue and module bytes into one HTML file.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const template = fs.readFileSync(path.join(root, "web/mdra.template.html"), "utf8");
let glue = fs.readFileSync(path.join(root, "web/pkg/mdra_wasm.js"), "utf8");
glue = glue.replace(/^export function /gm, "function ");
glue = glue.replace(/^export \{ initSync \};\nexport default __wbg_init;\n?/, "");
const wasm = fs.readFileSync(path.join(root, "web/pkg/mdra_wasm_bg.wasm"));
const b64 = wasm.toString("base64");
const boot = `<script type="module">
${glue}
const bytes = Uint8Array.from(atob(${JSON.stringify(b64)}), (c) => c.charCodeAt(0));
await __wbg_init({ module_or_path: bytes });
window.mdra = {
  compute_risk_json,
  progress_json,
  progress_counts_json,
  finding_summary_json,
  render_report_html,
  demo_json,
  risk_matrix_json,
  evaluate_json
};
bootMdra();
</script>
`;
if (!template.includes("<!-- MDRA_WASM -->")) {
  throw new Error("template is missing the wasm marker");
}
const html = template.replace("<!-- MDRA_WASM -->", boot);
const dest = path.join(root, "web/mdra.html");
fs.writeFileSync(dest, html);
console.log(`wrote ${dest} (${html.length} bytes)`);
