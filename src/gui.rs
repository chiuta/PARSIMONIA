// SPDX-License-Identifier: Apache-2.0
//! Graphical interface: a local page in the default browser (127.0.0.1 only).
//! Optional phone access: a second, read-only listener on the local network, opened only
//! when the user asks for it, protected by its own pairing token.
use crate::{advisor, config_dir, install, report};
use serde_json::{Value, json};
use std::hash::{BuildHasher, Hasher};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const PAGE: &str = include_str!("../assets/page.html");
const PHONE_PORT: u16 = 47821;
static LAST_SEEN: AtomicI64 = AtomicI64::new(0);
static PHONE: Mutex<Option<(String, u16)>> = Mutex::new(None);
static WORK: Mutex<()> = Mutex::new(());

/// Which listener a connection arrived on.
#[derive(Clone)]
enum Mode {
    /// The computer itself: full control. Host header must be 127.0.0.1:port.
    Local { port: u16, token: String },
    /// A phone on the local network: status, usage report and prompt advice only.
    Phone { token: String },
}

fn same_token(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

/// 128-bit token from the OS-seeded hasher keys (std only, no extra crates).
fn token() -> String {
    (0..2)
        .map(|i| {
            let mut h = std::collections::hash_map::RandomState::new().build_hasher();
            h.write_u64(i ^ crate::now_secs() as u64);
            format!("{:016x}", h.finish())
        })
        .collect()
}

fn open_browser(url: &str) {
    use std::process::{Command, Stdio};
    #[cfg(windows)]
    let mut c = {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("rundll32");
        c.args(["url.dll,FileProtocolHandler", url])
            .creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        c
    };
    #[cfg(target_os = "macos")]
    let mut c = {
        let mut c = Command::new("open");
        c.arg(url);
        c
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut c = {
        let mut c = Command::new("xdg-open");
        c.arg(url);
        c
    };
    let _ = c
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn status(phone: bool) -> Value {
    let since = std::fs::read_to_string(install::stamp_path())
        .ok()
        .map(|s| s.trim().to_string());
    let home = if phone {
        String::new()
    } else {
        config_dir().to_string_lossy().into_owned()
    };
    json!({ "installed": install::is_installed(), "since": since,
            "claudeFound": config_dir().exists(), "home": home, "phone": phone })
}

/// The pairing token and port survive restarts, so a paired phone keeps working.
fn phone_config() -> (String, u16) {
    let path = install::dest_dir().join("phone.json");
    if let Ok(v) = std::fs::read_to_string(&path)
        .map_err(|_| ())
        .and_then(|t| serde_json::from_str::<Value>(&t).map_err(|_| ()))
        && let (Some(t), Some(p)) = (v["token"].as_str(), v["port"].as_u64())
        && t.len() == 32
    {
        return (t.to_string(), p as u16);
    }
    let cfg = (token(), PHONE_PORT);
    let _ = std::fs::create_dir_all(install::dest_dir());
    let _ = std::fs::write(&path, json!({ "token": cfg.0, "port": cfg.1 }).to_string());
    cfg
}

/// This computer's address on the local network (no packet is sent).
fn lan_ip() -> Option<String> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("192.0.2.1:9").ok()?;
    let ip = s.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then(|| ip.to_string())
}

fn start_phone() -> Result<Value, String> {
    let mut slot = PHONE.lock().map_err(|_| "stare interna invalida")?;
    if slot.is_none() {
        let (tok, want) = phone_config();
        let listener = TcpListener::bind(("0.0.0.0", want))
            .or_else(|_| TcpListener::bind("0.0.0.0:0"))
            .map_err(|e| format!("nu pot deschide accesul din retea: {e}"))?;
        let port = listener
            .local_addr()
            .map(|a| a.port())
            .map_err(|e| e.to_string())?;
        let mode = Mode::Phone { token: tok.clone() };
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mode = mode.clone();
                std::thread::spawn(move || handle(stream, &mode));
            }
        });
        *slot = Some((tok, port));
    }
    let (tok, port) = slot.clone().unwrap_or_default();
    let ip = lan_ip().ok_or("calculatorul nu pare conectat la o retea locala (Wi-Fi sau cablu)")?;
    let url = format!("http://{ip}:{port}/?t={tok}");
    let svg = qrcode::QrCode::new(url.as_bytes())
        .map_err(|e| e.to_string())?
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(240, 240)
        .dark_color(qrcode::render::svg::Color("#000000"))
        .light_color(qrcode::render::svg::Color("#ffffff"))
        .build();
    Ok(json!({ "ok": true, "url": url, "svg": svg }))
}

struct Request {
    method: String,
    path: String,
    query: String,
    host: String,
    token: String,
    body: String,
}

fn read_request(s: &mut TcpStream) -> Option<Request> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let head_end = loop {
        if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break p;
        }
        let n = s.read(&mut chunk).ok()?;
        if n == 0 || buf.len() > 32_768 {
            return None;
        }
        buf.extend_from_slice(&chunk[..n]);
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let mut lines = head.split("\r\n");
    let mut first = lines.next()?.split(' ');
    let method = first.next()?.to_string();
    let target = first.next()?.to_string();
    let (path, query) = target
        .split_once('?')
        .map_or((target.as_str(), ""), |(p, q)| (p, q));
    let (mut host, mut token, mut len) = (String::new(), String::new(), 0usize);
    for l in lines {
        if let Some((k, v)) = l.split_once(':') {
            match k.trim().to_ascii_lowercase().as_str() {
                "host" => host = v.trim().to_string(),
                "x-token" => token = v.trim().to_string(),
                "content-length" => len = v.trim().parse().ok()?,
                _ => {}
            }
        }
    }
    if len > 40_000 {
        return None;
    }
    let mut body = buf[head_end + 4..].to_vec();
    while body.len() < len {
        let n = s.read(&mut chunk).ok()?;
        if n == 0 {
            return None;
        }
        body.extend_from_slice(&chunk[..n]);
    }
    Some(Request {
        method,
        path: path.to_string(),
        query: query.to_string(),
        host,
        token,
        body: String::from_utf8_lossy(&body).to_string(),
    })
}

