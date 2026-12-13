// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

use std::process::Command;

#[test]
fn eval_matches_the_demo_report_golden() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let input = root.join("tests/goldens/demo-saved.json");
    let expected = std::fs::read_to_string(root.join("tests/goldens/demo-report.html")).unwrap();
    let generated_at = "6/1/2026, 3:04:05 PM";
    let output = Command::new(env!("CARGO_BIN_EXE_mdra"))
        .args([
            "eval",
            "--input",
            input.to_str().unwrap(),
            "--today",
            "2026-06-01",
            "--generated-at",
            generated_at,
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let body: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(body["computedRisk"]["label"], "CRITICAL");
    assert_eq!(body["progress"]["pct"], 70);
    assert_eq!(body["findings"]["overdue"], 1);
    assert_eq!(body["findings"]["open"], 5);
    assert_eq!(body["findings"]["closed"], 1);
    assert_eq!(body["report"].as_str().unwrap(), expected);
}
