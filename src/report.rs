// SPDX-License-Identifier: Apache-2.0
//! Real usage per day from Claude Code's own session logs (no estimates).
use crate::{config_dir, date_utc};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::io::BufRead;
use std::path::Path;

#[derive(Default, Clone, Copy)]
struct Row {
    inp: f64,
    out: f64,
    cw: f64,
    cr: f64,
    n: f64,
    /// Tokens weighted by token class and by the model's price relative to Sonnet.
    units: f64,
}
impl Row {
    fn add(&mut self, u: &Value, model_weight: f64) {
        let g = |k: &str| u.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        self.inp += g("input_tokens");
        self.out += g("output_tokens");
        self.cw += g("cache_creation_input_tokens");
        self.cr += g("cache_read_input_tokens");
        self.n += 1.0;
        self.units += model_weight
            * (g("input_tokens")
                + 5.0 * g("output_tokens")
                + 1.25 * g("cache_creation_input_tokens")
                + 0.1 * g("cache_read_input_tokens"));
    }
    fn merge(&mut self, o: &Row) {
        self.inp += o.inp;
        self.out += o.out;
        self.cw += o.cw;
        self.cr += o.cr;
        self.n += o.n;
        self.units += o.units;
    }
    fn units(&self) -> f64 {
        self.units
    }
    fn cells(&self, name: &str) -> Vec<String> {
        vec![
            name.into(),
            format!("{}", self.n),
            k(self.inp),
            k(self.out),
            k(self.cw),
            k(self.cr),
            k(self.units()),
            k(self.units() / self.n),
        ]
    }
}

/// List-price ratio of a model to Sonnet, so that switching models shows up in the comparison.
fn model_weight(model: &str) -> f64 {
    let m = model.to_ascii_lowercase();
    if m.contains("fable") || m.contains("mythos") {
        4.0
    } else if m.contains("opus") {
        2.0
    } else if m.contains("haiku") {
        0.05
    } else {
        1.0
    }
}

fn k(n: f64) -> String {
    if n >= 1e6 {
        format!("{:.2}M", n / 1e6)
    } else if n >= 1e3 {
        format!("{:.1}k", n / 1e3)
    } else {
        format!("{}", n.round())
    }
}

fn walk(dir: &Path, cutoff_secs: u64, out: &mut Vec<std::path::PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, cutoff_secs, out);
        } else if p.extension().is_some_and(|x| x == "jsonl") {
            let recent = e
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_none_or(|d| d.as_secs() <= cutoff_secs);
            if recent {
                out.push(p);
            }
        }
    }
}

fn table(head: &[&str], rows: &[Vec<String>], out: &mut String) {
    let mut all: Vec<Vec<String>> = vec![head.iter().map(|s| s.to_string()).collect()];
    all.extend(rows.iter().cloned());
    let w: Vec<usize> = (0..head.len())
        .map(|i| all.iter().map(|r| r[i].chars().count()).max().unwrap_or(0))
        .collect();
    for r in &all {
        let line: Vec<String> = r
            .iter()
            .enumerate()
            .map(|(i, c)| {
                if i == 0 {
                    format!("{c:<0$}", w[i])
                } else {
                    format!("{c:>0$}", w[i])
                }
            })
            .collect();
        out.push_str(line.join("  ").trim_end());
        out.push('\n');
    }
}

pub fn run(args: &[String]) -> String {
    let days: i64 = args
        .iter()
        .find_map(|a| a.parse().ok())
        .filter(|d| *d > 0)
        .unwrap_or(14);
    let since = args
        .iter()
        .position(|a| a == "--since")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let root = config_dir().join("projects");
    let first_day = date_utc(days);

    let mut files = Vec::new();
    walk(&root, (days as u64 + 1) * 86400, &mut files);
    let mut seen = HashSet::new();
    let mut by_day: BTreeMap<String, Row> = BTreeMap::new();
    let mut by_model: BTreeMap<String, Row> = BTreeMap::new();
    for f in files {
        let Ok(file) = std::fs::File::open(&f) else {
            continue;
        };
        for line in std::io::BufReader::new(file)
            .lines()
            .map_while(Result::ok)
            .filter(|l| l.contains("\"usage\""))
        {
            let Ok(j) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            let Some(msg) = j.get("message") else {
                continue;
            };
            let Some(u) = msg.get("usage").filter(|u| u.is_object()) else {
                continue;
            };
            let Some(day) = j
                .get("timestamp")
                .and_then(Value::as_str)
                .and_then(|t| t.get(..10))
            else {
                continue;
            };
            if day < first_day.as_str() {
                continue;
            }
            let id = format!(
                "{}:{}",
                msg.get("id").and_then(Value::as_str).unwrap_or(""),
                j.get("requestId").and_then(Value::as_str).unwrap_or("")
            );
            if id != ":" && !seen.insert(id) {
                continue;
            }
            let model = msg.get("model").and_then(Value::as_str).unwrap_or("?");
            let w = model_weight(model);
            by_day.entry(day.to_string()).or_default().add(u, w);
            by_model
                .entry(model.trim_start_matches("claude-").to_string())
                .or_default()
                .add(u, w);
        }
    }
    if by_day.is_empty() {
        return format!(
            "Nu am gasit nicio sesiune Claude Code in ultimele {days} zile ({}).",
            root.display()
        );
    }

    let head = [
        "",
        "cereri",
        "input",
        "output",
        "cache-w",
        "cache-r",
        "unitati",
        "unit/cerere",
    ];
    let mut o = format!(
        "Consum real Claude Code, ultimele {days} zile (doar acest calculator, zile UTC)\n\n"
    );
    let mut h = head;
    h[0] = "zi";
    table(
        &h,
        &by_day.iter().map(|(d, r)| r.cells(d)).collect::<Vec<_>>(),
        &mut o,
    );
    o.push_str("\nPe model:\n");
    let mut models: Vec<_> = by_model.iter().collect();
    models.sort_by(|a, b| b.1.units().total_cmp(&a.1.units()));
    h[0] = "model";
    table(
        &h,
        &models.iter().map(|(m, r)| r.cells(m)).collect::<Vec<_>>(),
        &mut o,
    );

    if let Some(s) = since {
        let (mut a, mut b) = (Row::default(), Row::default());
        for (d, r) in &by_day {
            if d.as_str() < s.as_str() {
                a.merge(r)
            } else {
                b.merge(r)
            }
        }
        o.push_str(&format!("\nInainte / dupa {s}:\n"));
        if a.n > 0.0 && b.n > 0.0 {
            table(&head, &[a.cells("inainte"), b.cells("dupa")], &mut o);
            let delta = ((b.units() / b.n) / (a.units() / a.n) - 1.0) * 100.0;
            o.push_str(&format!(
                "\nUnitati per cerere: {delta:+.1}%  (negativ = economie)\n"
            ));
        } else {
            o.push_str(
                "Inca nu exista date pe ambele perioade. Revino dupa cateva zile de lucru.\n",
            );
        }
    }
    o.push_str("\n\"unitati\" = (input + 5*output + 1.25*cache-write + 0.1*cache-read) x pretul modelului fata de Sonnet\n(Haiku 0.05, Sonnet 1, Opus 2, Fable 4). Este o aproximare a consumului din limita planului.\nRaportul vede doar Claude Code de pe acest calculator, nu si sesiunile din cloud sau Cowork.");
    o
}
