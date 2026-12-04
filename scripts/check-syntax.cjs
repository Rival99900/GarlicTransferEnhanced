#!/usr/bin/env node
// Syntax-check every JavaScript file of the desktop app with `node --check`.
// Replaces the hand-written list that used to live in package.json, which
// silently skipped new files.
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');

const root = path.resolve(__dirname, '..');
const folders = ['electron', 'scripts', 'build'];
const skip = new Set(['node_modules', 'windows-python', 'python', 'dist']);

function* sources(folder) {
  for (const entry of fs.readdirSync(folder, { withFileTypes: true })) {
    const full = path.join(folder, entry.name);
    if (entry.isDirectory()) {
      if (!skip.has(entry.name)) yield* sources(full);
    } else if (/\.(c?js)$/.test(entry.name)) {
      yield full;
    }
  }
}

// Root-level build configuration files.
function* rootSources() {
  for (const name of fs.readdirSync(root)) {
    if (/\.(c?js)$/.test(name)) yield path.join(root, name);
  }
}

let failed = 0;
let checked = 0;
for (const file of rootSources()) {
  checked++;
  const result = spawnSync(process.execPath, ['--check', file], { encoding: 'utf8' });
  if (result.status !== 0) {
    failed++;
    process.stderr.write(`${path.relative(root, file)}\n${result.stderr}\n`);
  }
}
for (const folder of folders) {
  const start = path.join(root, folder);
  if (!fs.existsSync(start)) continue;
  for (const file of sources(start)) {
    checked++;
    const result = spawnSync(process.execPath, ['--check', file], { encoding: 'utf8' });
    if (result.status !== 0) {
      failed++;
      process.stderr.write(`${path.relative(root, file)}\n${result.stderr}\n`);
    }
  }
}
console.log(`Syntax check: ${checked - failed}/${checked} files OK`);
process.exit(failed ? 1 : 0);
