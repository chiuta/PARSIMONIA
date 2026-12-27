// SPDX-License-Identifier: Apache-2.0
//! Installs / removes PARSIMONIA in Claude Code's configuration folder. Idempotent; never
//! touches settings it did not add; keeps a backup of settings.json and CLAUDE.md.
use crate::config_dir;
use serde_json::{Map, Value, json};
use std::fs;
use std::path::{Path, PathBuf};

const BEGIN: &str = "<!-- PARSIMONIA:BEGIN -->";
const END: &str = "<!-- PARSIMONIA:END -->";
const DENY: [&str; 7] = [
    "Read(**/target/**)",
    "Read(**/node_modules/**)",
    "Read(**/Cargo.lock)",
    "Read(**/package-lock.json)",
    "Read(**/pnpm-lock.yaml)",
    "Read(**/yarn.lock)",
    "Read(**/*.min.js)",
];
const AGENTS: [(&str, &str); 2] = [
    ("scout.md", include_str!("../assets/scout.md")),
    ("runner.md", include_str!("../assets/runner.md")),
];
const BLOCK: &str = include_str!("../assets/claude-md-block.md");
const OURS: &str = "<!-- parsimonia-managed -->";
const OUTPUT_CAP: &str = "20000";
/// Environment switches we add (only when absent) and remove (only when still ours).
const ENV: [(&str, &str); 3] = [
    ("BASH_MAX_OUTPUT_LENGTH", OUTPUT_CAP),
    ("CLAUDE_CODE_ENABLE_PROMPT_SUGGESTION", "false"), // no extra request after every answer
    ("CLAUDE_CODE_ENABLE_AWAY_SUMMARY", "0"),          // no recap request when coming back
];
const ALLOW_PIPEFAIL: &str = "Bash(set -o pipefail)";

/// Permission rules are evaluated against the rewritten command, so its two wrapper parts
/// are allowed explicitly; the build command itself still goes through the user's own rules.
fn allow_trim_rule() -> String {
    let exe = dest_dir()
        .join(exe_name())
        .to_string_lossy()
        .replace('\\', "/");
    format!("Bash({} trim)", crate::hook::shell_word(&exe))
}

fn is_our_allow(rule: &str) -> bool {
    rule == ALLOW_PIPEFAIL
        || (rule.starts_with("Bash(")
            && rule.ends_with(" trim)")
            && rule.contains("/parsimonia/parsimonia"))
}

fn exe_name() -> &'static str {
    if cfg!(windows) {
        "parsimonia.exe"
    } else {
        "parsimonia"
    }
}
pub fn dest_dir() -> PathBuf {
    config_dir().join("parsimonia")
}
pub fn stamp_path() -> PathBuf {
    dest_dir().join("installed.txt")
}
fn settings_path() -> PathBuf {
    config_dir().join("settings.json")
}

/// A file we may overwrite or delete: it carries our marker, or it is byte for byte what a
/// release without the marker shipped. Anything unreadable counts as the user's own.
fn is_managed(p: &Path, body: &str) -> bool {
    let norm = |t: &str| t.replace("\r\n", "\n");
    fs::read_to_string(p).is_ok_and(|t| {
        t.contains(OURS) || norm(&t) == norm(body).replace(&format!("{OURS}\n"), "")
    })
}

/// CLAUDE.md as it is now; only a missing file counts as empty.
fn read_claude_md(p: &Path) -> Result<String, String> {
    match fs::read_to_string(p) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
            Err("CLAUDE.md nu este UTF-8; salveaz\u{103}-l ca UTF-8 \u{219}i re\u{ee}ncearc\u{103}".into())
        }
        Err(e) => Err(format!("nu pot citi CLAUDE.md: {e}")),
    }
}

/// Writes through a sibling file and a rename; a symlinked file keeps its link.
fn write_atomic(p: &Path, text: &str) -> std::io::Result<()> {
    let real = fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let mut tmp = real.clone().into_os_string();
    tmp.push(".parsimonia-tmp");
    fs::write(&tmp, text)?;
    if let Ok(m) = fs::metadata(&real) {
        let _ = fs::set_permissions(&tmp, m.permissions());
    }
    fs::rename(&tmp, &real)
}

