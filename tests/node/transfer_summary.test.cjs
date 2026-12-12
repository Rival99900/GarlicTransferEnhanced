// GarlicTransfer Enhanced 0.5.0: one closing line per transfer in the log.
const test = require('node:test');
const assert = require('node:assert/strict');
const { createTransferWatch, summaryLine } = require('../../electron/enhanced/transfer_watch.cjs');
const { describe } = require('../../electron/enhanced/activity_log.js');

test('a finished transfer gives one summary line with size, time and speed', () => {
  let now = 0;
  const lines = [];
  const watch = createTransferWatch({ now: () => now, onSummary: (_entry, line) => lines.push(line) });
  watch.begin('upload', { count: 2, names: ['A', 'B'] });
  now = 20000;
  const entry = watch.end('done', '');
  assert.equal(entry.seconds, 20);
  assert.deepEqual(lines, ['[summary] upload done: 2 save(s), 0 KB in 20 s']);
  assert.equal(summaryLine({ ...entry, bytes: 2 * 1048576 }), '[summary] upload done: 2 save(s), 2.0 MB in 20 s (102 KB/s)');
});

test('the activity log shows the summary in plain words', () => {
  assert.deepEqual(describe('[summary] download done: 1 save(s), 3.5 MB in 12 s (298 KB/s)'),
    { level: 'success', text: 'Download finished: 1 save(s), 3.5 MB in 12 s.', technical: false });
  assert.equal(describe('[summary] upload error: 0 save(s), 0 KB in 3 s').level, 'warning');
});
