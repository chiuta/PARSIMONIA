---
title: Întrebări frecvente și limite
---

# Întrebări frecvente și limite

## Chiar economisește tokeni?

Nicio economie nu a fost măsurată pe lucru real, deci nu putem da o cifră. Măsoară singur: folosește Claude Code o săptămână, apoi apasă **Arată consumul** sau rulează `parsimonia report 14`. Raportul compară perioada dinainte și de după instalare.

## De ce raportul nu arată nimic pentru Cowork?

Raportul citește istoricul local al Claude Code de pe calculator. Sesiunile din cloud și Cowork nu lasă acolo nimic, deci nu apar. Vezi [ghidul pentru cloud](cloud.html).

## De ce mi-a fost scurtată ieșirea unei comenzi?

Filtrul scoate liniile de progres, iar ieșirile de peste 200 de linii se reduc la erori, avertismente, rezumat și ultimele 40 de linii. Ieșirea completă se scrie pe măsură ce apare în `~/.claude/parsimonia/logs`, deci nu se pierde nici dacă comanda e oprită de limita de timp.

## Cum văd ieșirea nefiltrată?

Adaugă ` #raw` la sfârșitul comenzii, de exemplu `cargo test #raw`. Pentru oprirea temporară a filtrului setează `PARSIMONIA_OFF=1`. Pragurile se schimbă cu `PARSIMONIA_MAX_LINES`, `PARSIMONIA_TAIL` și `PARSIMONIA_MAX_KEY`.

## De ce cere Claude Code permisiuni după instalare?

Permisiunile se verifică pe comanda rescrisă. Instalarea adaugă două reguli `allow`, pentru `set -o pipefail` și pentru filtru. Comanda de build rămâne supusă regulilor tale, deci ea poate cere permisiune ca înainte.

## O regulă deny blochează un folder legitim, de pildă unul numit target

Instalarea adaugă reguli `deny` la citire pentru `target/`, `node_modules/`, lockfile-uri și `*.min.js`. Dacă ai un folder legitim cu un asemenea nume, instalează cu `parsimonia install --no-deny` sau scoate regula din `settings.json`. Copia `settings.json.parsimonia-backup` păstrează setările de dinainte.

## De ce spune sistemul că programul nu este de încredere?

Executabilele nu sunt semnate digital. Pe Windows apasă „More info”, apoi „Run anyway”. Pe macOS fă clic dreapta pe `PARSIMONIA`, apoi Open.

## Cum instalez aplicația pe iOS?

Fișierul `PARSIMONIA-ios-unsigned.ipa` (iOS 16+) este nesemnat. Se instalează doar prin semnare proprie: AltStore, Sideloadly sau Xcode cu contul tău Apple. Pagina din browserul telefonului merge și fără aplicație.

## Se trimite ceva pe internet?

Nu. Pagina ascultă doar pe `127.0.0.1`, cu un cod de sesiune unic. Accesul de pe telefon merge numai în rețeaua locală, prin HTTP simplu, protejat de un cod de asociere. Folosește-l doar în rețele de încredere.

## Cum scot totul?

Rulează `parsimonia uninstall`. Copiile `settings.json.parsimonia-backup` și `CLAUDE.md.parsimonia-backup` rămân la îndemână. Pentru un repository din cloud rulează `node cloud/apply.mjs /cale/catre/repo --remove` sau fluxul apply-kit cu bifa „remove”.

## Sfătuitorul de prompt înțelege cererea mea?

Nu. Folosește reguli locale pe cuvinte-cheie, deci recomandarea este un punct de plecare, nu un verdict.

## Ce model și ce efort aleg?

Sonnet 5.5 cu efort low pentru întrebări rapide și lucru mecanic, Sonnet 5.5 medium pentru implementări clare, Opus 5.5 medium pentru proiectare și aplicații noi, Opus 5.5 high pentru probleme grele. PARSIMONIA nu schimbă modelul implicit: `/model sonnet` pentru lucrul curent, `/effort` mai jos la sarcini simple, `/clear` între sarcini fără legătură.

[Înapoi la prezentare](index.html)