/// True for hook commands written by this program.
fn is_ours(cmd: &str) -> bool {
    cmd.replace('\\', "/").contains("/parsimonia/parsimonia")
}

// Earlier releases were called CUMPAT (a Node.js kit, then a Rust binary); they are replaced on install.
const OLD_NAME: &str = "cumpat";
const OLD_BEGIN: &str = "<!-- CUMPAT:BEGIN -->";
const OLD_END: &str = "<!-- CUMPAT:END -->";

fn is_legacy(cmd: &str) -> bool {
    let c = cmd.replace('\\', "/");
    c.contains("/cumpat/cumpat") || c.contains("cumpat/hook.mjs")
}

/// Removes what an earlier CUMPAT install left behind, keeping its install date.
fn remove_legacy_files() {
    let old = config_dir().join(OLD_NAME);
    if let Ok(date) = fs::read_to_string(old.join("installed.txt"))
        && !stamp_path().exists()
        && fs::create_dir_all(dest_dir()).is_ok()
    {
        let _ = fs::write(stamp_path(), date);
    }
    let _ = fs::remove_dir_all(old);
}

pub fn is_installed() -> bool {
    fs::read_to_string(settings_path()).is_ok_and(|t| is_ours(&t.replace("\\\\", "/")))
}

fn err<E: std::fmt::Display>(what: &str) -> impl Fn(E) -> String + '_ {
    move |e| format!("{what}: {e}")
}

fn read_settings() -> Result<Map<String, Value>, String> {
    let p = settings_path();
    if !p.exists() {
        return Ok(Map::new());
    }
    let text = fs::read_to_string(&p).map_err(err("nu pot citi settings.json"))?;
    if text.trim().is_empty() {
        return Ok(Map::new());
    }
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(m)) => Ok(m),
        Ok(_) => Err("settings.json nu contine un obiect JSON; nu l-am modificat".into()),
        Err(e) => Err(format!(
            "settings.json nu este JSON valid ({e}); nu l-am modificat"
        )),
    }
}

fn write_settings(s: &Map<String, Value>) -> Result<(), String> {
    let text = serde_json::to_string_pretty(s).map_err(err("JSON"))? + "\n";
    // Write to a sibling file and rename, so an interruption never leaves half a settings.json.
    let tmp = settings_path().with_extension("json.parsimonia-tmp");
    fs::write(&tmp, text).map_err(err("nu pot scrie settings.json"))?;
    fs::rename(&tmp, settings_path()).map_err(err("nu pot inlocui settings.json"))
}

fn backup(p: &Path) {
    if p.exists() {
        let mut b = p.as_os_str().to_owned();
        b.push(".parsimonia-backup");
        let _ = fs::copy(p, b);
    }
}

fn prune(map: &mut Map<String, Value>, key: &str) {
    let empty = match map.get(key) {
        Some(Value::Object(o)) => o.is_empty(),
        Some(Value::Array(a)) => a.is_empty(),
        _ => false,
    };
    if empty {
        map.remove(key);
    }
}

fn remove_our_hooks(s: &mut Map<String, Value>) {
    if let Some(Value::Object(hooks)) = s.get_mut("hooks") {
        if let Some(Value::Array(pre)) = hooks.get_mut("PreToolUse") {
            pre.retain(|entry| {
                !entry
                    .get("hooks")
                    .and_then(Value::as_array)
                    .is_some_and(|hs| {
                        hs.iter().any(|h| {
                            h.get("command")
                                .and_then(Value::as_str)
                                .is_some_and(|c| is_ours(c) || is_legacy(c))
                        })
                    })
            });
        }
        prune(hooks, "PreToolUse");
    }
    prune(s, "hooks");
}

fn strip_block(text: &str) -> String {
    strip_markers(&strip_markers(text, OLD_BEGIN, OLD_END), BEGIN, END)
}

