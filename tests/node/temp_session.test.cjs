// GarlicTransfer Enhanced: one temporary folder per run, leftovers removed.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { createTempSession, folderSize } = require('../../electron/enhanced/temp_session.cjs');
const { childEnv, setTemporaryRoot } = require('../../electron/enhanced/child_env.cjs');

const HOUR = 60 * 60 * 1000;

// Function = Write File
function write(file, bytes = 1024) {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, Buffer.alloc(bytes));
}

// Function = Age
function age(target, ms) {
  const when = new Date(Date.now() - ms);
  fs.utimesSync(target, when, when);
}

test('a session keeps its files in one folder and removes it on close', t => {
  const base = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-temp-'));
  t.after(() => fs.rmSync(base, { recursive: true, force: true }));
  const session = createTempSession({ base, productName: 'GarlicTransferEnhanced', pid: 4242 });
  const uploads = session.dir('uploads');
  write(path.join(uploads, 'upload-a', 'sdimg_SAVEDATA'), 4096);
  assert.ok(uploads.startsWith(path.join(base, 'GarlicTransferEnhanced', 'session-4242-')));
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(session.root, 'owner.json'), 'utf8')).pid, 4242);
  assert.equal(session.update, path.join(base, 'GarlicTransferEnhanced', 'update'));
  assert.ok(session.close() >= 4096);
  assert.equal(fs.existsSync(session.root), false);
});

test('the next start removes leftovers of dead runs and old upstream folders only', t => {
  const base = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-temp-'));
  t.after(() => fs.rmSync(base, { recursive: true, force: true }));
  const app = path.join(base, 'GarlicTransferEnhanced');
  const dead = path.join(app, 'session-111-a'), running = path.join(app, 'session-222-b');
  write(path.join(dead, 'uploads', 'upload-x', 'sdimg_SAVEDATA'), 46 * 1024);
  fs.writeFileSync(path.join(dead, 'owner.json'), JSON.stringify({ pid: 111, started: Date.now() - HOUR }));
  write(path.join(running, 'downloads', 'file'));
  fs.writeFileSync(path.join(running, 'owner.json'), JSON.stringify({ pid: 222, started: Date.now() - HOUR }));
  const noOwner = path.join(app, 'session-333-c');
  write(path.join(noOwner, 'file'));
  age(noOwner, 7 * HOUR);
  const starting = path.join(app, 'session-444-d');
  write(path.join(starting, 'file'));
  const oldLegacy = path.join(base, 'garlic-upload-kvLd5P'), newLegacy = path.join(base, 'garlic-upload-mXWECH');
  write(path.join(oldLegacy, 'assets', 'sdimg_SAVEDATAPlayer'), 2048);
  write(path.join(newLegacy, 'assets', 'sdimg_SAVEDATAPlayer'), 2048);
  age(oldLegacy, 7 * HOUR);
  const unrelated = path.join(base, 'garlicky-other');
  write(path.join(unrelated, 'keep'));
  age(unrelated, 30 * HOUR);
  const update = path.join(app, 'update');
  write(path.join(update, 'GarlicTransferEnhanced-0.4.31-win-x64.exe'));

  const session = createTempSession({ base, productName: 'GarlicTransferEnhanced', pid: 999, alive: pid => pid === 222 || pid === 999 });
  session.ensure();
  const usage = session.usage();
  assert.equal(usage.folders, 3);
  assert.ok(usage.leftovers >= 46 * 1024 + 2048);
  const result = session.sweep();
  assert.equal(result.removed, 3);
  assert.ok(result.bytes >= 46 * 1024 + 2048);
  for (const gone of [dead, noOwner, oldLegacy]) assert.equal(fs.existsSync(gone), false, gone);
  for (const kept of [running, starting, newLegacy, unrelated, update, session.root]) assert.equal(fs.existsSync(kept), true, kept);

  age(update, 4 * 24 * HOUR);
  assert.equal(session.sweep().removed, 1);
  assert.equal(fs.existsSync(update), false);
});

test('a link among the leftovers is removed without touching its target', { skip: process.platform === 'win32' }, t => {
  const base = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-temp-'));
  const outside = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-outside-'));
  t.after(() => { fs.rmSync(base, { recursive: true, force: true }); fs.rmSync(outside, { recursive: true, force: true }); });
  write(path.join(outside, 'precious'));
  fs.mkdirSync(path.join(base, 'GarlicTransferEnhanced'), { recursive: true });
  fs.symlinkSync(outside, path.join(base, 'GarlicTransferEnhanced', 'session-1-z'));
  const session = createTempSession({ base, productName: 'GarlicTransferEnhanced', pid: 5, alive: () => false });
  session.sweep();
  assert.equal(fs.existsSync(path.join(outside, 'precious')), true);
  assert.equal(fs.existsSync(path.join(base, 'GarlicTransferEnhanced', 'session-1-z')), false);
  assert.equal(folderSize(outside) > 0, true);
});

test('Python backends get the session folder as TMP, TEMP and TMPDIR', () => {
  setTemporaryRoot('/tmp/gte-session');
  try {
    const env = childEnv({ PYTHONPATH: '/app' });
    assert.equal(env.TMP, '/tmp/gte-session');
    assert.equal(env.TEMP, '/tmp/gte-session');
    assert.equal(env.TMPDIR, '/tmp/gte-session');
    assert.equal(env.PYTHONPATH, '/app');
    assert.notEqual(process.env.TMPDIR, '/tmp/gte-session');
  } finally {
    setTemporaryRoot('');
  }
  assert.equal(childEnv().TMPDIR, process.env.TMPDIR);
});
