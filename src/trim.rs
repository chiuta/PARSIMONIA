// SPDX-License-Identifier: Apache-2.0
//! Output filter: drops tool progress lines, keeps errors/warnings/summary + tail.
//! The complete output is written to a private log as it arrives, so nothing is lost even
//! when the command is killed by a timeout before the filter can print.
use regex::Regex;
use std::collections::BTreeSet;
use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

// Only lines in the exact shape the build tools print them. Cargo right-aligns its status
// words, so they always start with whitespace; a program's own "Updating..." line does not.
const NOISE: &str = concat!(
    r"^(?:\s+(?:Compiling|Checking|Fresh|Downloaded|Downloading|Documenting|Locking|Adding|Updating|Blocking|Waiting) \S",
    r"|Collecting [\w.\[\],-]+(?:[<>=!~][^ ]*)?(?: \(from .*\))?$|(?:Downloading|Using cached) \S+ \(\d+(?:\.\d+)? ?(?:bytes|kB|MB|GB)\)$|Requirement already satisfied: \S",
    r"|(?:Get|Hit|Ign):\d+ |Fetched \d|Reading package lists|Reading state information|Building dependency tree",
    r"|(?:Unpacking|Setting up) [a-z0-9][a-z0-9+.:-]* \([^)]+\)(?: over \([^)]+\))? \.\.\.$|Preparing to unpack \S*\.deb \.\.\.$|Selecting previously unselected package [a-z0-9][a-z0-9+.:-]*\.$",
    r"|\[\s*\d+%\] |Step \d+/\d+ : |#\d+ (?:sha256:|extracting |transferring |CACHED|DONE ))"
);
const KEY: &str = concat!(
    r"(?i)(?:\berror\b|error\[E\d+\]|^warning: unused|\bFAILED\b|\bFAIL\b|panicked at|^failures:|^test result:",
    r"|Traceback \(most recent|AssertionError|^E\s{2,}|✗|✖|\bfatal\b|undefined reference|cannot find|not found",
    r"|Segmentation fault|npm ERR!|^---- .* ----$)"
);
/// A command still running after this long gets its log path printed right away,
/// because the Bash tool's default timeout (2 minutes) would otherwise leave nothing.
const ANNOUNCE_AFTER: Duration = Duration::from_secs(20);

pub struct Limits {
    pub max_lines: usize,
    pub tail: usize,
    pub max_key: usize,
}

