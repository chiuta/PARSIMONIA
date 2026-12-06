---
title: Cowork și sesiunile din cloud
---

# Cowork și sesiunile din cloud

## De ce instalarea de pe calculator nu ajunge

Sesiunile care rulează în cloud (Cowork, Claude Code pe web sau din aplicația de mobil) nu văd nimic din `~/.claude` de pe calculatorul tău. Ele citesc doar ce este comis în repository. De aceea kitul trebuie aplicat în repository.

## Aplicarea kitului într-un repository

```bash
node cloud/apply.mjs /cale/catre/repo            # opțional: --model opus|sonnet  --compact-at 200000
node cloud/apply.mjs /cale/catre/repo --remove
```

Opțiuni:

- `--model opus|sonnet` alege modelul;
- `--compact-at 200000` stabilește pragul de compactare automată;
- `--remove` scoate kitul.

După aplicare, comite folderul `.claude`.

## Ce conține kitul

- `.claude/rules/parsimonia.md`: regulile de economie, croite pentru vibe coding cu implementare clean-room;
- subagenții `scout`, `runner` și `translator`;
- scripturile Node ale filtrului pentru ieșirea comenzilor;
- setările: reguli `deny`, plafon pe ieșirea comenzilor, compactare automată la 200 000 de tokeni.

## Fluxul apply-kit pentru toate repository-urile

Fluxul rulează din fila Actions a repository-ului PARSIMONIA, fără consum Claude.

1. Creează un token personal „fine-grained” cu permisiunea *Contents: Read and write* pe repository-urile vizate.
2. Salvează-l ca secret cu numele `KIT_TOKEN` (Settings > Secrets and variables > Actions).
3. Actions > apply-kit > Run workflow. Lasă câmpul gol pentru toate repository-urile sau scrie nume separate prin spațiu.

Actualizare: rulează din nou același flux după o versiune nouă. Scoatere: rulează-l cu bifa „remove”.

## Regula de rutare

Regula din `.claude/rules/parsimonia.md` clasifică fiecare cerere. Când conversația rulează pe Opus sau Fable, execuția este trimisă către subagentul `executor` (Sonnet), dar numai când lucrul este clar specificat și mare. Un subagent pornește fără context, deci pentru lucrurile mici nu merită.

Rutarea urmează tabelul modelelor din [ghid](ghid.html): Sonnet 5.5 pentru lucru mecanic și implementări clare, Opus 5.5 pentru proiectare și probleme grele.

## Conversație fără repository

Într-o conversație fără repository atașat nu se încarcă nimic din kit. Acolo contează doar:

- modelul;
- nivelul de efort;
- conectorii activi;
- instrucțiunile globale din setările aplicației.

Poți lipi în instrucțiunile globale un bloc ca acesta:

```text
Answer first: no preamble, no recap of the request.
After a task, give one or two sentences on the result and what was not verified.
Never paste back code that was just written to a file; name the file.
Do not re-read a file already read or just edited in this session.
Use minimal diffs; never rewrite a whole file to change a few lines.
Do mechanical changes across many files with one script or search-and-replace pass.
Verify with the narrowest command that proves the change.
State a short plan before building a new app or feature.
Build in vertical slices: one slice, run it, then the next.
Suggest /clear when the conversation moves to an unrelated task.
```

[Înapoi la prezentare](index.html)
