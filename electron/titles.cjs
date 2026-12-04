const fs = require('node:fs');
const path = require('node:path');
const { dataDir } = require('./paths.cjs');

// The title lists hold about 70,000 names. GarlicTransfer Enhanced reads them
// on the first lookup instead of at startup, so the window opens sooner.
let titles = null;

// Function = Load Titles
function loadTitles() {
  titles = new Map();
  for (const filename of ['PS5_Titles.tsv', 'PS4_Titles.tsv']) {
    const contents = fs.readFileSync(path.join(dataDir, filename), 'utf8');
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

module.exports = { titleName };
