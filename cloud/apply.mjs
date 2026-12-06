#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// PARSIMONIA for cloud sessions (Cowork, Claude Code on the web): writes the kit into a
// repository's .claude/ folder, so every session that clones the repository picks it up.
// Usage: node cloud/apply.mjs <repo-dir> [--model opus|sonnet|haiku] [--compact-at 200000] [--remove]
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const argv = process.argv.slice(2);
const flag = (name) => { const i = argv.indexOf(name); return i >= 0 ? argv[i + 1] : null; };
const repo = argv.find((a, i) => !a.startsWith('--') && !['--model', '--compact-at'].includes(argv[i - 1]));
if (!repo || !fs.existsSync(repo)) {
  console.error('Utilizare: node cloud/apply.mjs <folder-repo> [--model opus|sonnet|haiku] [--compact-at 200000] [--remove]');
  process.exit(1);
}
const model = flag('--model');
const compactAt = flag('--compact-at') || '200000';
const kit = path.join(path.dirname(fileURLToPath(import.meta.url)), 'kit');
const dot = path.join(repo, '.claude');
const settingsPath = path.join(dot, 'settings.json');
const HOOK = 'node "$CLAUDE_PROJECT_DIR/.claude/parsimonia/hook.mjs"';
const DENY = ['Read(**/target/**)', 'Read(**/node_modules/**)', 'Read(**/Cargo.lock)', 'Read(**/package-lock.json)',
  'Read(**/pnpm-lock.yaml)', 'Read(**/yarn.lock)', 'Read(**/*.min.js)'];
const ENV = { BASH_MAX_OUTPUT_LENGTH: '20000', CLAUDE_CODE_AUTO_COMPACT_WINDOW: compactAt,
  CLAUDE_CODE_ENABLE_PROMPT_SUGGESTION: 'false', CLAUDE_CODE_ENABLE_AWAY_SUMMARY: '0' };
// Permission rules are evaluated against the rewritten command, so its two wrapper parts are allowed explicitly.
const ALLOW = ['Bash(set -o pipefail)', 'Bash(node *.claude/parsimonia/trim.mjs)'];
const FILES = [
  ['parsimonia/hook.mjs'], ['parsimonia/trim.mjs'], ['rules/parsimonia.md'],
  ['agents/scout.md', 'model: haiku'], ['agents/runner.md', 'model: haiku'], ['agents/translator.md', 'name: translator'], ['agents/executor.md', 'name: executor'],
];

const settings = fs.existsSync(settingsPath) ? JSON.parse(fs.readFileSync(settingsPath, 'utf8')) : {};
const dropEmpty = (obj, key) => {
  const v = obj[key];
  if (v && typeof v === 'object' && !Object.keys(v).length) delete obj[key];
};

// Remove our own entries first: applying twice changes nothing.
if (settings.hooks?.PreToolUse) {
  settings.hooks.PreToolUse = settings.hooks.PreToolUse.filter(
    (e) => !(e.hooks || []).some((h) => String(h.command || '').includes('.claude/parsimonia/hook.mjs')));
  dropEmpty(settings.hooks, 'PreToolUse');
  dropEmpty(settings, 'hooks');
}

if (argv.includes('--remove')) {
  if (settings.permissions?.deny) {
    settings.permissions.deny = settings.permissions.deny.filter((d) => !DENY.includes(d));
    dropEmpty(settings.permissions, 'deny');
  }
  if (settings.permissions?.allow) {
    settings.permissions.allow = settings.permissions.allow.filter((d) => !ALLOW.includes(d));
    dropEmpty(settings.permissions, 'allow');
  }
  if (settings.permissions) dropEmpty(settings, 'permissions');
  for (const k of Object.keys(ENV)) if (settings.env && k in settings.env) delete settings.env[k];
  dropEmpty(settings, 'env');
  if (fs.existsSync(settingsPath)) {
    if (Object.keys(settings).length) fs.writeFileSync(settingsPath, JSON.stringify(settings, null, 2) + '\n');
    else fs.rmSync(settingsPath);
  }
  fs.rmSync(path.join(dot, 'parsimonia'), { recursive: true, force: true });
  fs.rmSync(path.join(dot, 'rules', 'parsimonia.md'), { force: true });
  for (const [rel, mark] of FILES.filter((f) => f[1])) {
    const p = path.join(dot, rel);
    if (fs.existsSync(p) && fs.readFileSync(p, 'utf8').includes(mark)) fs.rmSync(p);
  }
  for (const d of ['rules', 'agents']) {
    const p = path.join(dot, d);
    if (fs.existsSync(p) && !fs.readdirSync(p).length) fs.rmdirSync(p);
  }
  if (fs.existsSync(dot) && !fs.readdirSync(dot).length) fs.rmdirSync(dot);
  console.log(`PARSIMONIA scos din ${repo}. Comite modificarile.`);
  process.exit(0);
}

for (const [rel, mark] of FILES) {
  const to = path.join(dot, rel);
  // Never overwrite the repository's own subagent with the same name.
  if (mark && fs.existsSync(to) && !fs.readFileSync(to, 'utf8').includes(mark)) {
    console.log(`  pastrat neschimbat: .claude/${rel} (exista deja)`);
    continue;
  }
  fs.mkdirSync(path.dirname(to), { recursive: true });
  fs.copyFileSync(path.join(kit, rel), to);
}

settings.hooks ??= {};
settings.hooks.PreToolUse ??= [];
settings.hooks.PreToolUse.push({ matcher: 'Bash', hooks: [{ type: 'command', command: HOOK }] });
settings.permissions ??= {};
settings.permissions.deny = [...new Set([...(settings.permissions.deny || []), ...DENY])];
settings.permissions.allow = [...new Set([...(settings.permissions.allow || []), ...ALLOW])];
settings.env = { ...ENV, ...(settings.env || {}) };
settings.env.CLAUDE_CODE_AUTO_COMPACT_WINDOW = compactAt;
if (model) settings.model = model;
fs.writeFileSync(settingsPath, JSON.stringify(settings, null, 2) + '\n');

console.log(`PARSIMONIA aplicat in ${repo}:
  .claude/rules/parsimonia.md      reguli de economie (se incarca la fiecare sesiune)
  .claude/agents/                  scout, runner (Haiku), translator, executor (Sonnet)
  .claude/parsimonia/              filtrul pentru iesirea comenzilor de build/test
  .claude/settings.json            hook, reguli deny, compactare la ${compactAt} tokeni${model ? `, model implicit ${model}` : ''}
Comite si impinge folderul .claude ca sa ajunga in sesiunile din cloud.`);
