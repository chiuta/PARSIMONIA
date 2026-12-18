// SPDX-License-Identifier: Apache-2.0
//! Prompt advisor: classifies a request with plain keyword rules (no model call, no tokens),
//! recommends the cheapest model and effort level that fit it, and rewrites it as a brief.
use serde_json::{Value, json};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Class {
    Question,
    Mechanical,
    Implementation,
    Design,
    Hard,
}

pub struct Advice {
    pub class: Class,
    pub label: &'static str,
    pub model: &'static str,
    pub model_cmd: &'static str,
    pub effort: &'static str,
    pub why: String,
    pub warnings: Vec<String>,
    pub prompt: String,
}

const HARD: &[&str] = &[
    "intermitent",
    "race condition",
    "deadlock",
    "concuren",
    "performan",
    "memory leak",
    "scurgere de memorie",
    "securitate",
    "security",
    "vulnerabil",
    "audit",
    "adversarial",
    "algoritm",
    "algorithm",
    "criptograf",
    "crypto",
    "nu inteleg de ce",
    "crash",
    "se blocheaza",
    "corupt",
    "flaky",
    "profil",
    "bottleneck",
];
const DESIGN: &[&str] = &[
    "aplicatie noua",
    "de la zero",
    "from scratch",
    "arhitectur",
    "architect",
    "proiecteaza",
    "clean-room",
    "clean room",
    "replica",
    "clona",
    "clone",
    "echivalent",
    "refactor",
    "rescrie",
    "rewrite",
    "migre",
    "migrat",
    "porteaza",
    "engine",
    "motor de",
    "protocol",
    "model de date",
    "data model",
    "o aplicatie",
    "aplicatii de",
    "un joc",
    "un plugin",
    "o extensie",
    "un site",
    "new app",
];
const MECHANICAL: &[&str] = &[
    "redenum",
    "rename",
    "tradu",
    "translate",
    "localiz",
    " limbi",
    "languages",
    "formateaza",
    "format ",
    "typo",
    "ortograf",
    "readme",
    "documentati",
    "changelog",
    "licent",
    "license",
    "versiune",
    "version",
    "comentarii",
    "lint",
    "sorteaza",
    "muta fisier",
    "actualizeaza link",
    "favicon",
    "badge",
];
const IMPLEMENTATION: &[&str] = &[
    "adauga",
    "add ",
    "implementeaza",
    "implement",
    "repara",
    "fix",
    "corecteaza",
    "buton",
    "button",
    "endpoint",
    "functie",
    "function",
    "test",
    "pagina",
    "ecran",
    "screen",
    "export",
    "import",
    "optiune",
    "setare",
    "schimba",
];
const QUESTION_START: &[&str] = &[
    "ce ", "cum ", "de ce ", "care ", "cat ", "cand ", "unde ", "what ", "how ", "why ", "which ",
    "is ", "can ", "does ",
];
const VAGUE: &[&str] = &[
    "totul",
    "optim",
    "maxim",
    "cel mai bun",
    "cele mai bune",
    "complet",
    "perfect",
    "extrem",
    "ultra",
    "cat mai",
    "everything",
    "best ",
    "fully",
];
const DONE_WHEN: &[&str] = &[
    "gata cand",
    "done when",
    "trebuie sa",
    "astfel incat",
    "so that",
    "test",
    "criteri",
    "verific",
];
const PLATFORMS: &[&str] = &[
    "android", "ios", "windows", "macos", "linux", "web", "chrome", "firefox", "safari",
];

/// Lower-case and strip Romanian diacritics, so keywords match either spelling.
fn fold(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'ă' | 'â' => 'a',
            'î' => 'i',
            'ș' | 'ş' => 's',
            'ț' | 'ţ' => 't',
            other => other,
        })
        .collect()
}

fn hits<'a>(text: &str, words: &[&'a str]) -> Vec<&'a str> {
    let starts_word = |w: &str| {
        let w = w.trim_start();
        text.match_indices(w).any(|(i, _)| {
            text[..i]
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_alphanumeric())
        })
    };
    words
        .iter()
        .copied()
        .filter(|w| starts_word(w))
        .map(str::trim)
        .collect()
}

