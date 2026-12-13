#!/usr/bin/env node
// Merges new translations into the 24 locales.
//
//   node scripts/i18n-merge.cjs <file.json>
//
// <file.json> is { "<English text>": { "fr": "…", "de": "…", …, "zh-CN": "…" } }.
// zh-TW is made from zh-CN when it is not given. Every placeholder ({0}, {1}…)
// of the English text must be kept, and every locale must translate every
// text of the file: nothing is written otherwise. zh-CN goes to
// electron/locales/zh-CN.enhanced.js, the others through i18n-build.cjs --merge.
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync } = require('node:child_process');
const toTraditional = require('./i18n-s2t.cjs');

const root = path.resolve(__dirname, '..');
const locales = path.join(root, 'electron', 'locales');
const CODES = ['cs', 'da', 'de', 'el', 'es', 'fi', 'fr', 'hu', 'id', 'it', 'ja', 'ko', 'nb', 'nl', 'pl',
  'pt-BR', 'pt-PT', 'ro', 'ru', 'sv', 'tr', 'uk', 'zh-CN', 'zh-TW'];

function placeholders(text) {
  return [...String(text).matchAll(/\{\d+\}/g)].map(match => match[0]).sort().join(',');
}

// Function = Check
function check(input) {
  const byCode = Object.fromEntries(CODES.map(code => [code, {}]));
  const problems = [];
  for (const [english, values] of Object.entries(input)) {
    const all = { ...values };
    if (!all['zh-TW'] && all['zh-CN']) all['zh-TW'] = toTraditional(all['zh-CN']);
    for (const code of CODES) {
      const value = all[code];
      if (typeof value !== 'string' || !value.trim()) { problems.push(`${code} lacks "${english}"`); continue; }
      if (placeholders(value) !== placeholders(english)) problems.push(`${code} "${english}": placeholders differ`);
      byCode[code][english] = value;
    }
  }
  return { byCode, problems };
}

// Function = Merge
function merge(file) {
  const { byCode, problems } = check(JSON.parse(fs.readFileSync(file, 'utf8')));
  if (problems.length) throw new Error(problems.join('\n'));
  const temporary = fs.mkdtempSync(path.join(os.tmpdir(), 'i18n-merge-'));
  try {
    for (const code of CODES) {
      if (code === 'zh-CN') {
        const target = path.join(locales, 'zh-CN.enhanced.js');
        const text = fs.readFileSync(target, 'utf8');
        const lines = Object.entries(byCode[code]).filter(([key]) => !text.includes(`${JSON.stringify(key)}:`))
          .map(([key, value]) => `    ${JSON.stringify(key)}: ${JSON.stringify(value)},\n`).join('');
        const marker = text.lastIndexOf('  });');
        fs.writeFileSync(target, text.slice(0, marker) + lines + text.slice(marker));
        continue;
      }
      const json = path.join(temporary, `${code}.json`);
      fs.writeFileSync(json, JSON.stringify(byCode[code]));
      execFileSync(process.execPath, [path.join(__dirname, 'i18n-build.cjs'), '--merge', code, json], { cwd: root, stdio: 'inherit' });
    }
  } finally {
    fs.rmSync(temporary, { recursive: true, force: true });
  }
  return Object.keys(byCode.fr).length;
}

if (require.main === module) {
  if (!process.argv[2]) { console.error('usage: node scripts/i18n-merge.cjs <file.json>'); process.exit(2); }
  console.log(`${merge(process.argv[2])} texts merged into ${CODES.length} locales.`);
}
module.exports = { check, merge, CODES };