fn respond(s: &mut TcpStream, code: u16, ctype: &str, body: &str) {
    let reason = match code {
        200 => "OK",
        403 => "Forbidden",
        404 => "Not Found",
        _ => "Bad Request",
    };
    let _ = write!(
        s,
        "HTTP/1.1 {code} {reason}\r\nContent-Type: {ctype}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = s.flush();
}

fn handle(mut s: TcpStream, mode: &Mode) {
    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
    let Some(req) = read_request(&mut s) else {
        return;
    };
    const JSON: &str = "application/json";
    let (tok, phone) = match mode {
        Mode::Local { port, token } => {
            // Reject foreign Host headers (DNS rebinding).
            if req.host != format!("127.0.0.1:{port}") {
                return respond(&mut s, 403, JSON, "{}");
            }
            (token.as_str(), false)
        }
        Mode::Phone { token } => (token.as_str(), true),
    };
    if req.method == "GET" && req.path == "/" {
        if !req
            .query
            .split('&')
            .any(|p| p.strip_prefix("t=").is_some_and(|v| same_token(v, tok)))
        {
            return respond(&mut s, 403, "text/plain", "Acces refuzat.");
        }
        LAST_SEEN.store(crate::now_secs(), Ordering::Relaxed);
        return respond(&mut s, 200, "text/html", PAGE);
    }
    if !same_token(&req.token, tok) {
        return respond(&mut s, 403, JSON, "{}");
    }
    LAST_SEEN.store(crate::now_secs(), Ordering::Relaxed);
    let body: Value = serde_json::from_str(&req.body).unwrap_or(Value::Null);
    let action = body.get("action").and_then(Value::as_str).unwrap_or("");
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/status") => respond(&mut s, 200, JSON, &status(phone).to_string()),
        // Everything below this line except the report is for the computer only.
        ("POST", "/run") if action == "report" => {
            let mut a = vec!["14".to_string()];
            if let Some(since) = status(phone)["since"].as_str() {
                a.extend(["--since".to_string(), since.to_string()]);
            }
            respond(
                &mut s,
                200,
                JSON,
                &json!({ "ok": true, "text": report::run(&a) }).to_string(),
            );
        }
        ("POST", "/advise") => {
            let text = body.get("text").and_then(Value::as_str).unwrap_or("");
            let out = if text.trim().is_empty() {
                json!({ "ok": false })
            } else {
                advisor::to_json(&advisor::advise(text))
            };
            respond(&mut s, 200, JSON, &out.to_string());
        }
        _ if phone => respond(&mut s, 403, JSON, "{}"),
        ("POST", "/quit") => {
            respond(&mut s, 200, JSON, "{}");
            std::thread::sleep(Duration::from_millis(200));
            std::process::exit(0);
        }
        ("POST", "/phone") => {
            let out = start_phone()
                .unwrap_or_else(|e| json!({ "ok": false, "text": format!("Eroare: {e}") }));
            respond(&mut s, 200, JSON, &out.to_string());
        }
        ("POST", "/run") => {
            let flag = |k: &str| body.get(k).and_then(Value::as_bool).unwrap_or(true);
            let _one_at_a_time = WORK.lock();
            let r = match action {
                "install" => install::install(flag("deny"), flag("md")),
                "uninstall" => install::uninstall(),
                _ => return respond(&mut s, 400, JSON, "{}"),
            };
            let out = match r {
                Ok(t) => json!({ "ok": true, "text": t }),
                Err(e) => json!({ "ok": false, "text": format!("Eroare: {e}") }),
            };
            respond(&mut s, 200, JSON, &out.to_string());
        }
        _ => respond(&mut s, 404, JSON, "{}"),
    }
}

pub fn run() -> i32 {
    let Ok(listener) = TcpListener::bind("127.0.0.1:0") else {
        return 1;
    };
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    let mode = Arc::new(Mode::Local {
        port,
        token: token(),
    });
    let Mode::Local { token: tok, .. } = &*mode else {
        return 1;
    };
    let url = format!("http://127.0.0.1:{port}/?t={tok}");
    println!(
        "PARSIMONIA ruleaza. Daca pagina nu s-a deschis singura, copiaza in browser:\n\n  {url}\n"
    );
    LAST_SEEN.store(crate::now_secs(), Ordering::Relaxed);
    if std::env::var("PARSIMONIA_NO_OPEN").is_err() {
        open_browser(&url);
    }
    // Stop by itself 2 minutes after the last page (computer or phone) is closed; pages ping every 20 s.
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(Duration::from_secs(15));
            if crate::now_secs() - LAST_SEEN.load(Ordering::Relaxed) > 120 {
                std::process::exit(0);
            }
        }
    });
    for stream in listener.incoming().flatten() {
        let mode = Arc::clone(&mode);
        std::thread::spawn(move || handle(stream, &mode));
    }
    0
}
