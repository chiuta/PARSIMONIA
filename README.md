# PARSIMONIA

Mai puțini tokeni consumați în Claude Code, fără să schimbi felul în care lucrezi.
Un singur executabil, fără dependențe (nu are nevoie de Node.js, Python sau terminal). Licență: Apache-2.0.

Prezentare și documentație: [parsimonia.chiuta.ro](https://parsimonia.chiuta.ro/) · [ghid](docs/ghid.md) · [cloud](docs/cloud.md) · [întrebări](docs/intrebari.md)

## Instalare pentru utilizatori

Descarcă de la [Releases](../../releases) fișierul pentru sistemul tău:

| Sistem | Fișier | Pornire |
|---|---|---|
| Windows | `PARSIMONIA-windows-x64.zip` | dezarhivează, dublu-clic pe `PARSIMONIA.exe` |
| macOS (Intel și Apple Silicon) | `PARSIMONIA-macos.zip` | dezarhivează, clic dreapta pe `PARSIMONIA` → Open |
| Linux x64 / arm64 | `PARSIMONIA-linux-*.tar.gz` | dezarhivează, dublu-clic pe `parsimonia` |

Se deschide o pagină în browser. Apasă **Instalează**, apoi închide și redeschide Claude Code.
După o săptămână pornește din nou programul și apasă **Arată consumul**.

Programul nu este semnat digital: Windows poate afișa SmartScreen („More info” → „Run anyway”),
iar macOS cere la prima pornire clic dreapta → Open.

## Sfătuitorul de prompt

Lipești cererea în pagina PARSIMONIA (pe calculator sau pe telefon) sau rulezi `parsimonia advise "cererea"`.
Primești tipul cererii, modelul și nivelul de efort cele mai ieftine care i se potrivesc, avertismente
(cuvinte fără măsură, prea multe livrabile într-o cerere) și cererea rescrisă ca instrucțiune cu obiectiv,
loc, criteriu de final și limite. Analiza folosește reguli locale pe cuvinte-cheie: nu consumă tokeni,
dar nici nu înțelege sensul, deci recomandarea este un punct de plecare.

| Tip | Model | Efort |
|---|---|---|
| Întrebare rapidă, lucru mecanic (redenumiri, traduceri, documentație) | Sonnet 5.5 | low |
| Implementare clară | Sonnet 5.5 | medium |
| Proiectare, aplicație nouă, replică clean-room | Opus 5.5 | medium |
| Problemă grea (bug intermitent, performanță, securitate) | Opus 5.5 | high |

În sesiunile cu repository, kitul din `cloud/` face aceeași rutare automat: regula din
`.claude/rules/parsimonia.md` clasifică fiecare cerere și, când conversația rulează pe Opus sau Fable,
trimite execuția către subagentul `executor` (Sonnet).

## Pe telefon

Pe telefon nu există un Claude Code local, deci acolo nu e nimic de instalat în el. Aplicațiile de mobil
sunt un însoțitor: arată starea și raportul de consum de pe calculator, prin rețeaua locală, fără drept de modificare.

1. Pe calculator, în pagina PARSIMONIA, apasă **Arată codul pentru telefon**.
2. Scanează codul QR cu camera telefonului: pagina se deschide în browser și merge și fără aplicație.
3. Dacă ai aplicația instalată, apasă **Deschide în aplicație**; adresa rămâne salvată.

| Sistem | Fișier | Instalare |
|---|---|---|
| Android 8+ | `PARSIMONIA-android.apk` | deschide fișierul pe telefon și permite instalarea din surse necunoscute |
| iOS 16+ | `PARSIMONIA-ios-unsigned.ipa` | nesemnat: se instalează doar prin semnare proprie (AltStore, Sideloadly sau Xcode cu contul tău Apple) |

Condiții: programul de pe calculator trebuie să fie pornit, iar telefonul în aceeași rețea Wi-Fi.
Legătura este HTTP simplu în rețeaua locală, protejată de un cod de asociere; folosește-o doar în rețele de încredere.
La prima pornire a accesului de pe telefon, firewall-ul calculatorului poate cere permisiunea.

## În Cowork și în sesiunile din cloud

Sesiunile care rulează în cloud (Cowork, Claude Code pe web sau din aplicația de mobil) nu văd nimic din
`~/.claude` de pe calculatorul tău: citesc doar ce este comis în repository. Pentru ele, aplică kitul direct în repo:

```bash
node cloud/apply.mjs /cale/catre/repo            # opțional: --model opus|sonnet  --compact-at 200000
node cloud/apply.mjs /cale/catre/repo --remove
```

Apoi comite folderul `.claude`. Kitul conține regulile de economie (`.claude/rules/parsimonia.md`, croite pentru
vibe coding cu implementare clean-room), subagenții `scout`, `runner` și `translator`, filtrul pentru ieșirea
comenzilor (scripturi Node) și setările: reguli `deny`, plafon pe ieșirea comenzilor, compactare automată la 200 000 de tokeni.

Pentru toate repository-urile contului dintr-o singură mișcare, fără consum Claude, folosește fluxul
**apply-kit** din fila Actions a acestui repo:

1. Creează un token personal „fine-grained” cu permisiunea *Contents: Read and write* pe repository-urile vizate.
2. Salvează-l ca secret cu numele `KIT_TOKEN` (Settings > Secrets and variables > Actions).
3. Actions > apply-kit > Run workflow. Lasă câmpul gol pentru toate repository-urile sau scrie nume separate prin spațiu.

Același flux, rulat din nou, actualizează kitul peste tot după o versiune nouă sau îl scoate (bifa „remove”).

Într-o conversație fără repository atașat nu se încarcă nimic din toate acestea; acolo contează doar modelul,
nivelul de efort, conectorii activi și instrucțiunile globale din setările aplicației.

## Ce face

| Componentă | Efect |
|---|---|
| Filtru pe comenzile de build/test/instalare | `cargo`, `npm`, `pytest`, `go`, `make`, `gradle`, `docker build`, `apt`… trec printr-un filtru: dispar liniile de progres, ieșirile de peste 200 de linii se reduc la erori, avertismente, rezumat și ultimele 40 de linii. Ieșirea completă se scrie pe măsură ce apare într-un jurnal privat (`~/.claude/parsimonia/logs`), deci nu se pierde nici dacă comanda e oprită de limita de timp; codul de ieșire al comenzii se păstrează. `cargo run` nu este filtrat. |
| Subagenții `scout` și `runner` | Căutările prin multe fișiere și rulările lungi se fac pe Haiku, în context separat. |
| Nouă reguli în `~/.claude/CLAUDE.md` | Răspunsuri fără preambul, fără recitiri de fișiere, diff-uri minime. |
| Reguli `deny` la citire | `target/`, `node_modules/`, lockfile-uri, `*.min.js`. |
| `BASH_MAX_OUTPUT_LENGTH=20000` | Plafon pe ieșirea brută a comenzilor (doar dacă nu e deja setat). |
| Fără sugestii de prompt și fără recapitulări | `CLAUDE_CODE_ENABLE_PROMPT_SUGGESTION=false` și `CLAUDE_CODE_ENABLE_AWAY_SUMMARY=0` opresc două cereri de fundal. |
| Două reguli `allow` | Permisiunile se verifică pe comanda rescrisă, așa că `set -o pipefail` și filtrul sunt permise explicit; comanda de build rămâne supusă regulilor tale. |
| Raport de consum | Pe zile și pe modele, din istoricul local al Claude Code, cu comparație înainte/după instalare. |

Instalarea păstrează setările existente și face copii: `settings.json.parsimonia-backup`, `CLAUDE.md.parsimonia-backup`.
Pagina ascultă doar pe `127.0.0.1`, cu un cod de sesiune unic; nimic nu este trimis pe internet.

## Linie de comandă

```bash
parsimonia                 # interfața grafică
parsimonia install         # opțiuni: --no-deny, --no-claude-md
parsimonia uninstall
parsimonia report 14 --since 2026-12-06
```

Control fin:

- ieșire nefiltrată pentru o comandă: adaugă ` #raw` la sfârșit (`cargo test #raw`);
- oprire temporară a filtrului: `PARSIMONIA_OFF=1`;
- praguri: `PARSIMONIA_MAX_LINES` (200), `PARSIMONIA_TAIL` (40), `PARSIMONIA_MAX_KEY` (80);
- comenzile compuse (`;`, `|`, `>`, `$()`…) și cele rulate în fundal nu sunt atinse.

## Ce nu face

Nu schimbă modelul implicit și nivelul de efort, care rămân cele mai mari pârghii:
`/model sonnet` pentru lucrul curent, `/effort` mai jos la sarcini simple, `/clear` între sarcini fără legătură.

## Dezvoltare

```bash
cargo test --release
cargo build --release
```

Un tag `v*` împins pe GitHub construiește și publică automat pachetele pentru toate platformele
(`.github/workflows/build.yml`: Ubuntu 26.04 x64 și arm64, Windows, macOS universal, APK Android și IPA iOS nesemnat).

### Semnarea APK-ului Android

APK-urile de release se semnează **doar** cu o cheie privată, citită din variabile de mediu (`PARSIMONIA_KEYSTORE`,
`PARSIMONIA_KEYSTORE_PASSWORD`, `PARSIMONIA_KEYSTORE_ALIAS`, `PARSIMONIA_KEYSTORE_KEY_PASSWORD`). Fără ele, build-ul
se semnează cu cheia debug Android și se numește `PARSIMONIA-test-INSECURE.apk`: nu îl distribui. În repo nu se păstrează nicio cheie.

1. Generează cheia (o singură dată, păstrează fișierul și parolele în siguranță, în afara repo-ului):
   `keytool -genkeypair -v -keystore parsimonia.jks -alias parsimonia -keyalg RSA -keysize 4096 -validity 10000`
2. Adaugă în GitHub, la Settings, Secrets and variables, Actions: `ANDROID_KEYSTORE_B64` (rezultatul `base64 -w0 parsimonia.jks`),
   `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`. Un tag `v*` fără aceste secrete eșuează.
3. Publică amprenta SHA-256 a certificatului (apare în sumarul jobului, din `apksigner verify --print-certs`), ca oricine să poată verifica APK-ul.

Atenție: APK-urile semnate înainte cu vechea cheie publică (scoasă din repo) trebuie dezinstalate și reinstalate o dată.
