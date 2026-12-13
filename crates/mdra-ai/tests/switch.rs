// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

use std::process::Command;

#[test]
fn ai_off_does_not_modify_the_assessment_or_contact_a_model() {
    let path = std::env::temp_dir().join(format!("mdra-ai-off-{}.json", std::process::id()));
    let body = b"{\"assessmentId\":\"MDRA-TEST-0000\"}\n";
    std::fs::write(&path, body).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_mdra-ai"))
        .env_remove("MDRA_AI")
        .env_remove("MDRA_AI_CONFIG")
        .env_remove("MDRA_AI_API_KEY")
        .args([
            "draft",
            "--assessment",
            path.to_str().unwrap(),
            "--kind",
            "risk",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("off"), "{stderr}");
    assert!(output.stdout.is_empty());
    assert_eq!(std::fs::read(&path).unwrap(), body);
    let _ = std::fs::remove_file(&path);
}
