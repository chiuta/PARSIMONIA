// SPDX-License-Identifier: Apache-2.0
// PARSIMONIA - page logic as pure functions (no DOM access). Browser: window.Parsimonia; Node: module.exports.
(function (root) {
  'use strict';

  var HARD = ['intermitent', 'race condition', 'deadlock', 'concuren', 'performan', 'memory leak', 'scurgere de memorie',
    'securitate', 'security', 'vulnerabil', 'audit', 'adversarial', 'algoritm', 'algorithm', 'criptograf',
    'crypto', 'nu inteleg de ce', 'crash', 'se blocheaza', 'corupt', 'flaky', 'profil', 'bottleneck'];
  var DESIGN = ['aplicatie noua', 'de la zero', 'from scratch', 'arhitectur', 'architect', 'proiecteaza', 'clean-room',
    'clean room', 'replica', 'clona', 'clone', 'echivalent', 'refactor', 'rescrie', 'rewrite', 'migre', 'migrat',
    'porteaza', 'engine', 'motor de', 'protocol', 'model de date', 'data model', 'o aplicatie', 'aplicatii de',
    'un joc', 'un plugin', 'o extensie', 'un site', 'new app'];
  var MECHANICAL = ['redenum', 'rename', 'tradu', 'translate', 'localiz', ' limbi', 'languages', 'formateaza', 'format ', 'typo',
    'ortograf', 'readme', 'documentati', 'changelog', 'licent', 'license', 'versiune', 'version', 'comentarii',
    'lint', 'sorteaza', 'muta fisier', 'actualizeaza link', 'favicon', 'badge'];
  var IMPLEMENTATION = ['adauga', 'add ', 'implementeaza', 'implement', 'repara', 'fix', 'corecteaza', 'buton', 'button', 'endpoint',
    'functie', 'function', 'test', 'pagina', 'ecran', 'screen', 'export', 'import', 'optiune', 'setare', 'schimba'];
  var QUESTION_START = ['ce ', 'cum ', 'de ce ', 'care ', 'cat ', 'cand ', 'unde ', 'what ', 'how ', 'why ', 'which ', 'is ', 'can ', 'does '];
  var VAGUE = ['totul', 'optim', 'maxim', 'cel mai bun', 'cele mai bune', 'complet', 'perfect', 'extrem', 'ultra', 'cat mai',
    'everything', 'best ', 'fully'];
  var DONE_WHEN = ['gata cand', 'done when', 'trebuie sa', 'astfel incat', 'so that', 'test', 'criteri', 'verific'];
  var PLATFORMS = ['android', 'ios', 'windows', 'macos', 'linux', 'web', 'chrome', 'firefox', 'safari'];

  function fold(s) {
    return s.toLowerCase()
      .replace(/[ăâ]/g, 'a').replace(/î/g, 'i')
      .replace(/[șş]/g, 's').replace(/[țţ]/g, 't');
  }

  function isAlnum(ch) { return /[\p{L}\p{N}]/u.test(ch); }

  function startsWord(text, w) {
    w = w.replace(/^\s+/, '');
    var from = 0, i;
    while ((i = text.indexOf(w, from)) !== -1) {
      if (i === 0) return true;
      var cp = Array.from(text.slice(Math.max(0, i - 2), i)).pop();
      if (!isAlnum(cp)) return true;
      from = i + w.length;
    }
    return false;
  }

  function hits(text, words) {
    var out = [];
    for (var k = 0; k < words.length; k++) if (startsWord(text, words[k])) out.push(words[k].trim());
    return out;
  }

  var TABLE = {
    Question: ['Sonnet 5.5', 'sonnet', 'low'],
    Mechanical: ['Sonnet 5.5', 'sonnet', 'low'],
    Implementation: ['Sonnet 5.5', 'sonnet', 'medium'],
    Design: ['Opus 5.5', 'opus', 'medium'],
    Hard: ['Opus 5.5', 'opus', 'high']
  };
  var LABELS = {
    ro: { Question: 'Întrebare rapidă', Mechanical: 'Lucru mecanic', Implementation: 'Implementare clară', Design: 'Proiectare sau aplicație nouă', Hard: 'Problemă grea' },
    en: { Question: 'Quick question', Mechanical: 'Mechanical work', Implementation: 'Clear implementation', Design: 'Design or new app', Hard: 'Hard problem' }
  };
  var S = {
    ro: {
      qSignal: 'formulare de întrebare',
      whyNone: 'Nu am recunoscut niciun semnal clar; am presupus o implementare obișnuită.',
      why: function (s) { return 'Semnale găsite: ' + s + '.'; },
      vague: function (v) { return 'Cuvinte fără măsură: ' + v + '. Înlocuiește-le cu un criteriu verificabil, altfel Claude lucrează până la epuizare.'; },
      many: 'Cererea cuprinde mai multe livrabile. Împarte-o în conversații separate, câte una per livrabil; fiecare pornește cu context gol și costă mai puțin.',
      shortReq: 'Cererea este foarte scurtă: Claude va trebui să ghicească, iar o presupunere greșită se plătește dublu.',
      hard: 'Folosește Fable 5.2 doar dacă Opus 5.5 nu rezolvă: costă dublu pe token.',
      question: 'Pentru o simplă întrebare, o conversație obișnuită consumă mai puțin decât o sarcină cu unelte.',
      goal: 'Obiectiv: ',
      where: 'Unde: <repository-ul și fișierele vizate>',
      done: 'Gata când: <rezultat verificabil, de exemplu „testele trec” sau „pagina afișează X”>',
      qLine: 'Răspunde direct în conversație, în cel mult 10 rânduri. Nu crea fișiere.',
      transLine: 'Tradu pe loturi de câteva limbi și scrie traducerile direct în fișiere; nu le afișa în conversație.',
      mechLine: 'Fă schimbarea într-o singură trecere (script sau căutare-și-înlocuire), nu fișier cu fișier.',
      impLine: 'Schimbă cât mai puține linii. Rulează cel mai îngust test care dovedește schimbarea.',
      designLine: 'Întâi un plan de cel mult 12 rânduri: fișiere, model de date, riscuri. Apoi construiește pe felii, rulând fiecare felie înainte de următoarea.',
      clean: 'Clean-room: pornește doar de la comportamentul descris și de la specificații publice; nu citi sursa produsului replicat.',
      hardLine: 'Întâi reprodu problema și arată dovada. Apoi cauza, într-un paragraf. Apoi cea mai mică corecție și testul care o confirmă.',
      limits: 'Limite: nu modifica nimic în afara obiectivului; o singură variantă; fără povestea pașilor. La final, două propoziții și ce nu ai verificat.'
    },
    en: {
      qSignal: 'question phrasing',
      whyNone: 'No clear signal recognised; assumed an ordinary implementation.',
      why: function (s) { return 'Signals found: ' + s + '.'; },
      vague: function (v) { return 'Words without a measure: ' + v + '. Replace them with a verifiable criterion, otherwise Claude works until exhausted.'; },
      many: 'The request covers several deliverables. Split it into separate conversations, one per deliverable; each starts with an empty context and costs less.',
      shortReq: 'The request is very short: Claude will have to guess, and a wrong guess is paid for twice.',
      hard: 'Use Fable 5.2 only if Opus 5.5 does not solve it: it costs double per token.',
      question: 'For a simple question, an ordinary conversation uses less than a task with tools.',
      goal: 'Goal: ',
      where: 'Where: <the repository and the files concerned>',
      done: 'Done when: <verifiable result, for example “tests pass” or “the page shows X”>',
      qLine: 'Answer directly in the conversation, in at most 10 lines. Do not create files.',
      transLine: 'Translate in batches of a few languages and write the translations straight to files; do not show them in the conversation.',
      mechLine: 'Make the change in a single pass (script or search-and-replace), not file by file.',
      impLine: 'Change as few lines as possible. Run the narrowest test that proves the change.',
      designLine: 'First a plan of at most 12 lines: files, data model, risks. Then build in slices, running each slice before the next.',
      clean: 'Clean-room: start only from the described behaviour and public specifications; do not read the source of the product being replicated.',
      hardLine: 'First reproduce the problem and show the evidence. Then the cause, in one paragraph. Then the smallest fix and the test that confirms it.',
      limits: 'Limits: change nothing outside the goal; one variant only; no story of the steps. At the end, two sentences and what you did not verify.'
    }
  };

  function countOcc(t, s) { return t.split(s).length - 1; }

  function advise(original, lang) {
    var L = lang === 'en' ? 'en' : 'ro', s = S[L];
    var clean = String(original == null ? '' : original).split(/\s+/).filter(Boolean).join(' ');
    var t = fold(clean) + ' ';
    var hard = hits(t, HARD), design = hits(t, DESIGN), mech = hits(t, MECHANICAL), imp = hits(t, IMPLEMENTATION);
    var startsQ = QUESTION_START.some(function (q) { return t.indexOf(q) === 0; });
    var isQuestion = (clean.slice(-1) === '?' || startsQ) && design.length === 0 && imp.length === 0;

    var cls, signal;
    if (hard.length) { cls = 'Hard'; signal = hard.join(', '); }
    else if (design.length) { cls = 'Design'; signal = design.join(', '); }
    else if (mech.length && mech.length >= imp.length) { cls = 'Mechanical'; signal = mech.join(', '); }
    else if (imp.length) { cls = 'Implementation'; signal = imp.join(', '); }
    else if (isQuestion) { cls = 'Question'; signal = s.qSignal; }
    else { cls = 'Implementation'; signal = ''; }
    signal = signal.trim();

    var row = TABLE[cls];
    var why = signal === '' ? s.whyNone : s.why(signal);

    var warnings = [];
    var vague = hits(t, VAGUE);
    if (vague.length) warnings.push(s.vague(vague.join(', ')));
    var platforms = hits(t, PLATFORMS).length;
    var parts = t.split(' '), manyLang = false;
    for (var k = 0; k + 1 < parts.length; k++) {
      if (/^\+?\d+$/.test(parts[k]) && Number(parts[k]) >= 5 && Number(parts[k]) <= 4294967295 &&
        (parts[k + 1].indexOf('limbi') === 0 || parts[k + 1].indexOf('languages') === 0)) { manyLang = true; break; }
    }
    if (platforms >= 3 || manyLang || countOcc(t, ' si ') + countOcc(t, ' and ') >= 3) warnings.push(s.many);
    if (Array.from(clean).length < 60 && cls !== 'Question') warnings.push(s.shortReq);
    if (cls === 'Hard') warnings.push(s.hard);
    if (cls === 'Question') warnings.push(s.question);

    var lines = [s.goal + clean];
    var hasPlace = clean.indexOf('/') >= 0 || clean.indexOf('.rs') >= 0 || clean.indexOf('.html') >= 0 || clean.indexOf('.kt') >= 0 ||
      clean.indexOf('.js') >= 0 || clean.indexOf('.py') >= 0 || t.indexOf('repo') >= 0;
    if (!hasPlace && cls !== 'Question') lines.push(s.where);
    if (hits(t, DONE_WHEN).length === 0 && cls !== 'Question') lines.push(s.done);
    if (cls === 'Question') lines.push(s.qLine);
    else if (cls === 'Mechanical') {
      if (t.indexOf('tradu') >= 0 || t.indexOf('translate') >= 0 || t.indexOf('limbi') >= 0 || t.indexOf('localiz') >= 0) lines.push(s.transLine);
      else lines.push(s.mechLine);
    } else if (cls === 'Implementation') lines.push(s.impLine);
    else if (cls === 'Design') {
      lines.push(s.designLine);
      if (t.indexOf('clean') >= 0 || t.indexOf('replica') >= 0 || t.indexOf('clon') >= 0 || t.indexOf('echivalent') >= 0) lines.push(s.clean);
    } else lines.push(s.hardLine);
    lines.push(s.limits);

    return {
      cls: cls, label: LABELS[L][cls], model: row[0], modelCommand: '/model ' + row[1],
      effort: row[2], effortCommand: '/effort ' + row[2], why: why, warnings: warnings, prompt: lines.join('\n')
    };
  }

  function adviceText(a) {
    var o = 'Tip: ' + a.label + '\nModel: ' + a.model + '   (' + a.modelCommand + ')\nEfort: ' + a.effort + '   (' + a.effortCommand + ')\n' + a.why + '\n';
    for (var i = 0; i < a.warnings.length; i++) o += '! ' + a.warnings[i] + '\n';
    return o + '\nPrompt recomandat:\n' + a.prompt;
  }

  // ---- output filter (port of the filtering in cloud/kit/parsimonia/trim.mjs) ----
  var NOISE = /^(?:\s+(?:Compiling|Checking|Fresh|Downloaded|Downloading|Documenting|Locking|Adding|Updating|Blocking|Waiting) \S|Collecting [\w.\[\],-]+(?:[<>=!~][^ ]*)?(?: \(from .*\))?$|(?:Downloading|Using cached) \S+ \(\d+(?:\.\d+)? ?(?:bytes|kB|MB|GB)\)$|Requirement already satisfied: \S|(?:Get|Hit|Ign):\d+ |Fetched \d|Reading package lists|Reading state information|Building dependency tree|(?:Unpacking|Setting up) [a-z0-9][a-z0-9+.:-]* \([^)]+\)(?: over \([^)]+\))? \.\.\.$|Preparing to unpack \S*\.deb \.\.\.$|Selecting previously unselected package [a-z0-9][a-z0-9+.:-]*\.$|\[\s*\d+%\] |Step \d+\/\d+ : |#\d+ (?:sha256:|extracting |transferring |CACHED|DONE ))/;
  var KEY = /(\berror\b|error\[E\d+\]|^warning: unused|\bFAILED\b|\bFAIL\b|panicked at|^failures:|^test result:|Traceback \(most recent|AssertionError|^E\s{2,}|✗|✖|\bfatal\b|undefined reference|cannot find|not found|Segmentation fault|npm ERR!|^---- .* ----$)/i;

  function trim(text, opts) {
    opts = opts || {};
    var maxLines = opts.maxLines > 0 ? opts.maxLines : 200;
    var tail = opts.tail >= 0 && opts.tail != null ? opts.tail : 40;
    var maxKey = opts.maxKey > 0 ? opts.maxKey : 80;
    var CTX = 3;
    var clean = String(text == null ? '' : text)
      .replace(/\x1b\[[0-9;?]*[ -/]*[@-~]/g, '').replace(/[^\n]*\r(?!\n)/g, '').replace(/\r\n/g, '\n');
    var all = clean.split('\n');
    if (all.length && all[all.length - 1] === '') all.pop();
    var before = all.length;
    var lines = all.filter(function (l) { return !NOISE.test(l); });
    while (lines.length && lines[lines.length - 1].trim() === '') lines.pop();
    while (all.length && all[all.length - 1].trim() === '') all.pop();

    if (all.length <= maxLines) {
      return { text: all.length ? all.join('\n') + '\n' : '', cut: false, before: before, after: all.length };
    }
    var keep = {}, keyCount = 0, i, j;
    if (lines.length <= maxLines) for (i = 0; i < lines.length; i++) keep[i] = true; // only progress lines go
    for (i = 0; i < lines.length && keyCount < maxKey; i++) {
      if (KEY.test(lines[i])) {
        for (j = i; j <= Math.min(i + CTX, lines.length - 1); j++) {
          if (!keep[j]) { keep[j] = true; keyCount++; }
        }
      }
    }
    for (i = Math.max(0, lines.length - tail); i < lines.length; i++) keep[i] = true;
    for (i = 0; i < Math.min(5, lines.length); i++) keep[i] = true;

    var idx = Object.keys(keep).map(Number).sort(function (a, b) { return a - b; });
    var out = [], next = 0;
    idx.forEach(function (n) {
      if (n > next) out.push('... [' + (n - next) + ' lines omitted]');
      out.push(lines[n]);
      next = n + 1;
    });
    if (lines.length > next) out.push('... [' + (lines.length - next) + ' lines omitted]');
    out.push('[parsimonia] ' + before + ' lines -> ' + out.length + ' (' + (before - idx.length) + ' lines omitted). Append " #raw" to the command for unfiltered output.');
    return { text: out.join('\n') + '\n', cut: true, before: before, after: out.length };
  }

  function sampleBuildOutput() {
    var o = [], i, n;
    for (i = 1; i <= 400; i++) {
      n = String(i);
      o.push('   Compiling crate' + n + ' v0.1.0');
    }
    o.push('    Finished `test` profile [unoptimized + debuginfo] target(s) in 41.27s');
    o.push('     Running unittests src/lib.rs (target/debug/deps/parsimonia-3f9a1c2b7d54e801)');
    o.push('');
    o.push('running 391 tests');
    for (i = 1; i <= 391; i++) {
      o.push(i === 200 ? 'test module::case_200 ... FAILED' : 'test module::case_' + i + ' ... ok');
    }
    o.push('');
    o.push('failures:');
    o.push('');
    o.push('---- module::case_200 stdout ----');
    o.push("thread 'module::case_200' panicked at src/module.rs:88:9:");
    o.push('assertion `left == right` failed: parse_date("2026-02-30") should be rejected');
    o.push('  left: Some(2026-02-30)');
    o.push(' right: None');
    o.push('note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace');
    o.push('');
    o.push('failures:');
    o.push('    module::case_200');
    o.push('');
    o.push('test result: FAILED. 390 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.84s');
    o.push('');
    o.push('error: test failed, to rerun pass `--lib`');
    return o.join('\n') + '\n';
  }

  // ---- Claude settings ----
  var MODELS = ['haiku', 'sonnet', 'opusplan', 'opus', 'fable'];
  var EFFORTS = ['low', 'medium', 'high', 'xhigh', 'max'];

  function clampNum(v, lo, hi) { return Math.min(hi, Math.max(lo, Math.round(Number(v)))); }

  function buildSettings(cfg) {
    cfg = cfg || {};
    var out = {}, env = {}, perm = {}, hooks = {};
    if (MODELS.indexOf(cfg.model) >= 0) out.model = cfg.model;
    if (EFFORTS.indexOf(cfg.effort) >= 0) {
      if (cfg.effort === 'max') env.CLAUDE_CODE_EFFORT_LEVEL = 'max';
      else out.effortLevel = cfg.effort;
    }
    if (Number(cfg.compactAt) > 0) env.CLAUDE_CODE_AUTO_COMPACT_WINDOW = String(clampNum(cfg.compactAt, 100000, Infinity));
    if (Number(cfg.outputCap) > 0) env.BASH_MAX_OUTPUT_LENGTH = String(clampNum(cfg.outputCap, 1000, 150000));
    if (cfg.noSuggestions) env.CLAUDE_CODE_ENABLE_PROMPT_SUGGESTION = 'false';
    if (cfg.noRecap) env.CLAUDE_CODE_ENABLE_AWAY_SUMMARY = '0';
    if (cfg.deny) {
      perm.deny = ['Read(**/target/**)', 'Read(**/node_modules/**)', 'Read(**/Cargo.lock)', 'Read(**/package-lock.json)',
        'Read(**/pnpm-lock.yaml)', 'Read(**/yarn.lock)', 'Read(**/*.min.js)'];
    }
    if (cfg.hook) {
      perm.allow = ['Bash(set -o pipefail)', 'Bash(node *.claude/parsimonia/trim.mjs)'];
      hooks.PreToolUse = [{ matcher: 'Bash', hooks: [{ type: 'command', command: 'node "$CLAUDE_PROJECT_DIR/.claude/parsimonia/hook.mjs"' }] }];
    }
    if (Object.keys(env).length) out.env = env;
    if (Object.keys(perm).length) out.permissions = perm;
    if (Object.keys(hooks).length) out.hooks = hooks;
    return out;
  }

  function buildCommands(cfg) {
    cfg = cfg || {};
    var c = [];
    if (MODELS.indexOf(cfg.model) >= 0) c.push('/model ' + cfg.model);
    if (EFFORTS.indexOf(cfg.effort) >= 0) c.push('/effort ' + cfg.effort);
    return c;
  }

  function buildInstructions() {
    return [
      '- Answer first: no preamble, no recap of the request, no step-by-step story of what was done.',
      '- After a task, give one or two sentences on the result and what was not verified.',
      '- Never paste back code that was just written to a file; name the file.',
      '- Do not re-read a file already read or just edited in this session.',
      '- Before a new app or feature, state a plan in at most 12 lines, then build in small slices, running each one before the next.',
      '- Clean-room work: start only from the described behaviour and public specifications; do not read the source of the product being replicated.',
      '- Make minimal diffs; never rewrite a whole file to change a few lines.',
      '- Translations: work in batches and write them straight to files, not into the conversation.',
      '- For commands with long output, show only the errors, the summary and the last 40 lines.',
      '- Classify each request first; if it is vague, restate it as a brief of 3-5 lines with a measurable done-when. If the selected model or effort is heavier than the request needs, end with one line naming the cheaper choice.'
    ].join('\n');
  }

  function relativePrice(model) {
    var p = { haiku: 0.05, sonnet: 1, opus: 2, fable: 4 };
    return Object.prototype.hasOwnProperty.call(p, model) ? p[model] : null;
  }

  var Parsimonia = {
    advise: advise, adviceText: adviceText, trim: trim, sampleBuildOutput: sampleBuildOutput,
    buildSettings: buildSettings, buildCommands: buildCommands, buildInstructions: buildInstructions, relativePrice: relativePrice
  };
  if (typeof module !== 'undefined' && module.exports) module.exports = Parsimonia;
  else root.Parsimonia = Parsimonia;
})(typeof window !== 'undefined' ? window : this);
