<!-- Copyright 2026 Roy Woods -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Developer specification

MDRA is a faithful port of the published single-file dashboard. The original file stays at `legacy/mdra-dashboard.html` and is not edited. SHA-256 `92e555354d8ba40cd9659e0b53a0df82baa6756aff1a5b83de96119e92dc50c4` is recorded in `legacy/SHA256SUMS` and checked by the characterization tests.

The product is educational decision-support. It is not a regulatory determination. New source files carry `Copyright 2026 Roy Woods` and `SPDX-License-Identifier: Apache-2.0`.

## Layout

| path | role |
|---|---|
| `legacy/mdra-dashboard.html` | Published dashboard, byte-for-byte. Reference for behavior. |
| `tests/characterization/` | jsdom tests that drive that file and compare it to goldens. |
| `tests/goldens/` | Outputs captured from the published file with the clock pinned. |
| `crates/mdra-core` | Rust rules: risk, progress, findings, report HTML, demo JSON. |
| `crates/mdra-cli` | `mdra` binary. Reads assessment JSON, prints risk, counters, and the report. |
| `crates/mdra-wasm` | `wasm-bindgen` exports of the same rules. |
| `web/mdra.template.html` | Dashboard UI. DOM and CSS from the original. Scoring calls the wasm exports. |
| `web/mdra.html` | That template with the wasm module inlined, so the page is one file. |
| `crates/ai_access` | Optional companion plumbing, adapted from woodrobuda/riaguard. |
| `crates/mdra-ai` | MDRA facts and drafts, plus the `mdra-ai` binary. |
| `docs/` | This spec, the user manual, and the parity report. |

## Rules that must not drift

Characterization tests load the legacy file in jsdom. They do not reimplement it. Goldens cover:

- Phase navigation. Next stops at 6, previous stops at 1. Any phase opens even when earlier phases are incomplete. Clear phase resets the flag and does not wipe fields.
- The 10×7 progress table (filled count 0–9, completed phases 0–6), including whitespace not counting as filled.
- The risk table: each combination of blank / Low / Moderate / High for the three impacts, and flag counts 0, 1, 2, 3, 4, 5, 6, 7, and 9. Unmapped strings do not score.
- POA&M boundaries on 2026-06-01 UTC: due today is not overdue, a bad date is not overdue, closed and accepted are not overdue, any other status counts as closed and can be overdue.
- The demo object, the saved JSON after Load Demo, one save/load reversing incident order, and a second round trip restoring it.
- The demo HTML report and the empty HTML report, byte for byte, with the timestamp pinned to `6/1/2026, 3:04:05 PM`.

`mdra-core` tests and the wasm Node build compare against those files. A change to a threshold or a label that does not match the legacy file fails CI.

The published script computes an impact column and never reads it. The matrix column is the flag count. The port keeps that.

The report inserts field text the way the page does, without HTML escaping. That matches the golden. A saved file that contains markup will show that markup in the report.

## CLI

```bash
cargo run -p mdra-cli -- eval --input tests/goldens/demo-saved.json \
  --today 2026-06-01 --generated-at '6/1/2026, 3:04:05 PM'
```

Prints JSON with `computedRisk`, `progress`, `findings`, and `report`. `--today` is the local date the overdue comparison uses, as UTC midnight, which matches the page when the browser's local midnight is that UTC instant. `mdra demo` prints the published demo object.

## WebAssembly

```bash
bash scripts/build-web.sh
```

This release-builds `mdra-wasm` for `wasm32-unknown-unknown`, runs `wasm-bindgen` 0.2.100 for the web and Node targets, and inlines the module into `web/mdra.html`. The UI calls `compute_risk_json`, `progress_json`, `finding_summary_json`, `render_report_html`, and `demo_json`. It does not keep a second copy of the scoring formula.

The CLI version and the crate version must stay the same.

## AI companion

Adapted from `woodrobuda/riaguard` branch `cursor/rust-port-9425` (`crates/ai_access`), same owner, Apache-2.0. Environment names are `MDRA_AI*` instead of `RIAGUARD_AI*`. There is no order placement and no investment-advice wording.

Off unless `MDRA_AI=on` (also `1` or `true`). `MDRA_AI=off` wins over a config file. Unset is off. With it off, `mdra-ai` exits 2, does not bind a port, and does not read a model URL. The dashboard has no AI control, so it matches the published page.

When on:

- Backend is OpenAI-compatible `POST {base}/chat/completions`. Default base `http://127.0.0.1:11434/v1`, default model `local`. Loopback HTTP is allowed. Any other host needs HTTPS and `MDRA_AI_ALLOW_REMOTE=on`.
- The key comes from `MDRA_AI_API_KEY` or `MDRA_AI_API_KEY_FILE`. `Debug` prints `[REDACTED]`. The audit log redacts bearer tokens, `sk-` keys, and assignment-style secrets.
- MCP is newline-delimited JSON-RPC on stdio (`mdra-ai mcp`) and `POST /mcp` on loopback. Tools: `mdra_phases`, `mdra_flags`, `mdra_risk`, `mdra_findings`, `mdra_incidents`, `mdra_gaps`, `mdra_poam_review`. Registering a tool that is not read-only returns an error.
- `GET /` is a small chat page. `POST /api/chat` requires `Authorization: Bearer` equal to `MDRA_AI_HTTP_TOKEN`.
- Draft kinds: risk explanation (CIA impacts and checked flags), gap summary (vendor-response gap, No domain answers, raised flags), stakeholder narratives (board, clinical, compliance, SOC), and a POA&M review (overdue findings, risk-accepted items with a blank residual justification, reassessment date). Each result is a proposal with `requires_human_approval: true` and `applied: false`.
- Tests use `MockBackend`. CI does not call a model.

"Risk accepted missing justification" means a finding whose status is `accepted` while `residualJustification` is blank. The published finding rows have no per-finding justification field, so the shared residual-risk text is the justification the review checks.

## Build and test

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
bash scripts/build-web.sh
npm ci
npm run test:char
npm run test:wasm
python3 scripts/check_disclaimer.py
```

Rust is pinned in `rust-toolchain.toml`. Node tests set `TZ=UTC`.

## Security scan

`.github/workflows/ci.yml` runs `cargo audit`, `cargo deny check`, and `npm audit`. `npm` dependencies are the characterization test's `jsdom` only. See `docs/PARITY_REPORT.md` for the latest local results.

## Deviations

- The dashboard is one HTML file with the wasm module inlined, instead of a script tag full of JavaScript scoring. The visible controls match the published page. AI is not on that page.
- The educational disclaimer is in this spec, the user manual, the README, the AI prompt, and an HTML comment on the template. The visible footer and the report footer keep the original "For Internal Use Only" line so the golden report still matches.
- Incident order still reverses on a single save/load. That is recorded as behavior, not fixed.
- Overdue comparison is `Date.parse(YYYY-MM-DD) < local midnight`, implemented by passing the page's local midnight in milliseconds into wasm. The native CLI takes `--today` as that calendar date at UTC midnight.
