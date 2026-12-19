//! `cargo xtask gate` — canonical ORR_DESKTOP gate in one command:
//! `fmt --check` → `clippy --all-targets` → `test` → `deny` (when
//! `deny.toml` exists and cargo-deny is installed; otherwise an honest
//! SKIP). Std-only, no extra dependencies. Prints per-step timing and a
//! PASS/FAIL summary; exit code is non-zero when any step fails.

use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::Instant;

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

/// Run one gate step, inheriting stdout/stderr; returns true on success.
fn step(name: &str, args: &[&str]) -> bool {
    println!("\n== gate: {name} (cargo {}) ==", args.join(" "));
    let started = Instant::now();
    let ok = match Command::new(cargo()).args(args).status() {
        Ok(status) => status.success(),
        Err(err) => {
            eprintln!("gate: {name}: cannot spawn cargo: {err}");
            false
        }
    };
    println!(
        "== gate: {name}: {} in {:.1}s ==",
        if ok { "PASS" } else { "FAIL" },
        started.elapsed().as_secs_f64()
    );
    ok
}

/// cargo-deny present? `cargo deny --version` exits 0 only when installed.
fn deny_available() -> bool {
    Command::new(cargo())
        .args(["deny", "--version"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

/// Graph targets declared in deny.toml `[graph] targets = [...]`.
/// Ecosystem canon: deny is checked per graph (`--target <triple> check
/// licenses bans`); one combined run unifies features across targets and
/// invents phantom errors, and advisories stay with the rustsec/OSV radar.
fn deny_targets() -> Vec<String> {
    let Ok(text) = std::fs::read_to_string("deny.toml") else {
        return Vec::new();
    };
    let mut targets = Vec::new();
    let mut in_targets = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with("targets") && line.contains('[') {
            in_targets = true;
        }
        if in_targets {
            for part in line.split('"').skip(1).step_by(2) {
                targets.push(part.to_string());
            }
            if line.contains(']') {
                break;
            }
        }
    }
    targets
}

/// Deny step: per-graph `licenses bans`, or one combined run when
/// deny.toml declares no graph targets.
fn deny_step() -> bool {
    let targets = deny_targets();
    if targets.is_empty() {
        return step("deny", &["deny", "check", "licenses", "bans"]);
    }
    let mut ok = true;
    for target in &targets {
        ok &= step(
            "deny",
            &["deny", "--target", target, "check", "licenses", "bans"],
        );
    }
    ok
}

fn gate() -> ExitCode {
    let total = Instant::now();
    let mut results: Vec<(&str, bool)> = Vec::new();
    results.push(("fmt", step("fmt", &["fmt", "--all", "--", "--check"])));
    results.push(("clippy", step("clippy", &["clippy", "--all-targets"])));
    results.push(("test", step("test", &["test"])));
    if Path::new("deny.toml").is_file() {
        if deny_available() {
            results.push(("deny", deny_step()));
        } else {
            println!("\n== gate: deny: SKIP (deny.toml present, cargo-deny not installed) ==");
        }
    } else {
        println!("\n== gate: deny: SKIP (no deny.toml) ==");
    }
    println!("\n== gate summary (ORR_DESKTOP) ==");
    for (name, ok) in &results {
        println!("  {name}: {}", if *ok { "PASS" } else { "FAIL" });
    }
    let all_ok = results.iter().all(|(_, ok)| *ok);
    println!(
        "gate: {} in {:.1}s",
        if all_ok { "PASS" } else { "FAIL" },
        total.elapsed().as_secs_f64()
    );
    if all_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        None | Some("gate") => gate(),
        Some(other) => {
            eprintln!("unknown xtask task: {other} (expected: gate)");
            ExitCode::FAILURE
        }
    }
}
