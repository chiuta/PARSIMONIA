// SPDX-License-Identifier: Apache-2.0
//! PreToolUse hook: pipes noisy build/test/install commands through `parsimonia trim`.
use regex::Regex;
use serde_json::{Value, json};
use std::io::Read;

const NOISY: &str = concat!(
    r"^(?:cargo\s+(?:\+[\w.-]+\s+)?(?:build|b|check|c|test|t|clippy|doc|bench|install|update|fetch|nextest|tauri)",
    r"|(?:npm|pnpm|yarn|bun)\s+(?:test|t|install|i|ci|add|run|build|exec)",
    r"|npx\s+\S+|pytest|python3?\s+-m\s+(?:pytest|pip|unittest)|pip3?\s+install",
    r"|go\s+(?:test|build|vet|mod)|make|cmake|ninja|\./gradlew|gradle|mvn",
    r"|docker\s+(?:build|pull|compose\s+build)|(?:sudo\s+)?apt(?:-get)?\s+(?:install|update|upgrade)",
    r"|flutter\s+(?:build|test|pub)|dotnet\s+(?:build|test))(?:\s|$)"
);

/// A path as one shell word: bare when it only has safe characters (so a permission rule can
/// match the rewritten command literally), otherwise double-quoted with shell metacharacters escaped.
pub fn shell_word(path: &str) -> String {
    if !path.is_empty()
        && path
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_./:-".contains(c))
    {
        return path.to_string();
    }
    let mut out = String::from("\"");
    for c in path.chars() {
        if matches!(c, '\\' | '"' | '$' | '`') {
            out.push('\\');
        }
        out.push(c);
    }
    out + "\""
}

/// Returns the rewritten command, or None when the command must be left untouched.
pub fn rewrite(cmd: &str, exe: &str) -> Option<String> {
    let cmd = cmd.trim();
    let split = Regex::new(r#"(?s)^(cd\s+(?:"[^"]+"|'[^']+'|[\w./~-]+)\s*&&\s*)?(.+)$"#).unwrap();
    let caps = split.captures(cmd)?;
    let prefix = caps.get(1).map_or("", |m| m.as_str());
    let body = caps.get(2)?.as_str();
    // Any composition, redirection, substitution or comment: leave untouched.
    // (So appending " #raw" to a command is the escape hatch for unfiltered output.)
    if body.contains([';', '&', '|', '<', '>', '`', '$', '#', '\\', '\n', '\r']) {
        return None;
    }
    if !Regex::new(NOISY).unwrap().is_match(body) {
        return None;
    }
    Some(format!(
        "{prefix}set -o pipefail && {body} 2>&1 | {} trim",
        shell_word(exe)
    ))
}

pub fn run() -> i32 {
    let mut raw = String::new();
    let _ = std::io::stdin().read_to_string(&mut raw);
    let out = decide(&raw).unwrap_or_else(|| json!({}));
    print!("{out}");
    0
}

fn decide(raw: &str) -> Option<Value> {
    let inp: Value = serde_json::from_str(raw).ok()?;
    if inp.get("tool_name")?.as_str()? != "Bash" {
        return None;
    }
    let ti = inp.get("tool_input")?.as_object()?;
    if ti
        .get("run_in_background")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return None;
    }
    let exe = std::env::current_exe()
        .ok()?
        .to_string_lossy()
        .replace('\\', "/");
    let command = rewrite(ti.get("command")?.as_str()?, &exe)?;
    let mut updated = ti.clone();
    updated.insert("command".into(), Value::String(command));
    Some(
        json!({ "hookSpecificOutput": { "hookEventName": "PreToolUse", "updatedInput": updated } }),
    )
}

#[cfg(test)]
mod tests {
    use super::rewrite;

    #[test]
    fn rewrites_noisy_commands() {
        assert_eq!(
            rewrite("cargo test", "/x/parsimonia").unwrap(),
            "set -o pipefail && cargo test 2>&1 | /x/parsimonia trim"
        );
        assert_eq!(
            rewrite("cd my/app && cargo build --release", "/x/parsimonia").unwrap(),
            "cd my/app && set -o pipefail && cargo build --release 2>&1 | /x/parsimonia trim"
        );
        for c in [
            "npm run build",
            "pytest -q",
            "cargo +nightly clippy",
            "make",
            "sudo apt-get install -y jq",
            "./gradlew assembleDebug",
        ] {
            assert!(rewrite(c, "e").is_some(), "{c}");
        }
    }

    #[test]
    fn quotes_unsafe_paths() {
        assert_eq!(
            super::shell_word("/home/u/.claude/parsimonia/parsimonia"),
            "/home/u/.claude/parsimonia/parsimonia"
        );
        assert_eq!(
            super::shell_word("C:/Users/Ion Pop/a$b/p.exe"),
            "\"C:/Users/Ion Pop/a\\$b/p.exe\""
        );
    }

    #[test]
    fn leaves_everything_else_alone() {
        for c in [
            "cargo run",
            "cargo run --release",
            "cargo test #raw",
            "cargo test | grep x",
            "git status",
            "ls -la",
            "cargo fmt",
            "makefoo",
            "cargo test > out.txt",
            "cargo test && echo ok",
            "echo $(cargo test)",
            "",
            "cd x && ls",
        ] {
            assert!(rewrite(c, "e").is_none(), "{c}");
        }
    }
}
