// GarlicTransfer Enhanced 0.5.0: a stopped download leaves no .part file.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { EventEmitter } = require('node:events');
const { removePartialFiles, cleanAfterExit } = require('../../electron/enhanced/partial_files.cjs');

test('only the .part files are removed, in every sub-folder', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-part-'));
  try {
    const deep = path.join(root, 'PPSA01234', 'entry', 'sdimg');
    fs.mkdirSync(deep, { recursive: true });
    fs.writeFileSync(path.join(deep, 'sdimg_DATA.part'), 'x');
    fs.writeFileSync(path.join(deep, 'sdimg_DATA2'), 'done');
    fs.writeFileSync(path.join(root, 'notes.partial'), 'kept');
    assert.equal(removePartialFiles(root), 1);
    assert.deepEqual(fs.readdirSync(deep), ['sdimg_DATA2']);
    assert.ok(fs.existsSync(path.join(root, 'notes.partial')));
    assert.equal(removePartialFiles(path.join(root, 'missing')), 0);
  } finally { fs.rmSync(root, { recursive: true, force: true }); }
});

test('the files are removed after the backend exits, not while it writes', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-part-'));
  try {
    fs.writeFileSync(path.join(root, 'a.part'), 'x');
    const child = Object.assign(new EventEmitter(), { exitCode: null, signalCode: null });
    const counts = [];
    cleanAfterExit(child, root, count => counts.push(count));
    assert.ok(fs.existsSync(path.join(root, 'a.part')));
    child.emit('exit');
    assert.deepEqual(counts, [1]);
    assert.equal(fs.existsSync(path.join(root, 'a.part')), false);
  } finally { fs.rmSync(root, { recursive: true, force: true }); }
});
