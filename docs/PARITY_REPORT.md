<!-- Copyright 2026 Roy Woods -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Parity report

Compared the Rust and WebAssembly port to `legacy/mdra-dashboard.html` (SHA-256 `92e555354d8ba40cd9659e0b53a0df82baa6756aff1a5b83de96119e92dc50c4`, 999 lines). Goldens were captured from that file in jsdom with the clock pinned to 2026-06-01T15:04:05Z, `TZ=UTC`, and `toLocaleString` pinned to `6/1/2026, 3:04:05 PM`.

## Result

| set | rows | result |
|---|---:|---|
| Progress table (filled 0–9 × completed phases 0–6) | 70 | match |
| Risk table (4 impact values × 3 axes × 9 flag counts) | 576 | match |
| Unmapped CIA strings (`HIGH`, `moderate`, `--`) | 1 | match |
| POA&M boundary scenarios | 2 | match |
| Demo HTML report | 1 | match, byte for byte |
| Empty HTML report | 1 | match, byte for byte |
| Published demo object and phase next/prev | 1 | match |
| `mdra eval` on the saved demo | 1 | match |
| wasm `evaluate_json` on the demo and the empty file | 2 | match |

**Match / gap / fail: match on every golden row, 0 gap, 0 fail.**

Characterization run: 723 assertions, 2 node tests (`npm run test:char`). Wasm parity: 3 node tests. Rust workspace: 20 tests. Headless Chrome opened `web/mdra.html`, booted to NOT STARTED / 0% / em dash, then Load Demo showed CRITICAL computed risk, MODERATE selected risk, 70% progress, the demo device and organization, and a report that contains the original title, CRITICAL, and "For Internal Use Only".

## What was preserved on purpose

These match the published script. They are not scored as gaps.

- Navigation is not blocked by incomplete phases. Clear phase resets the flag and leaves the fields.
- The script computes an impact column and never reads it. The matrix column is the flag-count likelihood. High / Moderate / Low map to rows 0 / 2 / 3.
- Risk Accepted increments the closed counter. Any other status that is not `open` or `inprogress` does too. A due date equal to today is not overdue. An unparseable due date is not overdue.
- One save/load reverses incident order. A second round trip restores it.
- The report inserts field text without HTML escaping.
- The visible footer and the report footer keep "For Internal Use Only" and the original citations.

## WebAssembly

The rules in wasm match the same goldens as the native crate, including both HTML reports. WASM is not a worse place for this logic: the functions are pure, and the page still owns the DOM. The cost is a build (`scripts/build-web.sh`) and a larger single file because the module is inlined. The published JavaScript file stays in `legacy/` untouched and is what the characterization tests execute.

## Security scan

Scanned from this branch. No credentials are stored in the tree. The companion does not edit an assessment.

| check | result |
|---|---|
| `cargo audit` 0.23.0 | passed (exit 0). 157 crate dependencies. No vulnerability advisories after `quinn-proto` 0.11.19. |
| `cargo deny check` 0.22.3 | passed (`advisories ok, bans ok, licenses ok, sources ok`). |
| `npm audit --audit-level=moderate` | passed. `found 0 vulnerabilities` (`jsdom` 25.0.1 is the only direct dependency). |
| `cargo test --workspace` | 20 passed |
| `npm test` | characterization 723 assertions; wasm parity 3 tests passed |
| `python3 scripts/check_disclaimer.py` | passed (`disclaimer OK`) |

`cargo audit` ignores `RUSTSEC-2025-0134` in `.cargo/audit.toml`. `rustls-pemfile` 2.2.0 is unmaintained and has no patched release. It is pulled in by `reqwest` for PEM parsing. MDRA does not call it. `quinn-proto` was moved to 0.11.19, which is the patched line for the advisories that applied to 0.11.9. `cargo deny` does not list that unmaintained id as a failing advisory, so it is not ignored there (an unused ignore warns).

`cargo deny` warnings that do not fail the check: license allowances this graph does not use (`BSD-2-Clause`, `Zlib`, `Unicode-DFS-2016`, `CC0-1.0`, `MPL-2.0`).

## Docs

- `docs/USER_MANUAL.md` and `docs/USER_MANUAL.docx` — assessor, biomed / clinical engineering, CISO / SOC, compliance, and approver, plus intake, conditional authorization, monitoring, reassessment, and the optional companion.
- `docs/DEVELOPER_SPEC.md` — layout, the rules that must not drift, CLI, wasm, and the AI switch.
- `LICENSE`, `NOTICE`, and the updated `README.md`.

## Owner decisions

- The educational disclaimer is in the manual, the README, the AI prompt, and an HTML comment on the template. The visible dashboard footer and the report footer are unchanged so the golden report still matches. Say if that disclaimer should also be printed on the page.
- The report still does not escape HTML, because the published page does not. A JSON file can therefore put markup into the report tab.
- Incident order still reverses across one save and load.