pub fn advise(original: &str) -> Advice {
    let clean = original.split_whitespace().collect::<Vec<_>>().join(" ");
    let t = format!("{} ", fold(&clean));
    let (hard, design, mech, imp) = (
        hits(&t, HARD),
        hits(&t, DESIGN),
        hits(&t, MECHANICAL),
        hits(&t, IMPLEMENTATION),
    );
    let is_question = (clean.ends_with('?') || QUESTION_START.iter().any(|q| t.starts_with(q)))
        && design.is_empty()
        && imp.is_empty();

    let (class, signal) = if !hard.is_empty() {
        (Class::Hard, hard.join(", "))
    } else if !design.is_empty() {
        (Class::Design, design.join(", "))
    } else if !mech.is_empty() && mech.len() >= imp.len() {
        (Class::Mechanical, mech.join(", "))
    } else if !imp.is_empty() {
        (Class::Implementation, imp.join(", "))
    } else if is_question {
        (Class::Question, "formulare de întrebare".to_string())
    } else {
        (Class::Implementation, String::new())
    };
    let signal = signal.trim().to_string();

    let (label, model, model_cmd, effort) = match class {
        Class::Question => ("Întrebare rapidă", "Sonnet 5.5", "sonnet", "low"),
        Class::Mechanical => ("Lucru mecanic", "Sonnet 5.5", "sonnet", "low"),
        Class::Implementation => ("Implementare clară", "Sonnet 5.5", "sonnet", "medium"),
        Class::Design => (
            "Proiectare sau aplicație nouă",
            "Opus 5.5",
            "opus",
            "medium",
        ),
        Class::Hard => ("Problemă grea", "Opus 5.5", "opus", "high"),
    };
    let why = if signal.is_empty() {
        "Nu am recunoscut niciun semnal clar; am presupus o implementare obișnuită.".to_string()
    } else {
        format!("Semnale găsite: {signal}.")
    };

    let mut warnings = Vec::new();
    let vague = hits(&t, VAGUE);
    if !vague.is_empty() {
        warnings.push(format!(
            "Cuvinte fără măsură: {}. Înlocuiește-le cu un criteriu verificabil, altfel Claude lucrează până la epuizare.",
            vague.join(", ")
        ));
    }
    let platforms = hits(&t, PLATFORMS).len();
    let many_languages = t.split(' ').collect::<Vec<_>>().windows(2).any(|w| {
        w[0].parse::<u32>().is_ok_and(|n| n >= 5)
            && (w[1].starts_with("limbi") || w[1].starts_with("languages"))
    });
    if platforms >= 3
        || many_languages
        || t.matches(" si ").count() + t.matches(" and ").count() >= 3
    {
        warnings.push("Cererea cuprinde mai multe livrabile. Împarte-o în conversații separate, câte una per livrabil; fiecare pornește cu context gol și costă mai puțin.".to_string());
    }
    if clean.chars().count() < 60 && class != Class::Question {
        warnings.push("Cererea este foarte scurtă: Claude va trebui să ghicească, iar o presupunere greșită se plătește dublu.".to_string());
    }
    if class == Class::Hard {
        warnings.push(
            "Folosește Fable 5.2 doar dacă Opus 5.5 nu rezolvă: costă dublu pe token.".to_string(),
        );
    }
    if class == Class::Question {
        warnings.push("Pentru o simplă întrebare, o conversație obișnuită consumă mai puțin decât o sarcină cu unelte.".to_string());
    }

    let mut lines = vec![format!("Obiectiv: {clean}")];
    let has_place = clean.contains('/')
        || clean.contains(".rs")
        || clean.contains(".html")
        || clean.contains(".kt")
        || clean.contains(".js")
        || clean.contains(".py")
        || t.contains("repo");
    if !has_place && class != Class::Question {
        lines.push("Unde: <repository-ul și fișierele vizate>".to_string());
    }
    if hits(&t, DONE_WHEN).is_empty() && class != Class::Question {
        lines.push(
            "Gata când: <rezultat verificabil, de exemplu „testele trec” sau „pagina afișează X”>"
                .to_string(),
        );
    }
    match class {
        Class::Question => lines.push("Răspunde direct în conversație, în cel mult 10 rânduri. Nu crea fișiere.".to_string()),
        Class::Mechanical => {
            if t.contains("tradu") || t.contains("translate") || t.contains("limbi") || t.contains("localiz") {
                lines.push("Tradu pe loturi de câteva limbi și scrie traducerile direct în fișiere; nu le afișa în conversație.".to_string());
            } else {
                lines.push("Fă schimbarea într-o singură trecere (script sau căutare-și-înlocuire), nu fișier cu fișier.".to_string());
            }
        }
        Class::Implementation => lines.push("Schimbă cât mai puține linii. Rulează cel mai îngust test care dovedește schimbarea.".to_string()),
        Class::Design => {
            lines.push("Întâi un plan de cel mult 12 rânduri: fișiere, model de date, riscuri. Apoi construiește pe felii, rulând fiecare felie înainte de următoarea.".to_string());
            if t.contains("clean") || t.contains("replica") || t.contains("clon") || t.contains("echivalent") {
                lines.push("Clean-room: pornește doar de la comportamentul descris și de la specificații publice; nu citi sursa produsului replicat.".to_string());
            }
        }
        Class::Hard => lines.push("Întâi reprodu problema și arată dovada. Apoi cauza, într-un paragraf. Apoi cea mai mică corecție și testul care o confirmă.".to_string()),
    }
    lines.push("Limite: nu modifica nimic în afara obiectivului; o singură variantă; fără povestea pașilor. La final, două propoziții și ce nu ai verificat.".to_string());

    Advice {
        class,
        label,
        model,
        model_cmd,
        effort,
        why,
        warnings,
        prompt: lines.join("\n"),
    }
}

