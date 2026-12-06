---
title: Ghid de instalare și utilizare
---

# Ghid de instalare și utilizare

PARSIMONIA este un singur executabil, fără dependențe: nu are nevoie de Node.js, Python sau terminal.

## Descărcare

Descarcă de la [Releases](https://github.com/chiuta/PARSIMONIA/releases) fișierul pentru sistemul tău.

| Sistem | Fișier | Pornire |
|---|---|---|
| Windows | `PARSIMONIA-windows-x64.zip` | dezarhivează, dublu-clic pe `PARSIMONIA.exe` |
| macOS (Intel și Apple Silicon) | `PARSIMONIA-macos.zip` | dezarhivează, clic dreapta pe `PARSIMONIA` → Open |
| Linux x64 / arm64 | `PARSIMONIA-linux-*.tar.gz` | dezarhivează, dublu-clic pe `parsimonia` |

Programul nu este semnat digital.

- Windows poate afișa SmartScreen: apasă „More info”, apoi „Run anyway”.
- macOS cere la prima pornire clic dreapta, apoi Open.

## Ce face butonul Instalează

La pornire se deschide o pagină în browser. Apasă **Instalează**, apoi închide și redeschide Claude Code. Instalarea adaugă:

| Componentă | Efect |
|---|---|
| Filtru pe comenzile de build, test și instalare | `cargo`, `npm`, `pytest`, `go`, `make`, `gradle`, `docker build`, `apt` și altele trec printr-un filtru. Dispar liniile de progres. Ieșirile de peste 200 de linii se reduc la erori, avertismente, rezumat și ultimele 40 de linii. Ieșirea completă se scrie în jurnalul privat `~/.claude/parsimonia/logs`, pe măsură ce apare. Codul de ieșire al comenzii se păstrează. `cargo run` nu este filtrat. |
| Subagenții `scout` și `runner` | Căutările prin multe fișiere și rulările lungi se fac pe Haiku, în context separat. |
| Nouă reguli în `~/.claude/CLAUDE.md` | Răspunsuri fără preambul, fără recitiri de fișiere, diff-uri minime. |
| Reguli `deny` la citire | `target/`, `node_modules/`, lockfile-uri, `*.min.js`. |
| `BASH_MAX_OUTPUT_LENGTH=20000` | Plafon pe ieșirea brută a comenzilor, doar dacă nu e deja setat. |
| Fără sugestii de prompt și recapitulări | `CLAUDE_CODE_ENABLE_PROMPT_SUGGESTION=false` și `CLAUDE_CODE_ENABLE_AWAY_SUMMARY=0` opresc două cereri de fundal. |
| Două reguli `allow` | Permisiunile se verifică pe comanda rescrisă, așa că `set -o pipefail` și filtrul sunt permise explicit. Comanda de build rămâne supusă regulilor tale. |
| Raport de consum | Pe zile și pe modele, din istoricul local al Claude Code, cu comparație înainte și după instalare. |

După o săptămână pornește din nou programul și apasă **Arată consumul**.

## Sfătuitorul de prompt

Lipești cererea în pagina PARSIMONIA (pe calculator sau pe telefon) sau rulezi `parsimonia advise "cererea"`. Primești:

- tipul cererii;
- modelul și nivelul de efort cele mai ieftine care i se potrivesc;
- avertismente (cuvinte fără măsură, prea multe livrabile într-o cerere);
- cererea rescrisă ca instrucțiune cu obiectiv, loc, criteriu de final și limite.

| Tip | Model | Efort |
|---|---|---|
| Întrebare rapidă, lucru mecanic (redenumiri, traduceri, documentație) | Sonnet 5.5 | low |
| Implementare clară | Sonnet 5.5 | medium |
| Proiectare, aplicație nouă, replică clean-room | Opus 5.5 | medium |
| Problemă grea (bug intermitent, performanță, securitate) | Opus 5.5 | high |

Analiza folosește reguli locale pe cuvinte-cheie: nu consumă tokeni, dar nici nu înțelege sensul. Recomandarea este un punct de plecare.

## Acces de pe telefon

Pe telefon nu există un Claude Code local, deci nu e nimic de instalat în el. Aplicațiile de mobil sunt un însoțitor: arată starea și raportul de consum de pe calculator, prin rețeaua locală, fără drept de modificare.

1. Pe calculator, în pagina PARSIMONIA, apasă **Arată codul pentru telefon**.
2. Scanează codul QR cu camera telefonului. Pagina se deschide în browser și merge și fără aplicație.
3. Dacă ai aplicația instalată, apasă **Deschide în aplicație**; adresa rămâne salvată.

| Sistem | Fișier | Instalare |
|---|---|---|
| Android 8+ | `PARSIMONIA-android.apk` | deschide fișierul pe telefon și permite instalarea din surse necunoscute |
| iOS 16+ | `PARSIMONIA-ios-unsigned.ipa` | nesemnat: se instalează doar prin semnare proprie (AltStore, Sideloadly sau Xcode cu contul tău Apple) |

Condiții: programul de pe calculator trebuie să fie pornit, iar telefonul să fie în aceeași rețea Wi-Fi. Legătura este HTTP simplu în rețeaua locală, protejată de un cod de asociere; folosește-o doar în rețele de încredere. La prima pornire a accesului de pe telefon, firewall-ul calculatorului poate cere permisiunea.

## Linia de comandă

```bash
parsimonia                 # interfața grafică
parsimonia install         # opțiuni: --no-deny, --no-claude-md
parsimonia uninstall
parsimonia report 14 --since 2026-12-06
parsimonia advise "cererea"
```

## Control fin

- Ieșire nefiltrată pentru o comandă: adaugă ` #raw` la sfârșit, de exemplu `cargo test #raw`.
- Oprire temporară a filtrului: `PARSIMONIA_OFF=1`.
- Praguri: `PARSIMONIA_MAX_LINES` (200), `PARSIMONIA_TAIL` (40), `PARSIMONIA_MAX_KEY` (80).
- Comenzile compuse (`;`, `|`, `>`, `$()` și altele) și cele rulate în fundal nu sunt atinse.

## Dezinstalare și copii de siguranță

Rulează `parsimonia uninstall`. Instalarea păstrează setările existente și face copii: `settings.json.parsimonia-backup` și `CLAUDE.md.parsimonia-backup`.

PARSIMONIA nu schimbă modelul implicit și nivelul de efort, care rămân cele mai mari pârghii: `/model sonnet` pentru lucrul curent, `/effort` mai jos la sarcini simple, `/clear` între sarcini fără legătură.

[Înapoi la prezentare](index.html)