fn env_num(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// Strips ANSI escapes and carriage-return progress rewrites.
pub fn clean(full: &str) -> String {
    let ansi = Regex::new(r"\x1b\[[0-9;?]*[ -/]*[@-~]").unwrap();
    ansi.replace_all(full, "")
        .split('\n')
        .map(|l| {
            let l = l.strip_suffix('\r').unwrap_or(l);
            l.rsplit('\r').next().unwrap_or(l)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Returns the filtered text and whether any line was removed. Short output is left unchanged.
pub fn filter(cleaned: &str, lim: &Limits, log_path: Option<&str>) -> (String, bool) {
    let noise = Regex::new(NOISE).unwrap();
    let mut all: Vec<&str> = cleaned.split('\n').collect();
    while all.last().is_some_and(|l| l.trim().is_empty()) {
        all.pop();
    }
    if all.len() <= lim.max_lines {
        return (all.join("\n") + "\n", false);
    }
    let mut lines: Vec<&str> = all.iter().copied().filter(|l| !noise.is_match(l)).collect();
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    let key = Regex::new(KEY).unwrap();
    let mut keep = BTreeSet::new();
    let mut key_count = 0;
    if lines.len() <= lim.max_lines {
        keep.extend(0..lines.len()); // only progress lines go
    }
    for (i, l) in lines.iter().enumerate() {
        if key_count >= lim.max_key {
            break;
        }
        if key.is_match(l) {
            for j in i..=(i + 3).min(lines.len() - 1) {
                if keep.insert(j) {
                    key_count += 1;
                }
            }
        }
    }
    keep.extend(lines.len().saturating_sub(lim.tail)..lines.len());
    keep.extend(0..5.min(lines.len()));

    let mut out: Vec<String> = Vec::new();
    let mut next = 0;
    for &i in &keep {
        if i > next {
            out.push(format!("... [{} lines omitted]", i - next));
        }
        out.push(lines[i].to_string());
        next = i + 1;
    }
    let mut foot = format!(
        "[parsimonia] {} lines -> {} ({} lines omitted).",
        all.len(),
        out.len(),
        all.len() - keep.len()
    );
    if let Some(p) = log_path {
        foot += &format!(" Full log: {p} (grep it; do not cat it).");
    }
    foot += " Append \" #raw\" to the command for unfiltered output.";
    out.push(foot);
    (out.join("\n") + "\n", true)
}

/// Logs live in the user's own Claude folder, never in a shared temp directory.
fn log_dir() -> PathBuf {
    crate::install::dest_dir().join("logs")
}

fn is_our_log(name: &str) -> bool {
    name.strip_suffix(".log").is_some_and(|stem| {
        !stem.is_empty() && stem.chars().all(|c| c.is_ascii_digit() || c == '-')
    })
}

fn open_log() -> Option<(PathBuf, File)> {
    let dir = log_dir();
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)
            .ok()?;
        let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
    }
    #[cfg(not(unix))]
    std::fs::create_dir_all(&dir).ok()?;
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            // Remove only our own logs, and only when older than 2 days.
            let old = e
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|d| d.as_secs() > 2 * 86400);
            if old && is_our_log(&e.file_name().to_string_lossy()) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_millis();
    let path = dir.join(format!("{ms}-{}.log", std::process::id()));
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let file = opts.open(&path).ok()?;
    Some((path, file))
}

pub fn run() -> i32 {
    let mut stdin = std::io::stdin().lock();
    if std::env::var("PARSIMONIA_OFF").is_ok_and(|v| v == "1") {
        let _ = std::io::copy(&mut stdin, &mut std::io::stdout().lock());
        return 0;
    }
    let lim = Limits {
        max_lines: env_num("PARSIMONIA_MAX_LINES", 200),
        tail: env_num("PARSIMONIA_TAIL", 40),
        max_key: env_num("PARSIMONIA_MAX_KEY", 80),
    };
    let mut log = open_log();
    let shown = log
        .as_ref()
        .map(|(p, _)| p.to_string_lossy().replace('\\', "/"));
    let done = Arc::new(AtomicBool::new(false));
    let announced = Arc::new(AtomicBool::new(false));
    if let Some(path) = shown.clone() {
        let (done, announced) = (Arc::clone(&done), Arc::clone(&announced));
        std::thread::spawn(move || {
            std::thread::sleep(ANNOUNCE_AFTER);
            if !done.load(Ordering::SeqCst) {
                announced.store(true, Ordering::SeqCst);
                let mut out = std::io::stdout().lock();
                let _ = writeln!(
                    out,
                    "[parsimonia] still running; output so far: {path} (grep it if this command times out)"
                );
                let _ = out.flush();
            }
        });
    }

    let mut bytes = Vec::new();
    let mut chunk = [0u8; 65536];
    loop {
        match stdin.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                bytes.extend_from_slice(&chunk[..n]);
                if let Some((_, f)) = log.as_mut() {
                    let _ = f.write_all(&chunk[..n]);
                }
            }
        }
    }
    done.store(true, Ordering::SeqCst);

    let cleaned = clean(&String::from_utf8_lossy(&bytes));
    let (text, cut) = filter(&cleaned, &lim, None);
    let text = if cut {
        filter(&cleaned, &lim, shown.as_deref()).0
    } else {
        text
    };
    if let Some((path, file)) = log {
        drop(file);
        if cut || announced.load(Ordering::SeqCst) {
            let _ = std::fs::write(&path, &cleaned); // keep the readable version
        } else {
            let _ = std::fs::remove_file(&path); // nothing was cut: no log needed
        }
    }
    let _ = std::io::stdout().lock().write_all(text.as_bytes());
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    const LIM: Limits = Limits {
        max_lines: 120,
        tail: 40,
        max_key: 80,
    };

    #[test]
    fn short_output_is_left_unchanged() {
        let s = "ok line\n   Compiling x v1\nnpm warn deprecated x\n[ 50%] Building\n";
        assert_eq!(filter(s, &LIM, None), (s.to_string(), false));
    }

    #[test]
    fn removing_only_progress_still_counts_and_reports() {
        let s = "   Compiling x v1\n".repeat(150) + "npm warn x\nSetting up the database failed\n";
        let (t, cut) = filter(&s, &LIM, Some("/x/1.log"));
        assert!(cut);
        assert!(t.starts_with("npm warn x\nSetting up the database failed\n"), "{t}");
        assert!(t.contains("152 lines -> 2 (150 lines omitted). Full log: /x/1.log"), "{t}");
    }

    #[test]
    fn a_programs_own_lines_are_never_treated_as_progress() {
        let own = "Updating the cache now\nAdding user 42\nInstalling handler\nWaiting for input\nCompiling shaders\nFetched nothing\n";
        assert_eq!(filter(own, &LIM, None).0, own);
    }

    #[test]
    fn long_output_keeps_failures_and_tail() {
        let mut s = String::new();
        for i in 0..400 {
            s += &format!("   Compiling crate{i} v0.1.0\n");
        }
        for i in 0..300 {
            s += &format!("test mod::t{i} ... ok\n");
        }
        s += "test mod::bad ... FAILED\n\nfailures:\nthread 'mod::bad' panicked at src/lib.rs:42:9:\nassertion failed\n";
        for i in 0..60 {
            s += &format!("note line {i}\n");
        }
        s += "test result: FAILED. 300 passed; 1 failed\n";
        let (t, cut) = filter(&s, &LIM, Some("/x/1.log"));
        assert!(cut);
        assert!(t.lines().count() < 70, "{}", t.lines().count());
        for needle in [
            "test mod::bad ... FAILED",
            "panicked at src/lib.rs:42:9",
            "test result: FAILED",
            "lines omitted",
            "Full log: /x/1.log",
        ] {
            assert!(t.contains(needle), "{needle}");
        }
        assert!(!t.contains("Compiling"));
    }

    #[test]
    fn cleans_ansi_and_carriage_returns() {
        assert_eq!(
            clean("\x1b[32mok\x1b[0m\r\nprogress 1\rprogress 2\rdone\n"),
            "ok\ndone\n"
        );
    }

    #[test]
    fn cleanup_only_touches_our_own_logs() {
        assert!(is_our_log("1796561447986-725.log"));
        for other in ["notes.log", "1796.txt", ".log", "a1-2.log", "../1-2.log"] {
            assert!(!is_our_log(other), "{other}");
        }
    }
}