pub fn to_json(a: &Advice) -> Value {
    json!({ "ok": true, "class": format!("{:?}", a.class), "label": a.label, "model": a.model, "modelCommand": format!("/model {}", a.model_cmd),
            "effort": a.effort, "effortCommand": format!("/effort {}", a.effort), "why": a.why,
            "warnings": a.warnings, "prompt": a.prompt })
}

pub fn to_text(a: &Advice) -> String {
    let mut o = format!(
        "Tip: {}\nModel: {}   (/model {})\nEfort: {}   (/effort {})\n{}\n",
        a.label, a.model, a.model_cmd, a.effort, a.effort, a.why
    );
    for w in &a.warnings {
        o += &format!("! {w}\n");
    }
    o + &format!("\nPrompt recomandat:\n{}", a.prompt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_typical_requests() {
        let cases = [
            (
                "Redenumeste tot in PARSIMONIA",
                Class::Mechanical,
                "sonnet",
                "low",
            ),
            (
                "Tradu README și interfața în 27 limbi",
                Class::Mechanical,
                "sonnet",
                "low",
            ),
            (
                "Adaugă un buton de export CSV în pagina de raport din src/report.rs",
                Class::Implementation,
                "sonnet",
                "medium",
            ),
            (
                "Vreau o aplicație nouă, clean-room, echivalentă cu ScanTailor, în Rust",
                Class::Design,
                "opus",
                "medium",
            ),
            (
                "Aplicația se blochează intermitent la salvare, nu înțeleg de ce",
                Class::Hard,
                "opus",
                "high",
            ),
            (
                "Ce nume universal se poate da in loc de CUMPAT?",
                Class::Question,
                "sonnet",
                "low",
            ),
            (
                "ceva neclar aici",
                Class::Implementation,
                "sonnet",
                "medium",
            ),
            (
                "Care este prefixul corect pentru sufixul acesta?",
                Class::Question,
                "sonnet",
                "low",
            ),
        ];
        for (text, class, model, effort) in cases {
            let a = advise(text);
            assert_eq!(
                (a.class, a.model_cmd, a.effort),
                (class, model, effort),
                "{text}"
            );
        }
    }

    #[test]
    fn flags_vague_and_oversized_requests() {
        let a = advise(
            "Optimizeaza automat totul pentru randament maxim pe Android, iOS, Windows si Linux",
        );
        assert!(
            a.warnings
                .iter()
                .any(|w| w.contains("totul") && w.contains("maxim")),
            "{:?}",
            a.warnings
        );
        assert!(a.warnings.iter().any(|w| w.contains("mai multe livrabile")));
        assert!(a.prompt.contains("Gata când:") && a.prompt.contains("Unde:"));
        let b = advise("Tradu README și interfața în 27 limbi");
        assert!(b.warnings.iter().any(|w| w.contains("mai multe livrabile")));
        assert!(b.prompt.contains("direct în fișiere"));
    }

    #[test]
    fn keeps_a_complete_request_short() {
        let a =
            advise("Repară testul parse_date din src/date.rs astfel încât cargo test să treacă");
        assert!(!a.prompt.contains("Unde:") && !a.prompt.contains("Gata când:"));
        assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    }
}
