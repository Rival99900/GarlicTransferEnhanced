#!/usr/bin/env node
// The renderer is made of classic <script> files that share globals, so a
// per-file "no-undef" check is meaningless. This script joins them in the
// order of electron/index.html and lets ESLint find names that no script
// defines, duplicate keys and other definite mistakes.
const fs = require('node:fs');
const path = require('node:path');
const { ESLint } = require('eslint');
const globals = require('globals');

const root = path.resolve(__dirname, '..');
const html = fs.readFileSync(path.join(root, 'electron', 'index.html'), 'utf8');
const scripts = [...html.matchAll(/<script src="([^"]+)"><\/script>/g)].map(match => match[1]);
const parts = [];
const starts = [];
let line = 1;
for (const script of scripts) {
  const text = fs.readFileSync(path.join(root, 'electron', script), 'utf8');
  starts.push({ script, line });
  parts.push(text, '\n');
  line += text.split('\n').length;
}

(async () => {
  const eslint = new ESLint({
    cwd: root,
    overrideConfigFile: true,
    overrideConfig: {
      languageOptions: {
        ecmaVersion: 2023,
        sourceType: 'script',
        globals: { ...globals.browser, module: 'writable', require: 'readonly' },
      },
      rules: {
        'no-undef': 'error',
        'no-dupe-keys': 'error',
        'no-redeclare': ['error', { builtinGlobals: false }],
        'no-unreachable': 'error',
        'no-dupe-else-if': 'error',
        'no-self-assign': 'error',
        'no-unsafe-finally': 'error',
        'use-isnan': 'error',
        'valid-typeof': 'error',
      },
    },
  });
  const [result] = await eslint.lintText(parts.join(''), { filePath: path.join(root, 'electron', 'renderer-bundle.js') });
  for (const message of result.messages) {
    const owner = [...starts].reverse().find(start => start.line <= message.line);
    console.error(`electron/${owner.script}:${message.line - owner.line + 1}: ${message.message} (${message.ruleId})`);
  }
  console.log(`Renderer globals: ${scripts.length} scripts, ${result.messages.length} problem(s)`);
  process.exit(result.errorCount ? 1 : 0);
})();
