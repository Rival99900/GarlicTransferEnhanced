// GarlicTransfer Enhanced 0.5.0: the activity log on disk, one file per launch.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { openSessionLog, sessionFiles, readTail, END } = require('../../electron/enhanced/session_log.cjs');
const { buildBugReport } = require('../../electron/enhanced/bug_report.cjs');

const tmp = () => fs.mkdtempSync(path.join(os.tmpdir(), 'gte-logs-'));
const at = text => () => new Date(text);

test('each launch writes its own file, and a clean close is marked', () => {
  const dir = tmp();
  try {
    const first = openSessionLog(dir, { version: '0.5.0', now: at('2026-12-11T10:00:00') });
    assert.equal(first.previous, null);
    first.write('log', { message: '[ddp] found PS5' });
    first.write('status', { message: 'Downloading' });
    first.write('error', { message: 'Boom\nsecond line' });
    first.write('entries', { entries: [] });
    first.close();
    const text = fs.readFileSync(first.file, 'utf8');
    assert.match(text, /session started .* \(version 0\.5\.0\)/);
    assert.match(text, /\d\d:\d\d:\d\d \[ddp\] found PS5\n/);
    assert.match(text, /\[status\] Downloading/);
    assert.match(text, /\[error\] Boom\n {9}second line/);
    assert.doesNotMatch(text, /entries/);
    assert.ok(text.trimEnd().split('\n').pop().startsWith(END));
    const second = openSessionLog(dir, { now: at('2026-12-11T11:00:00') });
    assert.deepEqual({ name: second.previous.name, crashed: second.previous.crashed }, { name: path.basename(first.file), crashed: false });
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
});

test('a launch that never closed is reported as crashed at the next start', () => {
  const dir = tmp();
  try {
    const first = openSessionLog(dir, { now: at('2026-12-11T10:00:00') });
    first.write('crash', { message: 'The interface stopped (crashed).' });
    const second = openSessionLog(dir, { now: at('2026-12-11T10:05:00') });
    assert.equal(second.previous.crashed, true);
    assert.match(readTail(second.previous.file), /\[crash\] The interface stopped/);
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
});

test('only the 10 newest files are kept and a file stops at its size limit', () => {
  const dir = tmp();
  try {
    for (let i = 0; i < 12; i++) openSessionLog(dir, { now: at(`2026-12-${String(i + 1).padStart(2, '0')}T10:00:00`) }).close();
    assert.equal(sessionFiles(dir).length, 10);
    assert.equal(sessionFiles(dir).at(-1), 'session-20261203-100000.log', 'the two oldest are gone');
    const small = openSessionLog(dir, { now: at('2026-12-20T10:00:00'), maxBytes: 300 });
    for (let i = 0; i < 20; i++) small.write('log', { message: `line ${i} ${'x'.repeat(20)}` });
    const text = fs.readFileSync(small.file, 'utf8');
    assert.match(text, /reached 0 MB; the rest of the session is only in the window/);
    assert.ok(Buffer.byteLength(text) < 500);
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
});

test('two launches in the same second get two files', () => {
  const dir = tmp();
  try {
    const a = openSessionLog(dir, { now: at('2026-12-11T10:00:00') });
    const b = openSessionLog(dir, { now: at('2026-12-11T10:00:00') });
    assert.notEqual(a.file, b.file);
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
});

test('the bug report adds the previous launch log, masked', () => {
  const zip = buildBugReport({ app: { version: '0.5.0' }, settings: {}, log: 'now', previousLog: 'PS5 at 192.168.1.20 stopped',
    problem: { includeLog: true, includeHistory: false } });
  const text = zip.toString('latin1');
  assert.match(text, /previous-session\.log/);
  assert.doesNotMatch(text, /192\.168\.1\.20/);
});