fn strip_markers(text: &str, begin: &str, end: &str) -> String {
    match (text.find(begin), text.find(end)) {
        (Some(a), Some(b)) if b > a => {
            let head = text[..a].trim_end();
            let tail = text[b + end.len()..].trim_start();
            match (head.is_empty(), tail.is_empty()) {
                (true, true) => String::new(),
                (false, true) => format!("{head}\n"),
                (true, false) => tail.to_string(),
                (false, false) => format!("{head}\n\n{tail}"),
            }
        }
        _ => text.to_string(),
    }
}

pub fn install(deny: bool, claude_md: bool) -> Result<String, String> {
    let home = config_dir();
    fs::create_dir_all(&home).map_err(err("nu pot crea folderul de configurare"))?;
    let mut s = read_settings()?;
    backup(&settings_path());
    let mut log = Vec::new();

    // 1. The program itself
    let dest = dest_dir();
    fs::create_dir_all(&dest).map_err(err("nu pot crea folderul parsimonia"))?;
    let target = dest.join(exe_name());
    let me = std::env::current_exe().map_err(err("nu ma pot localiza"))?;
    let same = fs::canonicalize(&me).ok() == fs::canonicalize(&target).ok() && target.exists();
    if !same {
        fs::copy(&me, &target).map_err(err(
            "nu pot copia programul (inchide Claude Code si incearca din nou)",
        ))?;
        // macOS marks downloaded files as quarantined; the copy must be runnable from the shell.
        #[cfg(target_os = "macos")]
        let _ = std::process::Command::new("xattr")
            .args(["-d", "com.apple.quarantine"])
            .arg(&target)
            .output();
    }
    log.push(format!("[1/5] Program copiat in {}", dest.display()));

    remove_legacy_files();

    // 2. Hook
    remove_our_hooks(&mut s);
    let cmd = format!("\"{}\" hook", target.to_string_lossy().replace('\\', "/"));
    let hooks = s.entry("hooks").or_insert_with(|| json!({}));
    let pre = hooks
        .as_object_mut()
        .ok_or("campul hooks din settings.json are o forma neasteptata")?
        .entry("PreToolUse")
        .or_insert_with(|| json!([]));
    pre.as_array_mut()
        .ok_or("campul hooks.PreToolUse are o forma neasteptata")?
        .push(json!({ "matcher": "Bash", "hooks": [{ "type": "command", "command": cmd }] }));
    log.push("[2/5] Filtrul pentru comenzile de build/test a fost inregistrat".into());

    // 3. Deny rules + output cap
    if deny {
        let perms = s.entry("permissions").or_insert_with(|| json!({}));
        let list = perms
            .as_object_mut()
            .ok_or("campul permissions are o forma neasteptata")?
            .entry("deny")
            .or_insert_with(|| json!([]));
        let list = list
            .as_array_mut()
            .ok_or("campul permissions.deny are o forma neasteptata")?;
        for d in DENY {
            if !list.iter().any(|v| v == d) {
                list.push(json!(d));
            }
        }
        log.push("[3/5] Citirea fisierelor generate automat a fost blocata".into());
    } else {
        log.push("[3/5] Blocarea citirii a fost sarita".into());
    }
    if let Some(env) = s.entry("env").or_insert_with(|| json!({})).as_object_mut() {
        for (k, v) in ENV {
            env.entry(k).or_insert_with(|| json!(v));
        }
    }
    {
        let perms = s.entry("permissions").or_insert_with(|| json!({}));
        let allow = perms
            .as_object_mut()
            .ok_or("campul permissions are o forma neasteptata")?
            .entry("allow")
            .or_insert_with(|| json!([]));
        let allow = allow
            .as_array_mut()
            .ok_or("campul permissions.allow are o forma neasteptata")?;
        allow.retain(|v| !v.as_str().is_some_and(is_our_allow));
        allow.push(json!(ALLOW_PIPEFAIL));
        allow.push(json!(allow_trim_rule()));
    }
    write_settings(&s)?;

    // 4. Subagents (never overwrite a user's own agent with the same name)
    let agents = home.join("agents");
    fs::create_dir_all(&agents).map_err(err("nu pot crea folderul agents"))?;
    for (name, body) in AGENTS {
        let p = agents.join(name);
        if p.exists() && !is_managed(&p, body) {
            log.push(format!(
                "      {name} exista deja si a fost pastrat neschimbat"
            ));
            continue;
        }
        fs::write(&p, body).map_err(err("nu pot scrie subagentul"))?;
    }
    log.push("[4/5] Subagentii economici scout si runner au fost instalati".into());

    // 5. CLAUDE.md block
    if claude_md {
        let p = home.join("CLAUDE.md");
        match read_claude_md(&p) {
            Ok(old) => {
                let cur = strip_block(&old);
                backup(&p);
                let sep = if cur.trim().is_empty() { "" } else { "\n\n" };
                let text = format!("{}{sep}{BEGIN}\n{}\n{END}\n", cur.trim_end(), BLOCK.trim());
                write_atomic(&p, &text).map_err(err("nu pot scrie CLAUDE.md"))?;
                let n = text.lines().count();
                let warn = if n > 200 {
                    " - peste 200, merita scurtat"
                } else {
                    ""
                };
                log.push(format!(
                    "[5/5] Regulile de economie au fost adaugate in CLAUDE.md ({n} linii in total{warn})"
                ));
            }
            Err(e) => log.push(format!("[5/5] {e}. Fisierul nu a fost modificat.")),
        }
    } else {
        log.push("[5/5] CLAUDE.md nu a fost modificat".into());
    }

    if !stamp_path().exists() {
        let _ = fs::write(stamp_path(), crate::date_utc(0) + "\n");
    }
    log.push("\nGata. Inchide si redeschide Claude Code.".into());
    Ok(log.join("\n"))
}

