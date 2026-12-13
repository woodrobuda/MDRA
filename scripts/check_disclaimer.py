# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
"""The advisory text must keep the educational disclaimer."""

from pathlib import Path

root = Path(__file__).resolve().parents[1]
required = "Not a regulatory determination"
files = [
    root / "crates/mdra-ai/src/lib.rs",
    root / "crates/ai_access/src/ui.html",
    root / "docs/USER_MANUAL.md",
    root / "README.md",
]
missing = [
    str(path.relative_to(root))
    for path in files
    if required.lower() not in path.read_text().lower()
]
if missing:
    raise SystemExit(f"missing disclaimer in {', '.join(missing)}")
prompt = (root / "crates/mdra-ai/src/lib.rs").read_text()
for banned in ("this device is safe", "this device is authorized", "place an order"):
    if banned in prompt.lower():
        raise SystemExit(f"advisory prompt contains {banned!r}")
print("disclaimer OK")
