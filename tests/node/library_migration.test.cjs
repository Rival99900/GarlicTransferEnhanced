const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { migrationStatus, copyLibrary, rememberDecision } = require('../../electron/enhanced/library_migration.cjs');

function folders(t) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'gt-library-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const legacyRoot = path.join(root, 'GarlicTransfer');
  const currentRoot = path.join(root, 'GarlicTransferEnhanced');
  const userData = path.join(root, 'userData');
  return { root, legacyRoot, currentRoot, userData };
}

function write(file, text) {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, text);
}

test('the offer appears only when the official library has saves', t => {
  const f = folders(t);
  assert.equal(migrationStatus(f).available, false);
  fs.mkdirSync(f.legacyRoot);
  assert.equal(migrationStatus(f).available, false, 'empty folder');
  write(path.join(f.legacyRoot, 'A1B2', 'Saves', '11223344', 'PPSA01234', 'sdimg_SAVEDATA00'), 'save');
  const offer = migrationStatus(f);
  assert.equal(offer.available, true);
  assert.equal(offer.files, 1);
  assert.equal(offer.bytes, 4);
  assert.equal(migrationStatus({ ...f, currentRoot: f.legacyRoot }).available, false, 'same folder');
});

test('copying keeps originals, never replaces files and hides the offer', async t => {
  const f = folders(t);
  write(path.join(f.legacyRoot, 'A1B2', 'Saves', 'a.bin'), 'official');
  write(path.join(f.legacyRoot, 'A1B2', 'Transfer-Metadata', 'metadata.db'), 'db');
  write(path.join(f.currentRoot, 'A1B2', 'Saves', 'a.bin'), 'enhanced');
  const result = await copyLibrary(f);
  assert.deepEqual(result, { copied: 1, skipped: 1 });
  assert.equal(fs.readFileSync(path.join(f.currentRoot, 'A1B2', 'Saves', 'a.bin'), 'utf8'), 'enhanced');
  assert.equal(fs.readFileSync(path.join(f.currentRoot, 'A1B2', 'Transfer-Metadata', 'metadata.db'), 'utf8'), 'db');
  assert.equal(fs.readFileSync(path.join(f.legacyRoot, 'A1B2', 'Saves', 'a.bin'), 'utf8'), 'official');
  assert.equal(migrationStatus(f).available, false);
  assert.equal(migrationStatus(f).decision, 'copied');
});

test('copying into a folder inside the official library is refused', async t => {
  const f = folders(t);
  write(path.join(f.legacyRoot, 'x.bin'), 'x');
  await assert.rejects(copyLibrary({ ...f, currentRoot: path.join(f.legacyRoot, 'inside') }), /outside the GarlicTransfer library/);
  await assert.rejects(copyLibrary({ ...f, legacyRoot: path.join(f.root, 'missing') }), /was not found/);
});

test('dismissing or using the official folder is remembered', t => {
  const f = folders(t);
  write(path.join(f.legacyRoot, 'x.bin'), 'x');
  rememberDecision(f.userData, 'dismissed');
  assert.equal(migrationStatus(f).available, false);
  assert.throws(() => rememberDecision(f.userData, 'anything'), /Unknown library decision/);
});
