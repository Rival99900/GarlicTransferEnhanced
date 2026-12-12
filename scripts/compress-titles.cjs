#!/usr/bin/env node
// Writes data/PS4_Titles.tsv.gz and data/PS5_Titles.tsv.gz from the .tsv
// lists. The installers carry only the .gz files (about 2 MB instead of
// 6.6 MB); the .tsv files stay in the repository so upstream updates merge.
// Run after a title list changes: node scripts/compress-titles.cjs
const fs = require('node:fs');
const path = require('node:path');
const zlib = require('node:zlib');

const DATA = path.join(__dirname, '..', 'data');
const LISTS = ['PS4_Titles.tsv', 'PS5_Titles.tsv'];

// Function = Compressed Copy
// Node writes no file name and a zero date in the gzip header, so the same
// list always gives the same bytes (tests/node/titles.test.cjs compares them).
function compressedCopy(text) {
  return zlib.gzipSync(text, { level: 9 });
}

if (require.main === module) {
  for (const name of LISTS) {
    const text = fs.readFileSync(path.join(DATA, name));
    fs.writeFileSync(path.join(DATA, `${name}.gz`), compressedCopy(text));
    console.log(`${name}.gz written`);
  }
}

module.exports = { LISTS, DATA, compressedCopy };
