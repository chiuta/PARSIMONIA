// SPDX-License-Identifier: Apache-2.0
//! PARSIMONIA - one binary: graphical installer (no arguments), plus the hook, the output
//! filter and the usage report that Claude Code calls after installation.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod advisor;
mod gui;
mod hook;
mod install;
mod report;
mod trim;

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Claude Code's configuration folder.
pub fn config_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("CLAUDE_CONFIG_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(d);
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .unwrap_or_default();
    PathBuf::from(home).join(".claude")
}

pub fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// UTC calendar date (YYYY-MM-DD), `days_ago` days before today.
pub fn date_utc(days_ago: i64) -> String {
    let z = now_secs().div_euclid(86400) - days_ago + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(windows)]
fn attach_parent_console() {
    // GUI-subsystem binary: when a subcommand is typed in a terminal, borrow its console.
    unsafe extern "system" {
        fn AttachConsole(pid: u32) -> i32;
    }
    unsafe {
        AttachConsole(u32::MAX);
    }
}

fn show(r: Result<String, String>) -> i32 {
    match r {
        Ok(t) => {
            println!("{t}");
            0
        }
        Err(e) => {
            eprintln!("Eroare: {e}");
            1
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str);
    #[cfg(windows)]
    if !matches!(cmd, None | Some("gui" | "hook" | "trim")) {
        attach_parent_console();
    }
    let has = |f: &str| args.iter().any(|a| a == f);
    let code = match cmd {
        None | Some("gui") => gui::run(),
        Some("hook") => hook::run(),
        Some("trim") => trim::run(),
        Some("report") => show(Ok(report::run(&args[1..]))),
        Some("advise") => {
            let mut text = args[1..].join(" ");
            if text.trim().is_empty() {
                let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut text);
            }
            show(Ok(advisor::to_text(&advisor::advise(&text))))
        }
        Some("install") => show(install::install(!has("--no-deny"), !has("--no-claude-md"))),
        Some("uninstall") => show(install::uninstall()),
        Some("--version" | "-V") => show(Ok(format!("parsimonia {}", env!("CARGO_PKG_VERSION")))),
        _ => show(Ok("Utilizare: parsimonia [gui | install [--no-deny] [--no-claude-md] | uninstall | report [zile] [--since AAAA-LL-ZZ] | advise CEREREA]\nFara argumente porneste interfata grafica.".into())),
    };
    std::process::exit(code);
}
