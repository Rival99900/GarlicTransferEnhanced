const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const zlib = require('node:zlib');
const { LISTS, DATA, compressedCopy } = require('../../scripts/compress-titles.cjs');
const { readList } = require('../../electron/titles.cjs');

// The content is compared, not the gzip bytes: zlib builds differ between
// systems (the macOS runner compresses the same list to other bytes).
test('the gzipped title lists match the .tsv lists (run node scripts/compress-titles.cjs after a change)', () => {
  for (const name of LISTS) {
    const list = fs.readFileSync(path.join(DATA, name));
    const unpacked = zlib.gunzipSync(fs.readFileSync(path.join(DATA, `${name}.gz`)));
    assert.ok(unpacked.equals(list), `${name}.gz is out of date`);
    assert.ok(zlib.gunzipSync(compressedCopy(list)).equals(list));
  }
});

test('an installed copy without the .tsv reads the .gz list', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-titles-'));
  try {
    fs.writeFileSync(path.join(dir, 'PS5_Titles.tsv.gz'), compressedCopy('Title ID\tRegion\tName\nPPSA01234_00\tEU\tExample\n'));
    assert.match(readList('PS5_Titles.tsv', dir), /PPSA01234_00\tEU\tExample/);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('the installers leave the plain .tsv lists out', () => {
  const pkg = require('../../package.json');
  const data = pkg.build.extraResources.find(entry => entry.from === 'data');
  assert.ok(data.filter.includes('!*.tsv'));
});
