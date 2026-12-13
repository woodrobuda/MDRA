// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! Native reader for an exported MDRA assessment.
//!
//! `mdra eval --input assessment.json` prints the computed risk, progress,
//! finding counters, and the HTML report. It does not contact a network and
//! it does not modify the file.

use std::env;
use std::fs;
use std::process::ExitCode;

use mdra_core::dateutil::ymd_to_utc_ms;
use mdra_core::findings::finding_summary;
use mdra_core::progress::{completed_count, filled_count, progress};
use mdra_core::risk::{compute_risk, flag_count};
use mdra_core::{demo_state_json, render_report, Assessment};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("mdra: {err}");
            ExitCode::from(1)
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "help".into());
    match command.as_str() {
        "demo" => {
            print!("{}", demo_state_json());
            Ok(())
        }
        "eval" => eval(args),
        "help" | "--help" | "-h" => {
            println!(
                "mdra eval --input FILE [--today YYYY-MM-DD] [--generated-at TEXT]\n\
                 mdra demo\n\
                 \n\
                 Reads an assessment JSON file and prints computed risk, progress,\n\
                 finding counters, and the HTML report. Educational decision-support.\n\
                 Not a regulatory determination."
            );
            Ok(())
        }
        other => Err(format!("unknown command {other}")),
    }
}

fn eval(args: impl Iterator<Item = String>) -> Result<(), String> {
    let mut input = None;
    let mut today = None;
    let mut generated_at = None;
    let mut rest = args.peekable();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--input" => input = Some(need(&mut rest, "--input")?),
            "--today" => today = Some(need(&mut rest, "--today")?),
            "--generated-at" => generated_at = Some(need(&mut rest, "--generated-at")?),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let input = input.ok_or_else(|| "--input is required".to_string())?;
    let text = fs::read_to_string(&input).map_err(|err| format!("{input}: {err}"))?;
    let state = Assessment::parse(&text).map_err(|err| format!("{input}: {err}"))?;
    let today = today.unwrap_or_else(|| "1970-01-01".into());
    let today_ms = ymd_to_utc_ms(&today).ok_or_else(|| format!("bad --today {today}"))?;
    let generated_at = generated_at.unwrap_or_else(|| "unspecified".into());
    let risk = compute_risk(
        state.field("confImpact"),
        state.field("integImpact"),
        state.field("availImpact"),
        flag_count(&state.checks),
    );
    let progress = progress(
        filled_count(&state.fields),
        completed_count(&state.phase_complete),
    );
    let findings = finding_summary(&state.findings, today_ms);
    let report = render_report(&state, &generated_at);
    let out = serde_json::json!({
        "computedRisk": risk,
        "progress": progress,
        "findings": findings,
        "report": report,
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&out).map_err(|err| err.to_string())?
    );
    Ok(())
}

fn need(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, String> {
    args.next().ok_or_else(|| format!("{flag} needs a value"))
}
