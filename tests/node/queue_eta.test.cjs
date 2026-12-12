// GarlicTransfer Enhanced 0.5.0: about how long a GarlicSaves job still waits.
const test = require('node:test');
const assert = require('node:assert/strict');
const { createQueueEstimate, queueLine } = require('../../electron/enhanced/queue_eta.cjs');
const { describe: describeLine } = require('../../electron/enhanced/activity_log.js');

test('the estimate waits for two moves and a minute, then divides by the pace', () => {
  let now = 0;
  const estimate = createQueueEstimate({ now: () => now });
  assert.equal(estimate.update(40), null);
  now = 30000;
  assert.equal(estimate.update(35), null, 'one move only');
  now = 60000;
  assert.equal(estimate.update(30), 3, '10 positions a minute, 30 left: 3 min');
  now = 120000;
  assert.equal(estimate.update(20), 2, '20 positions in 2 min, 20 left: 2 min');
  now = 230000;
  assert.equal(estimate.update(1), 1, 'about 1 min, never 0');
  assert.equal(estimate.update(0), null, 'no position');
});

test('a position that goes up (job queued again) starts the estimate over', () => {
  let now = 0;
  const estimate = createQueueEstimate({ now: () => now });
  estimate.update(10); now = 60000; estimate.update(8); now = 90000; estimate.update(6);
  now = 100000;
  assert.equal(estimate.update(50), null);
});

test('the log line carries the estimate and the activity log translates both forms', () => {
  assert.equal(queueLine(12, 40, null), '[oracle] Queue position 12 of 40');
  assert.equal(queueLine(12, 40, 3), '[oracle] Queue position 12 of 40, about 3 min left');
  assert.match(describeLine(queueLine(12, 40, 3)).text, /position 12 of 40, about 3 min left/);
  assert.match(describeLine(queueLine(12, 40, null)).text, /position 12 of 40\.$/);
});
