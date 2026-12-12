const fs = require('node:fs');
const path = require('node:path');
const zlib = require('node:zlib');

// The title lists hold about 70,000 names. GarlicTransfer Enhanced reads them
// on the first lookup instead of at startup, so the window opens sooner.
let titles = null;

// Function = Read List
// Installers carry the lists gzipped (scripts/compress-titles.cjs); a source
// checkout reads the plain .tsv.
function readList(filename, dir = require('./paths.cjs').dataDir) {
  const plain = path.join(dir, filename);
  if (fs.existsSync(plain)) return fs.readFileSync(plain, 'utf8');
  return zlib.gunzipSync(fs.readFileSync(`${plain}.gz`)).toString('utf8');
}

// Function = Load Titles
function loadTitles() {
  titles = new Map();
  for (const filename of ['PS5_Titles.tsv', 'PS4_Titles.tsv']) {
    const contents = readList(filename);
    for (const line of contents.split(/\r?\n/).slice(1)) {
      const [titleId, , name] = line.split('\t', 3);
      if (titleId && name) titles.set(titleId.split('_', 1)[0].toUpperCase(), name);
    }
  }
  return titles;
}

function titleName(titleId) {
  return (titles || loadTitles()).get(String(titleId || '').toUpperCase()) || 'Unknown title';
}

module.exports = { titleName, readList };
