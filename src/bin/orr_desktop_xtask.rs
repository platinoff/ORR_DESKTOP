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

/// Pinned cargo-deny version (T8): deny.toml advisories scope is written
/// against 0.22.3 semantics; other versions still run, but the gate says
/// so out loud instead of silently checking with different defaults.
const CARGO_DENY_PIN: &str = "0.22.3";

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

/// Installed cargo-deny version string (`cargo-deny 0.22.3` -> `0.22.3`).
fn deny_version() -> Option<String> {
    let out = Command::new(cargo())
        .args(["deny", "--version"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .last()
        .map(str::to_string)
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
            match deny_version() {
                Some(v) if v == CARGO_DENY_PIN => {
                    println!("\n== gate: deny: cargo-deny {v} (pinned) ==");
                }
                Some(v) => {
                    println!(
                        "\n== gate: deny: cargo-deny {v} (pin is {CARGO_DENY_PIN}; \
                         install: cargo install cargo-deny --version {CARGO_DENY_PIN} --locked) =="
                    );
                }
                None => println!("\n== gate: deny: cargo-deny version unknown =="),
            }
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

#[cfg(test)]
mod tests {
    /// T8 contract: cargo-deny 0.22.0 narrowed the `unmaintained` default
    /// from `all` to `workspace` and added `unsound` defaulting to
    /// `workspace`. deny.toml must pin both scopes explicitly so a tool
    /// upgrade can never silently shrink advisory visibility again.
    #[test]
    fn deny_toml_pins_advisory_scope_all() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("deny.toml");
        let raw = std::fs::read_to_string(&path).expect("deny.toml readable");
        assert!(
            raw.contains("unmaintained = \"all\""),
            "deny.toml must pin advisories.unmaintained = \"all\" explicitly"
        );
        assert!(
            raw.contains("unsound = \"all\""),
            "deny.toml must pin advisories.unsound = \"all\" explicitly"
        );
        assert!(
            raw.contains(super::CARGO_DENY_PIN),
            "deny.toml must record the cargo-deny pin {}",
            super::CARGO_DENY_PIN
        );
    }
}
