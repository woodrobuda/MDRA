# MDRA

a practical, open-source workflow tool that transforms the chaotic process of device-level cybersecurity governance into a structured, auditable, and communicable lifecycle. We'll explore the problem it solves, how it generates data for multiple stakeholders, and how it can anchor a device-centric network segmentation (zone architecture) strategy.

This repository is the browser dashboard from that work, with the scoring rules in Rust and WebAssembly, plus an optional local advisory companion that is off unless you start it.

MDRA is educational decision-support. It is not a regulatory determination, not a certification, and not a substitute for review by qualified security, clinical, privacy, or legal personnel. Demo organizations and people are fictitious.

Copyright 2026 Roy Woods. Licensed under the Apache License, Version 2.0. See `LICENSE` and `NOTICE`.

## Use the dashboard

`web/mdra.html` is the single-file page. Serve it and open it:

```bash
python3 -m http.server --directory web 8765
```

The six phases, demo data, JSON save/load, and HTML report match the published dashboard in `legacy/mdra-dashboard.html`. With the companion off, nothing else is added to that workflow. The page does not upload the assessment. It still loads Google Fonts, as the published page did.

Role-based and workflow-based instructions are in `docs/USER_MANUAL.md` and `docs/USER_MANUAL.docx`.

## Build

```bash
cargo test --workspace
bash scripts/build-web.sh
npm ci
npm test
```

`npm test` runs the characterization tests and the wasm parity tests. Rust is pinned in `rust-toolchain.toml`. `wasm-bindgen` 0.2.100 must match the crate.

The native reader prints the computed risk and the report for a saved JSON file:

```bash
cargo run -p mdra-cli -- eval --input tests/goldens/demo-saved.json --today 2026-06-01 --generated-at '6/1/2026, 3:04:05 PM'
```

## Optional companion

Unset `MDRA_AI`, or set it to `off`, and the companion will not start. The dashboard does not change.

```bash
export MDRA_AI=on
export MDRA_AI_HTTP_TOKEN='choose-a-local-token'
cargo run -p mdra-ai -- serve --assessment assessment.json
```

Drafts are advisory and read-only. A person approves anything that is kept. The model key, if you use one, comes from `MDRA_AI_API_KEY` or `MDRA_AI_API_KEY_FILE`. Details are in `docs/DEVELOPER_SPEC.md`.

## Source

The original dashboard is Roy Woods's code, published at <https://substack.com/@woodrobuda/note/p-200518191>. The copy in `legacy/` is unchanged. SHA-256 `92e555354d8ba40cd9659e0b53a0df82baa6756aff1a5b83de96119e92dc50c4`.
