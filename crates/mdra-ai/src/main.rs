// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! Optional local companion. It reads an exported assessment and drafts text.
//! It does not write the assessment file. It does not start when MDRA_AI is off.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use ai_access::backend::OpenAiCompatible;
use ai_access::mcp::stdio_loop;
use ai_access::server::{serve, token_hash, AppState};
use ai_access::AiConfig;
use mdra_ai::{
    draft_narrative, explain_risk, gap_summary, poam_review, registry_for, SYSTEM_PROMPT,
};
use mdra_core::Assessment;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(Exit::Off(message)) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
        Err(Exit::Fail(message)) => {
            eprintln!("mdra-ai: {message}");
            ExitCode::from(1)
        }
    }
}

enum Exit {
    Off(String),
    Fail(String),
}

fn run() -> Result<(), Exit> {
    let cfg = AiConfig::from_env().map_err(|err| Exit::Fail(err.to_string()))?;
    if !cfg.enabled {
        return Err(Exit::Off(
            "MDRA AI is off. Set MDRA_AI=on to start the companion. With AI off, the dashboard is unchanged and no model endpoint is contacted.".into(),
        ));
    }
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "help".into());
    match command.as_str() {
        "mcp" => mcp(cfg, args),
        "serve" => {
            let runtime =
                tokio::runtime::Runtime::new().map_err(|err| Exit::Fail(err.to_string()))?;
            runtime.block_on(serve_cmd(cfg, args))
        }
        "draft" => draft_cmd(cfg, args),
        "help" | "--help" | "-h" => {
            println!(
                "mdra-ai mcp --assessment FILE [--today YYYY-MM-DD]\n\
                 mdra-ai serve --assessment FILE [--today YYYY-MM-DD]\n\
                 mdra-ai draft --assessment FILE --kind risk|gaps|board|clinical|compliance|soc|poam [--today YYYY-MM-DD]\n\
                 \n\
                 Read-only companion. Drafts require human approval. Not a regulatory determination.\n\
                 Off unless MDRA_AI=on. The model key comes from MDRA_AI_API_KEY or MDRA_AI_API_KEY_FILE."
            );
            Ok(())
        }
        other => Err(Exit::Fail(format!("unknown command {other}"))),
    }
}

struct Opts {
    assessment: PathBuf,
    today: String,
    kind: Option<String>,
}

fn parse_opts(args: impl Iterator<Item = String>) -> Result<Opts, Exit> {
    let mut assessment = None;
    let mut today = None;
    let mut kind = None;
    let mut rest = args.peekable();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--assessment" => {
                assessment = Some(PathBuf::from(need(&mut rest, "--assessment")?));
            }
            "--today" => today = Some(need(&mut rest, "--today")?),
            "--kind" => kind = Some(need(&mut rest, "--kind")?),
            other => return Err(Exit::Fail(format!("unknown argument {other}"))),
        }
    }
    Ok(Opts {
        assessment: assessment.ok_or_else(|| Exit::Fail("--assessment is required".into()))?,
        today: today.unwrap_or_else(utc_today),
        kind,
    })
}

fn load(path: &PathBuf) -> Result<Assessment, Exit> {
    let text =
        fs::read_to_string(path).map_err(|err| Exit::Fail(format!("{}: {err}", path.display())))?;
    Assessment::parse(&text).map_err(|err| Exit::Fail(format!("{}: {err}", path.display())))
}

fn mcp(cfg: AiConfig, args: impl Iterator<Item = String>) -> Result<(), Exit> {
    let _ = cfg;
    let opts = parse_opts(args)?;
    let state = load(&opts.assessment)?;
    let registry = registry_for(state, opts.today);
    stdio_loop(&registry).map_err(|err| Exit::Fail(err.to_string()))
}

async fn serve_cmd(cfg: AiConfig, args: impl Iterator<Item = String>) -> Result<(), Exit> {
    let token = cfg
        .http_token
        .clone()
        .ok_or_else(|| Exit::Fail("set MDRA_AI_HTTP_TOKEN before starting the chat UI".into()))?;
    let opts = parse_opts(args)?;
    let state = load(&opts.assessment)?;
    let backend = OpenAiCompatible::new(
        cfg.base_url.clone(),
        cfg.api_key().map(str::to_string),
        cfg.allow_remote,
    )
    .map_err(|err| Exit::Fail(err.to_string()))?;
    let app = Arc::new(AppState {
        registry: registry_for(state, opts.today),
        token_hash: token_hash(&token),
        backend: Arc::new(backend),
        model: cfg.model.clone(),
        system: SYSTEM_PROMPT.into(),
        audit: ai_access::audit::AuditLog::new(&cfg.audit_path, cfg.secrets()),
        secrets: cfg.secrets(),
    });
    eprintln!(
        "MDRA AI chat on http://{} (loopback only). Drafts are not written to the assessment.",
        cfg.http_bind
    );
    serve(&cfg, app)
        .await
        .map_err(|err| Exit::Fail(err.to_string()))
}

fn draft_cmd(cfg: AiConfig, args: impl Iterator<Item = String>) -> Result<(), Exit> {
    let opts = parse_opts(args)?;
    let kind = opts
        .kind
        .ok_or_else(|| Exit::Fail("--kind is required".into()))?;
    let bytes = fs::read(&opts.assessment).map_err(|err| Exit::Fail(err.to_string()))?;
    let state =
        Assessment::parse(std::str::from_utf8(&bytes).map_err(|err| Exit::Fail(err.to_string()))?)
            .map_err(|err| Exit::Fail(err.to_string()))?;
    let backend = OpenAiCompatible::new(
        cfg.base_url.clone(),
        cfg.api_key().map(str::to_string),
        cfg.allow_remote,
    )
    .map_err(|err| Exit::Fail(err.to_string()))?;
    let proposal = match kind.as_str() {
        "risk" => explain_risk(&state, &backend, &cfg.model),
        "gaps" => gap_summary(&state, &backend, &cfg.model),
        "poam" => poam_review(&state, &opts.today, &backend, &cfg.model),
        "board" | "clinical" | "compliance" | "soc" => {
            draft_narrative(&state, &kind, &backend, &cfg.model)
        }
        other => return Err(Exit::Fail(format!("unknown kind {other}"))),
    }
    .map_err(|err| Exit::Fail(err.to_string()))?;
    let after = fs::read(&opts.assessment).map_err(|err| Exit::Fail(err.to_string()))?;
    if after != bytes {
        return Err(Exit::Fail(
            "refusing to continue: the assessment file changed".into(),
        ));
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&proposal).map_err(|err| Exit::Fail(err.to_string()))?
    );
    Ok(())
}

fn need(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, Exit> {
    args.next()
        .ok_or_else(|| Exit::Fail(format!("{flag} needs a value")))
}

fn utc_today() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    (year as i32, month as u32, day as u32)
}