pub fn uninstall() -> Result<String, String> {
    let home = config_dir();
    let mut s = read_settings()?;
    backup(&settings_path());
    remove_our_hooks(&mut s);
    if let Some(Value::Object(perms)) = s.get_mut("permissions") {
        if let Some(Value::Array(list)) = perms.get_mut("deny") {
            list.retain(|v| !v.as_str().is_some_and(|d| DENY.contains(&d)));
        }
        prune(perms, "deny");
        if let Some(Value::Array(list)) = perms.get_mut("allow") {
            list.retain(|v| !v.as_str().is_some_and(is_our_allow));
        }
        prune(perms, "allow");
    }
    prune(&mut s, "permissions");
    if let Some(Value::Object(env)) = s.get_mut("env") {
        for (k, v) in ENV {
            if env.get(k).is_some_and(|cur| cur == v) {
                env.remove(k);
            }
        }
    }
    prune(&mut s, "env");
    if settings_path().exists() {
        write_settings(&s)?;
    }
    for (name, body) in AGENTS {
        let p = home.join("agents").join(name);
        if is_managed(&p, body) {
            let _ = fs::remove_file(p);
        }
    }
    let md = home.join("CLAUDE.md");
    if let Ok(t) = fs::read_to_string(&md) {
        let _ = fs::write(&md, strip_block(&t));
    }
    remove_legacy_files();
    // The installed copy may be the running program (Windows cannot delete it): best effort.
    let dest = dest_dir();
    if fs::remove_dir_all(&dest).is_err() {
        let _ = fs::remove_file(stamp_path());
    }
    Ok("PARSIMONIA a fost dezinstalat. Copia setarilor anterioare: settings.json.parsimonia-backup".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn users_own_agent_and_non_utf8_claude_md_are_left_alone() {
        let d = std::env::temp_dir().join(format!("parsimonia-test-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let p = d.join("scout.md");
        let body = AGENTS[0].1;
        fs::write(&p, "---\nname: scout\nmodel: haiku\n---\nmine\n").unwrap();
        assert!(!is_managed(&p, body));
        fs::write(&p, body.replace(&format!("{OURS}\n"), "")).unwrap();
        assert!(is_managed(&p, body)); // shipped before the marker existed
        fs::write(&p, body).unwrap();
        assert!(is_managed(&p, body));
        fs::write(&p, [0xff, 0xfe, b'x']).unwrap();
        assert!(read_claude_md(&p).is_err());
        assert_eq!(read_claude_md(&d.join("absent")).unwrap(), "");
        fs::remove_dir_all(d).unwrap();
    }
}
